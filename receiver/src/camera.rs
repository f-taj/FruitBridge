//! Android's cameras show the game. The emulator opens a camera's "video file"
//! whenever an app starts that camera. Ours are pipes with a live picture, so no
//! webcam or driver is involved. Pictures stay in memory and are never kept.
use std::io::{self, Read, Write};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crate::os::{self, Family, Feed, Window};

/// The emulator's picture is 4:3, but on an upright screen Android only shows
/// its left 3:4 part. That part is all we fill.
const FULL: (u32, u32) = (640, 480);
pub const SHOWN: (u32, u32) = (360, 480);
const PICTURE: usize = (SHOWN.0 * SHOWN.1 * 4) as usize;
/// The emulator's decoder holds back a fixed number of pictures. Repeating them
/// at this rate cut the delay on Linux from about 800 ms (at 30) to 235 ms.
const RATE: u32 = 90;
/// Sent at once when a camera opens. The emulator inspects the start of a video
/// before it plays it: at live pace that would become a lasting delay.
const FIRST: u32 = RATE / 2;
/// How far the video stays ahead of the emulator's clock.
const AHEAD: Duration = Duration::from_millis(100);

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Lens {
    Back,
    Front,
}

#[derive(Default)]
struct Shared {
    /// Readers of the back and of the front camera.
    open: [AtomicU32; 2],
    picture: Mutex<Option<(Instant, Arc<Vec<u8>>)>>,
    visible: AtomicBool,
    stop: AtomicBool,
}

impl Shared {
    /// The front one wins while an app changes from one to the other.
    fn lens(&self) -> Option<Lens> {
        let open = |lens: Lens| self.open[lens as usize].load(Ordering::Relaxed) > 0;
        if open(Lens::Front) { Some(Lens::Front) } else { open(Lens::Back).then_some(Lens::Back) }
    }

    fn stopped(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }
}

/// The part of the game's window that becomes the picture. The mod draws Android
/// at the right edge while a camera is open; this stays clear of it.
pub fn crop(width: u32, height: u32) -> [u32; 4] {
    let android = height * 84 / 100 * crate::pictures::WIDTH as u32 / crate::pictures::HEIGHT as u32;
    let free = width.saturating_sub(android + height * 2 / 100).max(64);
    let across = free.min(height * SHOWN.0 / SHOWN.1);
    let down = (across * SHOWN.1 / SHOWN.0).min(height);
    [((width - across.min(width)) / 2).min(free - across), (height - down) / 2, across, down]
}

pub struct Cameras {
    shared: Arc<Shared>,
    names: [String; 2],
    workers: Vec<JoinHandle<()>>,
}

impl Cameras {
    /// Must exist before the emulator starts. None: this system cannot do it yet.
    pub fn new(window: Window) -> Option<Self> {
        let shared = Arc::new(Shared::default());
        let names = ["Back", "Front"].map(|lens| os::feed(lens));
        let mut workers = Vec::new();
        for (lens, name) in names.iter().enumerate() {
            // The emulator opens it once to look and at once again to read, so
            // the next one must be waiting already.
            for _ in 0..3 {
                let first = Feed::new(name).ok()?;
                let (shared, name) = (Arc::clone(&shared), name.clone());
                workers.push(thread::spawn(move || {
                    let mut feed = Ok(first);
                    while let Ok(open) = feed {
                        let read = open.reader() && !shared.stopped() && open.stays();
                        if shared.stopped() {
                            break;
                        }
                        if read {
                            shared.open[lens].fetch_add(1, Ordering::Relaxed);
                            if let Err(error) = stream(&shared, open) {
                                println!("[Camera] {error}");
                            }
                            shared.open[lens].fetch_sub(1, Ordering::Relaxed);
                        }
                        feed = Feed::new(&name);
                    }
                }));
            }
        }
        let watched = Arc::clone(&shared);
        workers.push(thread::spawn(move || watch(&watched, &window)));
        Some(Self { shared, names, workers })
    }

    pub fn arguments(&self) -> [String; 4] {
        let [back, front] = &self.names;
        ["-camera-back".into(), format!("videofile:{back}"), "-camera-front".into(), format!("videofile:{front}")]
    }

    /// Tells whether the phone is out, and returns the camera in use. With the
    /// phone put away an app gets a plain picture.
    pub fn show(&self, visible: bool) -> Option<Lens> {
        self.shared.visible.store(visible, Ordering::Relaxed);
        self.shared.lens()
    }
}

impl Drop for Cameras {
    fn drop(&mut self) {
        self.shared.stop.store(true, Ordering::Relaxed);
        // A feed that waits for its reader gets one, and sees that it is over.
        while self.workers.iter().any(|worker| !worker.is_finished()) {
            self.names.iter().for_each(|name| drop(std::fs::OpenOptions::new().read(true).open(name)));
            thread::sleep(Duration::from_millis(5));
        }
    }
}

fn stream(shared: &Shared, feed: Feed) -> io::Result<()> {
    let size = |(width, height): (u32, u32)| format!("{width}x{height}");
    let mut command = Command::new(os::FFMPEG);
    command.args(["-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "rgba", "-s", &size(SHOWN), "-r", &RATE.to_string(), "-i", "-"]);
    command.args(["-an", "-vf", &format!("pad={}:{}", FULL.0, FULL.1)]);
    command.args(["-c:v", "libx264", "-preset", "ultrafast", "-tune", "zerolatency", "-g", "45", "-crf", "20", "-pix_fmt", "yuv420p"]);
    command.args(["-flush_packets", "1", "-cluster_time_limit", "1", "-f", "matroska", "-"]);
    command.stdin(Stdio::piped()).stdout(feed).stderr(Stdio::null());
    let mut encoder = Family::start(&mut command)?;
    drop(command); // Its copy of the pipe must not keep the reader waiting.
    let mut to = encoder.child.stdin.take().unwrap();
    let plain: Vec<u8> = [24, 26, 23, 255].repeat(PICTURE / 4);
    let (start, mut sent) = (Instant::now(), 0);
    while !shared.stopped() {
        let newest = shared.picture.lock().unwrap().clone();
        let fresh = newest.filter(|(at, _)| at.elapsed() < Duration::from_secs(1));
        // Ends when Android closes the camera: the encoder loses its reader.
        if to.write_all(fresh.as_ref().map_or(&plain, |(_, picture)| picture)).is_err() {
            break;
        }
        sent += 1;
        if sent >= FIRST {
            let due = Duration::from_secs_f64(f64::from(sent) / f64::from(RATE)).saturating_sub(AHEAD);
            thread::sleep(due.saturating_sub(start.elapsed()));
        }
    }
    drop(to);
    let _ = encoder.child.kill();
    let _ = encoder.child.wait();
    Ok(())
}

/// Looks at the game's window, only while a camera is open and the phone is out.
fn watch(shared: &Shared, window: &Window) {
    let wanted = || shared.lens().filter(|_| shared.visible.load(Ordering::Relaxed) && !shared.stopped());
    while !shared.stopped() {
        let Some(lens) = wanted() else {
            thread::sleep(Duration::from_millis(30));
            continue;
        };
        // The mod needs a moment to point the game's camera.
        thread::sleep(Duration::from_millis(350));
        let capture = window.command(SHOWN, crop).and_then(|mut command| Family::start(command.stdout(Stdio::piped())));
        let mut count = 0u32;
        if let Ok(mut capture) = capture {
            let mut from = capture.child.stdout.take().unwrap();
            let mut picture = vec![0; PICTURE];
            while wanted() == Some(lens) && from.read_exact(&mut picture).is_ok() {
                count += 1;
                *shared.picture.lock().unwrap() = Some((Instant::now(), Arc::new(picture.clone())));
            }
            let _ = capture.child.kill();
            let _ = capture.child.wait();
        }
        *shared.picture.lock().unwrap() = None;
        println!("[Camera] {lens:?}: {count} pictures");
        if count == 0 {
            thread::sleep(Duration::from_secs(1));
        }
    }
}

#[test]
fn the_picture_stays_clear_of_android() {
    for (width, height) in [(1920, 1080), (2560, 1440), (1920, 1200), (3440, 1440), (1280, 800), (1024, 768), (640, 480)] {
        let [x, y, w, h] = crop(width, height);
        let android = height * 84 / 100 * 576 / 1024;
        assert!(x + w + android <= width && y + h <= height, "{width}x{height}: {x} {y} {w} {h}");
        assert!((w as f32 / h as f32 - 0.75).abs() < 0.02, "{width}x{height}: {w}x{h}");
    }
    assert_eq!(crop(2560, 1440), [740, 0, 1080, 1440]); // The middle, when there is room.
}
