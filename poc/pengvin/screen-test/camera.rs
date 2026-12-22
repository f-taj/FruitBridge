// Supplies game pictures to Virtual Android's cameras. The provider reports which
// lens an Android app has opened; nothing is captured while both are closed.
use pengvin_mod::Host;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, Instant};

pub const CLOSED: u8 = 0;
pub const REAR: u8 = 1;
pub const FRONT: u8 = 2;
const W: usize = 640;
const H: usize = 480;
const INTERVAL: Duration = Duration::from_millis(33);

// The host wakes this from its own thread when a requested frame is readable.
static READY: (Mutex<bool>, Condvar) = (Mutex::new(false), Condvar::new());
unsafe extern "C" fn frame_ready(_: usize) {
    *READY.0.lock().unwrap() = true;
    READY.1.notify_one();
}

/// The floating Android window during a selfie: x, y, width, height.
pub fn window(width: f32, height: f32) -> [f32; 4] {
    let h = height * 0.84;
    let w = h * 0.5;
    [width - w - height * 0.012, (height - h) * 0.5, w, h]
}

/// The 4:3 part of the screen left of that window, so callers never see it.
pub fn selfie_crop(width: u32, height: u32) -> [u32; 4] {
    let free = window(width as f32, height as f32)[0].max(64.0) as u32;
    let w = free.min(height * 4 / 3);
    let h = (w * 3 / 4).min(height).max(1);
    [0, (height - h) / 2, w, h]
}

/// How far left of the screen's centre the face belongs, in half screen heights.
pub fn selfie_shift(width: f32, height: f32) -> f32 {
    let [x, _, w, _] = selfie_crop(width as u32, height as u32);
    (width * 0.5 - (x as f32 + w as f32 * 0.5)) / (height * 0.5)
}

/// Fits a picture inside the camera frame with black bars where shapes differ.
fn scale(src: &[u8], sw: usize, sh: usize, out: &mut [u8]) -> bool {
    if sw < 2 || sh < 2 || src.len() < sw * sh * 4 || out.len() != W * H * 4 {
        return false;
    }
    let (dw, dh) = if sw * H >= sh * W { (W, (sh * W / sw).max(1)) } else { ((sw * H / sh).max(1), H) };
    let (ox, oy) = ((W - dw) / 2, (H - dh) / 2);
    for pixel in out.chunks_exact_mut(4) {
        pixel.copy_from_slice(&[0, 0, 0, 255]);
    }
    // Average four samples per output pixel to keep edges calm in motion.
    let columns: Vec<[usize; 2]> = (0..dw)
        .map(|x| [(4 * x + 1) * sw / (4 * dw) * 4, (4 * x + 3) * sw / (4 * dw) * 4]).collect();
    for y in 0..dh {
        let rows = [(4 * y + 1) * sh / (4 * dh) * sw * 4, (4 * y + 3) * sh / (4 * dh) * sw * 4];
        let start = ((oy + y) * W + ox) * 4;
        for (pixel, column) in out[start..start + dw * 4].chunks_exact_mut(4).zip(&columns) {
            for c in 0..3 {
                let sum: u32 = rows.iter().flat_map(|r| column.iter().map(move |x| r + x + c))
                    .map(|at| u32::from(src[at])).sum();
                pixel[c] = (sum / 4) as u8;
            }
        }
    }
    true
}

unsafe extern "C" fn take(
    user: usize, _: u32, width: u32, height: u32, _: bool, _: *const [u32; 4],
    rgba: *const u8, len: usize,
) {
    let (out, ok) = unsafe { &mut *(user as *mut (Vec<u8>, bool)) };
    if !rgba.is_null() {
        *ok = scale(unsafe { std::slice::from_raw_parts(rgba, len) }, width as usize, height as usize, out);
    }
}

struct Shared {
    lens: AtomicU8,
    stop: AtomicBool,
    ended: AtomicBool,
    pending: AtomicBool,
    sent: AtomicUsize,
}

pub struct Link {
    shared: Arc<Shared>,
    worker: Option<thread::JoinHandle<()>>,
    requested: Instant,
    sequence: u32,
}

fn run(host: Host, path: PathBuf, shared: &Shared) {
    let Ok(mut socket) = UnixStream::connect(path) else { return };
    if socket.set_write_timeout(Some(Duration::from_millis(500))).is_err() {
        return;
    }
    let mut frame = (vec![0; W * H * 4], false);
    while !shared.stop.load(Ordering::Acquire) {
        if socket.set_nonblocking(true).is_err() { return }
        let mut states = [0u8; 16];
        match socket.read(&mut states) {
            Ok(0) => return,
            Ok(n) => shared.lens.store(states[n - 1].min(FRONT), Ordering::Release),
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {}
            Err(_) => return,
        }
        if socket.set_nonblocking(false).is_err() { return }
        {
            let mut ready = READY.0.lock().unwrap();
            if !*ready {
                ready = READY.1.wait_timeout(ready, Duration::from_millis(25)).unwrap().0;
            }
            *ready = false;
        }
        frame.1 = false;
        let taken = unsafe {
            host.gpu_ext().card_grab_take_cropped_raw(take, std::ptr::from_mut(&mut frame) as usize)
        };
        if taken {
            shared.pending.store(false, Ordering::Release);
            if frame.1 && shared.lens.load(Ordering::Acquire) != CLOSED {
                if socket.write_all(&frame.0).is_err() { return }
                shared.sent.fetch_add(1, Ordering::Relaxed);
            }
        }
    }
}

impl Link {
    pub fn start(host: Host, path: PathBuf) -> Self {
        let shared = Arc::new(Shared {
            lens: AtomicU8::new(CLOSED), stop: AtomicBool::new(false), ended: AtomicBool::new(false),
            pending: AtomicBool::new(false), sent: AtomicUsize::new(0),
        });
        unsafe { host.gpu_ext().card_grab_set_notify(Some(frame_ready), 0) };
        let state = Arc::clone(&shared);
        let worker = thread::spawn(move || {
            run(host, path, &state);
            state.lens.store(CLOSED, Ordering::Release);
            state.ended.store(true, Ordering::Release);
        });
        Self { shared, worker: Some(worker), requested: Instant::now(), sequence: 0 }
    }
    pub fn ended(&self) -> bool { self.shared.ended.load(Ordering::Acquire) }
    pub fn lens(&self) -> u8 { self.shared.lens.load(Ordering::Acquire) }
    pub fn sent(&self) -> usize { self.shared.sent.load(Ordering::Relaxed) }

    /// Ask for the next picture, with at most one request outstanding.
    pub fn request(&mut self, host: Host, crop: Option<[u32; 4]>) {
        let age = self.requested.elapsed();
        // An unanswered request is abandoned after a second.
        if age < INTERVAL || (self.shared.pending.load(Ordering::Acquire) && age < Duration::from_secs(1)) {
            return;
        }
        self.requested = Instant::now();
        self.sequence = self.sequence.wrapping_add(1).max(1);
        self.shared.pending.store(true, Ordering::Release);
        host.gpu_ext().card_grab_request_cropped(self.sequence, crop);
    }
    pub fn close(mut self, host: Host) {
        self.shared.stop.store(true, Ordering::Release);
        unsafe { host.gpu_ext().card_grab_set_notify(None, 0) };
        READY.1.notify_all();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_stays_out_of_the_selfie() {
        for (w, h) in [(1920u32, 1080u32), (2560, 1440), (1920, 1200), (3440, 1440), (1280, 800)] {
            let [x, y, cw, ch] = selfie_crop(w, h);
            let win = window(w as f32, h as f32);
            assert!((x + cw) as f32 <= win[0], "{w}x{h}");
            assert!(y + ch <= h && win[0] + win[2] <= w as f32);
            assert!((cw as f32 / ch as f32 - 4.0 / 3.0).abs() < 0.02);
            assert!(selfie_shift(w as f32, h as f32) > 0.0);
        }
    }
    #[test]
    fn a_wide_picture_is_letterboxed_whole() {
        let (w, h) = (1280usize, 720usize);
        let mut src = vec![255u8; w * h * 4];
        src[..4].copy_from_slice(&[255, 0, 0, 255]);
        let mut out = vec![0; W * H * 4];
        assert!(scale(&src, w, h, &mut out));
        let at = |x: usize, y: usize| out[(y * W + x) * 4 + 1];
        assert_eq!((at(320, 59), at(320, 60), at(320, 419), at(320, 420)), (0, 255, 255, 0));
        assert_eq!((at(0, 240), at(639, 240)), (255, 255));
        assert!(!scale(&src[..8], w, h, &mut out));
    }
}
