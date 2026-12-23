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
// Android's camera shows only the left 3:4 part of the source.
const VISIBLE: usize = H * 3 / 4;
const INTERVAL: Duration = Duration::from_millis(33);
// How long to wait for a requested picture before giving up on it.
const ABANDON: Duration = Duration::from_secs(1);

// The host wakes this from its own thread when a requested frame is readable.
static READY: (Mutex<bool>, Condvar) = (Mutex::new(false), Condvar::new());
unsafe extern "C" fn frame_ready(_: usize) {
    *READY.0.lock().unwrap() = true;
    READY.1.notify_one();
}

/// Where the floating Android window goes, as x, y, width, height. It normally
/// sits small on the right; `large` is the centred window that takes the controls.
pub fn window(width: f32, height: f32, sideways: bool, large: bool) -> [f32; 4] {
    let margin = height * 0.012;
    let upright = super::live::WIDTH as f32 / super::live::HEIGHT as f32;
    let aspect = if sideways { 1.0 / upright } else { upright };
    let w = match (large, sideways) {
        (true, _) => (width * 0.9).min(height * 0.92 * aspect),
        (false, true) => width * 0.36,
        (false, false) => height * 0.84 * aspect,
    };
    let h = w / aspect;
    let x = if large { (width - w) * 0.5 } else { width - w - margin };
    [x, (height - h) * 0.5, w, h]
}
/// The part of the screen sent as the selfie: clear of the window, and in the
/// shape Android shows. Centred on the screen when the window leaves room.
pub fn selfie_crop(width: u32, height: u32, sideways: bool) -> [u32; 4] {
    let free = window(width as f32, height as f32, sideways, false)[0].max(64.0) as u32;
    let (across, down) = if sideways { (4, 3) } else { (3, 4) };
    let w = free.min(height * across / down);
    let h = (w * down / across).clamp(1, height);
    [((width - w) / 2).min(free - w), (height - h) / 2, w, h]
}
/// How far left of the screen's centre the face belongs, in half screen heights.
pub fn selfie_shift(width: f32, height: f32, sideways: bool) -> f32 {
    let [x, _, w, _] = selfie_crop(width as u32, height as u32, sideways);
    (width * 0.5 - (x as f32 + w as f32 * 0.5)) / (height * 0.5)
}

/// Fits a picture inside `out`, `vw` by `vh`, with black bars where shapes differ.
fn scale(src: &[u8], sw: usize, sh: usize, vw: usize, vh: usize, out: &mut [u8]) -> bool {
    if sw < 2 || sh < 2 || src.len() < sw * sh * 4 || out.len() != vw * vh * 4 {
        return false;
    }
    let (dw, dh) = if sw * vh >= sh * vw { (vw, (sh * vw / sw).max(1)) } else { ((sw * vh / sh).max(1), vh) };
    let (ox, oy) = ((vw - dw) / 2, (vh - dh) / 2);
    for pixel in out.chunks_exact_mut(4) {
        pixel.copy_from_slice(&[0, 0, 0, 255]);
    }
    // Average four samples per output pixel to keep edges calm in motion.
    let columns: Vec<[usize; 2]> = (0..dw)
        .map(|x| [(4 * x + 1) * sw / (4 * dw) * 4, (4 * x + 3) * sw / (4 * dw) * 4]).collect();
    for y in 0..dh {
        let rows = [(4 * y + 1) * sh / (4 * dh) * sw * 4, (4 * y + 3) * sh / (4 * dh) * sw * 4];
        let start = ((oy + y) * vw + ox) * 4;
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

/// Puts the finished picture where Android will show it upright. The emulated
/// camera stays fixed while Android turns its display, so apps turn the picture:
/// one way for the rear lens and the other way for the front lens.
fn place(picture: &[u8], turn: u8, lens: u8, frame: &mut [u8]) {
    for sy in 0..H {
        for sx in 0..VISIBLE {
            let at = match (turn, lens) {
                (1, FRONT) | (3, REAR) => sx * H + (H - 1 - sy),
                (1, _) | (3, _) => (VISIBLE - 1 - sx) * H + sy,
                _ => sy * VISIBLE + sx,
            } * 4;
            let to = (sy * W + sx) * 4;
            frame[to..to + 4].copy_from_slice(&picture[at..at + 4]);
        }
    }
}

struct Picture {
    frame: Vec<u8>,
    scaled: Vec<u8>,
    lens: u8,
    sequence: u32,
    taken: u32,
    ok: bool,
}

unsafe extern "C" fn take(
    user: usize, sequence: u32, width: u32, height: u32, _: bool, _: *const [u32; 4],
    rgba: *const u8, len: usize,
) {
    let picture = unsafe { &mut *(user as *mut Picture) };
    picture.taken = sequence;
    // Drop a picture taken for an earlier request, which may be the other lens.
    if !rgba.is_null() && sequence == picture.sequence {
        let turn = super::TURN.load(Ordering::Acquire);
        let (vw, vh) = if turn & 1 == 1 { (H, VISIBLE) } else { (VISIBLE, H) };
        let source = unsafe { std::slice::from_raw_parts(rgba, len) };
        picture.ok = scale(source, width as usize, height as usize, vw, vh, &mut picture.scaled);
        if picture.ok {
            place(&picture.scaled, turn, picture.lens, &mut picture.frame);
        }
    }
}

/// The one outstanding capture, and the lens it was asked for.
#[derive(Clone, Copy)]
struct Request {
    sequence: u32,
    lens: u8,
    at: Instant,
}

struct Shared {
    lens: AtomicU8,
    stop: AtomicBool,
    ended: AtomicBool,
    pending: Mutex<Option<Request>>,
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
    let mut picture = Picture {
        frame: vec![0; W * H * 4], scaled: vec![0; VISIBLE * H * 4], lens: CLOSED, sequence: 0, taken: 0, ok: false,
    };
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
        // Other mods share the host's capture, so only collect what was asked for.
        let Some(request) = *shared.pending.lock().unwrap() else { continue };
        picture.ok = false;
        picture.lens = request.lens;
        picture.sequence = request.sequence;
        let taken = unsafe {
            host.gpu_ext().card_grab_take_cropped_raw(take, std::ptr::from_mut(&mut picture) as usize)
        };
        if taken {
            let mut pending = shared.pending.lock().unwrap();
            if pending.is_some_and(|r| r.sequence == picture.taken) {
                *pending = None;
            }
            drop(pending);
            if picture.ok && picture.lens == shared.lens.load(Ordering::Acquire) {
                if socket.write_all(&picture.frame).is_err() { return }
                shared.sent.fetch_add(1, Ordering::Relaxed);
            }
        } else if request.at.elapsed() >= ABANDON {
            let mut pending = shared.pending.lock().unwrap();
            if pending.is_some_and(|r| r.sequence == request.sequence) {
                *pending = None;
            }
        }
    }
}

/// Other mods share the capture and usually count from 1, so start far from them.
fn first_sequence() -> u32 {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |t| t.subsec_nanos());
    0x4000_0000 | nanos
}

impl Link {
    pub fn start(host: Host, path: PathBuf) -> Self {
        let shared = Arc::new(Shared {
            lens: AtomicU8::new(CLOSED), stop: AtomicBool::new(false), ended: AtomicBool::new(false),
            pending: Mutex::new(None), sent: AtomicUsize::new(0),
        });
        unsafe { host.gpu_ext().card_grab_set_notify(Some(frame_ready), 0) };
        let state = Arc::clone(&shared);
        let worker = thread::spawn(move || {
            run(host, path, &state);
            state.lens.store(CLOSED, Ordering::Release);
            state.ended.store(true, Ordering::Release);
        });
        Self { shared, worker: Some(worker), requested: Instant::now(), sequence: first_sequence() }
    }
    pub fn ended(&self) -> bool { self.shared.ended.load(Ordering::Acquire) }
    pub fn lens(&self) -> u8 { self.shared.lens.load(Ordering::Acquire) }
    pub fn sent(&self) -> usize { self.shared.sent.load(Ordering::Relaxed) }

    /// Ask for the next picture, with at most one request outstanding.
    pub fn request(&mut self, host: Host, lens: u8, crop: Option<[u32; 4]>) {
        let age = self.requested.elapsed();
        let mut pending = self.shared.pending.lock().unwrap();
        // An unanswered request is abandoned after a while, or when the lens changes.
        if age < INTERVAL || (pending.is_some_and(|r| r.lens == lens) && age < ABANDON) {
            return;
        }
        self.requested = Instant::now();
        self.sequence = self.sequence.wrapping_add(1).max(1);
        *pending = Some(Request { sequence: self.sequence, lens, at: self.requested });
        drop(pending);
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
            for (sideways, shape) in [(false, 0.75), (true, 4.0 / 3.0)] {
                let [x, y, cw, ch] = selfie_crop(w, h, sideways);
                let win = window(w as f32, h as f32, sideways, false);
                assert!((x + cw) as f32 <= win[0], "{w}x{h}");
                assert!(y + ch <= h && win[0] + win[2] <= w as f32);
                assert!((cw as f32 / ch as f32 - shape).abs() < 0.02);
                assert!((0.0..1.0).contains(&selfie_shift(w as f32, h as f32, sideways)));
                let [x, y, cw, ch] = window(w as f32, h as f32, sideways, true);
                assert!((x + cw * 0.5 - w as f32 * 0.5).abs() < 1.0);
                assert!(x >= 0.0 && y >= 0.0 && x + cw <= w as f32 && y + ch <= h as f32);
            }
        }
    }
    #[test]
    fn a_wide_picture_is_letterboxed_whole() {
        let (w, h) = (1280usize, 720usize);
        let src = vec![255u8; w * h * 4];
        let mut out = vec![0; VISIBLE * H * 4];
        for (vw, vh) in [(VISIBLE, H), (H, VISIBLE)] {
            assert!(scale(&src, w, h, vw, vh, &mut out));
            let at = |x: usize, y: usize| out[(y * vw + x) * 4 + 1];
            let bar = (vh - vw * 9 / 16) / 2;
            assert_eq!((at(vw / 2, bar - 1), at(vw / 2, bar + 1), at(vw / 2, vh - bar + 1)), (0, 255, 0));
            assert_eq!((at(0, vh / 2), at(vw - 1, vh / 2)), (255, 255));
        }
        assert!(!scale(&src[..8], w, h, VISIBLE, H, &mut out));
    }
    #[test]
    fn a_turned_camera_is_compensated() {
        // Where Android shows a source pixel, as measured with a test pattern.
        let shown = |turn: u8, lens: u8, sx: usize, sy: usize| match (turn, lens) {
            (1, FRONT) => (479 - sy, sx),
            (1, _) => (sy, 359 - sx),
            _ => (sx, sy),
        };
        for (turn, lens) in [(0, REAR), (0, FRONT), (1, REAR), (1, FRONT)] {
            let vw = if turn == 1 { H } else { VISIBLE };
            let mut picture = vec![0; VISIBLE * H * 4];
            picture[(20 * vw + 10) * 4] = 7;
            let mut frame = vec![0; W * H * 4];
            place(&picture, turn, lens, &mut frame);
            let at = frame.iter().position(|&b| b == 7).unwrap() / 4;
            assert_eq!(shown(turn, lens, at % W, at / W), (10, 20));
        }
    }
}
