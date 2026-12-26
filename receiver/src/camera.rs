//! Android's cameras show the game. The emulator opens a camera's "video file"
//! whenever an app starts that camera. Ours are pipes with a live picture, so no
//! webcam or driver is involved. Pictures stay in memory and are never kept.
use std::fs::File;
use std::io::{self, Read, Write};
use std::process::{ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crate::meeting::SHOWN;
use crate::os::{self, Family, Feed, Window};

/// Android shows only the left part of it: see `meeting`.
const FULL: (u32, u32) = (640, 480);
const PICTURE: usize = (SHOWN.0 * SHOWN.1 * 4) as usize;
/// The emulator's decoder holds back a fixed number of pictures. Repeating them
/// at this rate cut the delay on Linux from about 800 ms (at 30) to 235 ms. Its
/// sound also waits for the next picture: at 90, 5 % of the sound was lost.
const RATE: u32 = 120;
/// Sent at once when a camera opens. The emulator inspects the start of a video
/// before it plays it: at live pace that would become a lasting delay.
const FIRST: u32 = RATE / 2;
/// How far the video stays ahead of the emulator's clock. Below 130 ms Android's
/// sound has holes: the emulator waits for pictures. The rest is for a busy PC.
const AHEAD: Duration = Duration::from_millis(200);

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

pub struct Cameras {
    shared: Arc<Shared>,
    names: [String; 2],
    workers: Vec<JoinHandle<()>>,
}

impl Cameras {
    /// Must exist before the emulator starts. None: this system cannot do it.
    pub fn new(window: Window) -> Option<Self> {
        codec().ok()?;
        let shared = Arc::new(Shared::default());
        let names = ["Back", "Front"].map(|lens| os::feed(lens));
        let mut workers = Vec::new();
        for (lens, name) in names.iter().enumerate() {
            // The emulator opens it once to look and at once again to read, so
            // the next one must be waiting already.
            let ready = Arc::new(Mutex::new(Encoder::start().ok()));
            for _ in 0..os::FEEDS {
                let first = Feed::new(name).ok()?;
                let (shared, name, ready) = (Arc::clone(&shared), name.clone(), Arc::clone(&ready));
                workers.push(thread::spawn(move || {
                    let mut feed = Ok(first);
                    while let Ok(open) = feed {
                        if !open.reader() || shared.stopped() {
                            break;
                        }
                        if let Err(error) = serve(&shared, lens, open, &ready) {
                            println!("[Camera] {error}");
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
    /// phone put away the front one gives a plain picture.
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
            self.names.iter().for_each(|name| os::wake(name));
        }
    }
}

/// Makes the video. It runs before an app opens the camera: Android stands still
/// until the start of the video is there, and after more than a moment of that its
/// sound stays silent for as long as the app plays.
struct Encoder {
    program: Family,
    pictures: ChildStdin,
    /// The video so far. Kept until somebody reads it.
    head: Arc<Mutex<Vec<u8>>>,
    /// Takes the reader, and how much of the head it has already.
    reader: Sender<(File, usize)>,
}

/// The H.264 encoders that will do, best first. The emulator reads no VP8.
const CODECS: [(&str, &[&str]); 2] = [
    ("libx264", &["-preset", "ultrafast", "-tune", "zerolatency", "-g", "45", "-crf", "20"]),
    // Fedora's FFmpeg comes without x264.
    ("libopenh264", &["-g", "45", "-b:v", "4M"]),
];

/// The first one that encodes a picture. Being listed is not enough: Fedora has an
/// empty stand-in for OpenH264.
fn codec() -> io::Result<&'static (&'static str, &'static [&'static str])> {
    static FOUND: OnceLock<Option<usize>> = OnceLock::new();
    let works = |name: &str| {
        let mut command = Command::new(os::FFMPEG);
        command.args(["-loglevel", "quiet", "-f", "lavfi", "-i", "color=s=320x240", "-frames:v", "1", "-pix_fmt", "yuv420p", "-c:v", name, "-f", "null", "-"]);
        command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        Family::start(&mut command).and_then(|mut program| program.child.wait()).is_ok_and(|status| status.success())
    };
    let found = FOUND.get_or_init(|| {
        let found = CODECS.iter().position(|(name, _)| works(name));
        match found {
            Some(at) => println!("[Camera] Encoder: {}", CODECS[at].0),
            None => println!("[Camera] No cameras: FFmpeg is missing, or has neither libx264 nor libopenh264"),
        }
        found
    });
    found.map(|at| &CODECS[at]).ok_or_else(|| io::Error::other("FFmpeg cannot encode H.264"))
}

fn plain() -> Vec<u8> {
    [24, 26, 23, 255].repeat(PICTURE / 4)
}

impl Encoder {
    fn start() -> io::Result<Self> {
        let (codec, options) = codec()?;
        let size = |(width, height): (u32, u32)| format!("{width}x{height}");
        let mut command = Command::new(os::FFMPEG);
        command.args(["-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "rgba", "-s", &size(SHOWN), "-r", &RATE.to_string(), "-i", "-"]);
        command.args(["-an", "-vf", &format!("pad={}:{}", FULL.0, FULL.1)]);
        command.args(["-c:v", codec]).args(*options).args(["-pix_fmt", "yuv420p"]);
        command.args(["-flush_packets", "1", "-cluster_time_limit", "1", "-f", "matroska", "-"]);
        command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
        let mut program = Family::start(&mut command)?;
        let mut pictures = program.child.stdin.take().unwrap();
        let mut video = program.child.stdout.take().unwrap();
        let (reader, readers) = mpsc::channel::<(File, usize)>();
        let head = Arc::new(Mutex::new(Vec::new()));
        let kept = Arc::clone(&head);
        thread::spawn(move || {
            let (mut to, mut piece) = (None::<File>, vec![0; 1 << 16]);
            while let Ok(size @ 1..) = video.read(&mut piece) {
                if to.is_none() {
                    let mut head = kept.lock().unwrap();
                    head.extend(&piece[..size]);
                    if let Ok((mut file, has)) = readers.try_recv() {
                        if file.write_all(&head[has..]).is_err() {
                            break;
                        }
                        *head = Vec::new();
                        to = Some(file);
                    }
                } else if to.as_mut().unwrap().write_all(&piece[..size]).is_err() {
                    break;
                }
            }
            // The encoder ends with its reader.
        });
        let plain = plain();
        for _ in 0..FIRST {
            pictures.write_all(&plain)?;
        }
        Ok(Self { program, pictures, head, reader })
    }
}

/// Somebody opened the camera. It may only look whether there is something: then
/// the encoder stays for the next one.
fn serve(shared: &Shared, lens: usize, feed: Feed, ready: &Mutex<Option<Encoder>>) -> io::Result<()> {
    let encoder = ready.lock().unwrap().take();
    let encoder = encoder.map_or_else(Encoder::start, Ok)?;
    let start = Instant::now();
    let head = encoder.head.lock().unwrap().clone();
    if feed.write(&head).is_err() || !feed.stays() {
        *ready.lock().unwrap() = Some(encoder);
        return Ok(());
    }
    shared.open[lens].fetch_add(1, Ordering::Relaxed);
    let _ = encoder.reader.send((feed.into(), head.len()));
    stream(shared, encoder, start);
    shared.open[lens].fetch_sub(1, Ordering::Relaxed);
    *ready.lock().unwrap() = Encoder::start().ok();
    Ok(())
}

fn stream(shared: &Shared, mut encoder: Encoder, start: Instant) {
    let (plain, mut sent) = (plain(), FIRST);
    while !shared.stopped() {
        let newest = shared.picture.lock().unwrap().clone();
        let fresh = newest.filter(|(at, _)| at.elapsed() < Duration::from_secs(1));
        // Ends when Android closes the camera: the encoder loses its reader.
        if encoder.pictures.write_all(fresh.as_ref().map_or(&plain, |(_, picture)| picture)).is_err() {
            break;
        }
        sent += 1;
        let due = Duration::from_secs_f64(f64::from(sent) / f64::from(RATE)).saturating_sub(AHEAD);
        thread::sleep(due.saturating_sub(start.elapsed()));
    }
    let _ = encoder.program.child.kill();
}

/// Looks at the game's window, only while a camera is open. The back one shares the
/// game also with the phone put away; the front one needs it in the character's hand.
fn watch(shared: &Shared, window: &Window) {
    let wanted = || shared.lens().filter(|&lens| (lens == Lens::Back || shared.visible.load(Ordering::Relaxed)) && !shared.stopped());
    while !shared.stopped() {
        let Some(lens) = wanted() else {
            thread::sleep(Duration::from_millis(30));
            continue;
        };
        // The mod needs a moment to point the game's camera.
        thread::sleep(Duration::from_millis(350));
        let (mut count, start) = (0u32, Instant::now());
        let filmed = window.film(lens == Lens::Back, PICTURE, &mut |picture| {
            if let Some(picture) = picture {
                count += 1;
                *shared.picture.lock().unwrap() = Some((Instant::now(), Arc::new(picture.to_vec())));
            }
            wanted() == Some(lens)
        });
        if let Err(error) = filmed {
            println!("[Camera] {error}");
        }
        *shared.picture.lock().unwrap() = None;
        println!("[Camera] {lens:?}: {count} pictures, {:.0} a second", f64::from(count) / start.elapsed().as_secs_f64().max(0.1));
        if count == 0 {
            thread::sleep(Duration::from_secs(1));
        }
    }
}
