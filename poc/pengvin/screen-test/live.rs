// One reader per visible phone session. Only complete, current frames reach the title.
use std::io::Read;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, AtomicU32, Ordering},
};
use std::thread;
use std::time::Duration;

static READERS: Mutex<Vec<thread::JoinHandle<()>>> = Mutex::new(Vec::new());
pub fn join_readers() {
    for handle in READERS.lock().unwrap().drain(..) {
        let _ = handle.join();
    }
}
// Android pixels can appear too bright on the game's lit handset material.
// Keep the trim on the reader thread and apply changes to the next frame.
/// The size of every picture from a provider; touch.py has the same.
pub const WIDTH: usize = 576;
pub const HEIGHT: usize = 1024;
pub const DEFAULT_BRIGHTNESS: i64 = 75;
// Set while the floating window is open and needs its own copy of the picture.
pub static UPRIGHT: AtomicBool = AtomicBool::new(false);
static BRIGHTNESS: AtomicU32 = AtomicU32::new(DEFAULT_BRIGHTNESS as u32);

pub fn set_brightness(percent: i64) {
    BRIGHTNESS.store(percent.clamp(35, 100) as u32, Ordering::Relaxed);
}

fn soften_display(frame: &mut [u8]) {
    let brightness = BRIGHTNESS.load(Ordering::Relaxed);
    // Preserve the existing mild desaturation independently of brightness.
    let color_weight = (238 * brightness + 50) / 100;
    let luma_weight = (18 * brightness + 50) / 100;
    for pixel in frame.chunks_exact_mut(4) {
        let luma = (54 * u32::from(pixel[0]) + 183 * u32::from(pixel[1])
            + 19 * u32::from(pixel[2]) + 128) >> 8;
        for channel in &mut pixel[..3] {
            *channel = ((color_weight * u32::from(*channel) + luma_weight * luma + 128) >> 8) as u8;
        }
    }
}

/// Android keeps drawing on an upright display and turns the content
/// itself. Undo that quarter turn; `turn` is Android's rotation, 0 to 3.
pub fn upright(frame: &[u8], turn: u8) -> Vec<u8> {
    if turn & 1 == 0 {
        return frame.to_vec();
    }
    let mut out = Vec::with_capacity(frame.len());
    for v in 0..WIDTH {
        for u in 0..HEIGHT {
            let (x, y) = if turn == 1 { (WIDTH - 1 - v, u) } else { (v, HEIGHT - 1 - u) };
            let at = (y * WIDTH + x) * 4;
            out.extend_from_slice(&frame[at..at + 4]);
        }
    }
    out
}

pub struct Frame {
    pub bytes: Vec<u8>,
    /// Full-brightness picture for the floating window, or empty.
    pub upright: Vec<u8>,
    pub turn: u8,
    pub sequence: usize,
    pub received: std::time::Instant,
}
struct Completion(Arc<AtomicBool>);
impl Drop for Completion {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Release);
    }
}
pub struct Live {
    ended: Arc<AtomicBool>,
    writer: Arc<Mutex<Option<UnixStream>>>,
    pub latest: Arc<Mutex<Option<Frame>>>,
    stop: Arc<AtomicBool>,
}
impl Live {
    pub fn start(path: PathBuf) -> Self {
        let latest = Arc::new(Mutex::new(None));
        let stop = Arc::new(AtomicBool::new(false));
        let writer = Arc::new(Mutex::new(None));
        let remote = Arc::clone(&writer);
        let slot = Arc::clone(&latest);
        let cancelled = Arc::clone(&stop);
        let ended = Arc::new(AtomicBool::new(false));
        let completion = Completion(Arc::clone(&ended));
        let handle = thread::spawn(move || {
            let _completion = completion;
            let Ok(mut socket) = UnixStream::connect(path) else {
                return;
            };
            if socket
                .set_read_timeout(Some(Duration::from_millis(100)))
                .is_err()
            {
                return;
            }
            *remote.lock().unwrap() = socket.try_clone().ok();
            let mut frame = vec![0; WIDTH * HEIGHT * 4];
            let columns: Vec<usize> = (0..super::W as usize)
                .map(|x| 4 * (WIDTH * x / super::W as usize)).collect();
            let mut display = Vec::new();
            let mut used = 0;
            let mut sequence = 0;
            while !cancelled.load(Ordering::Acquire) {
                match socket.read(&mut frame[used..]) {
                    Ok(0) => break,
                    Ok(n) => used += n,
                    Err(e)
                        if matches!(
                            e.kind(),
                            std::io::ErrorKind::WouldBlock
                                | std::io::ErrorKind::TimedOut
                                | std::io::ErrorKind::Interrupted
                        ) =>
                    {
                        continue;
                    }
                    Err(_) => break,
                }
                if used == frame.len() {
                    sequence += 1;
                    // The virtual provider reports Android's rotation in the
                    // otherwise unused first alpha value. 255 means upright.
                    let turn = 255 - frame[3];
                    let turn = if turn <= 3 { turn } else { 0 };
                    frame[3] = 255;
                    let upright = if turn & 1 == 1 || UPRIGHT.load(Ordering::Acquire) {
                        upright(&frame, turn)
                    } else {
                        Vec::new()
                    };
                    soften_display(&mut frame);
                    display.resize((super::W * super::H * 4) as usize, 0);
                    for (y, row) in display.chunks_exact_mut(super::W as usize * 4).enumerate() {
                        let offset = y * HEIGHT / super::H as usize * WIDTH * 4;
                        for (pixel, &x) in row.chunks_exact_mut(4).zip(&columns) {
                            pixel.copy_from_slice(&frame[offset+x..offset+x+4]);
                        }
                    }
                    let previous = slot.lock().unwrap().replace(Frame {
                        bytes: display,
                        upright,
                        turn,
                        sequence,
                        received: std::time::Instant::now(),
                    });
                    display = previous
                        .map(|f| f.bytes)
                        .unwrap_or_default();
                    used = 0;
                }
            }
        });
        let mut readers = READERS.lock().unwrap();
        readers.retain(|r| !r.is_finished());
        readers.push(handle);
        Self {
            ended,
            latest,
            stop,
            writer,
        }
    }
    pub fn ended(&self) -> bool {
        self.ended.load(Ordering::Acquire)
    }
    pub fn gesture(&self, coords: [u16; 3]) {
        self.send(&[coords], true);
    }
    /// Send packets without waiting. False means nothing was sent; with `vital`
    /// packets a full link is also closed, so Android never keeps a stuck touch.
    pub fn send(&self, packets: &[[u16; 3]], vital: bool) -> bool {
        use std::os::fd::AsRawFd;
        unsafe extern "C" {
            fn send(fd: i32, buf: *const u8, len: usize, flags: i32) -> isize;
        }
        let bytes: Vec<u8> = packets.iter().flatten().flat_map(|v| v.to_be_bytes()).collect();
        let Ok(mut writer) = self.writer.try_lock() else { return false };
        let Some(socket) = writer.as_ref() else { return false };
        // Linux MSG_DONTWAIT | MSG_NOSIGNAL. Never queue input on the title thread.
        let count = unsafe { send(socket.as_raw_fd(), bytes.as_ptr(), bytes.len(), 0x40 | 0x4000) };
        if count == bytes.len() as isize {
            return true;
        }
        let full = count < 0 && std::io::Error::last_os_error().kind() == std::io::ErrorKind::WouldBlock;
        if vital || !full {
            let _ = socket.shutdown(std::net::Shutdown::Write);
            *writer = None;
        }
        false
    }
}
impl Drop for Live {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_turned_picture_is_put_upright() {
        // Measured on the guest at 90 degrees: landscape (u, v) is drawn at (width - 1 - v, u).
        for (turn, (u, v)) in [(1, (700, super::WIDTH - 101)), (3, (323, 100))] {
            let mut frame = vec![0; super::WIDTH * super::HEIGHT * 4];
            frame[(700 * super::WIDTH + 100) * 4] = 9;
            let out = super::upright(&frame, turn);
            assert_eq!(out.iter().position(|&b| b == 9), Some((v * 1024 + u) * 4));
        }
    }
}
