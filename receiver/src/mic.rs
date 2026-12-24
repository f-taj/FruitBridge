//! The PC's microphone for Android's apps. It is closed until the player turns
//! it on. The emulator reads a pipe instead of a sound card, so it cannot open
//! the microphone by itself: it gets silence until then. Nothing is kept.
use std::collections::VecDeque;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crate::notes::shell;
use crate::os::{self, Family, Feed, Recorder};

pub const RATE: u32 = 48_000;
/// 10 ms of what the emulator reads: 16 bit stereo.
const PIECE: usize = RATE as usize * 4 / 100;
/// More than this waiting means that the sound is late: the oldest is dropped.
const LATE: usize = 15 * PIECE;
const KEPT: usize = 5 * PIECE;

/// What the player sees.
pub const OFF: u8 = 0;
pub const ON: u8 = 1;
/// On, but the PC has not heard anything for a while.
pub const SILENT: u8 = 2;
pub const FAILED: u8 = 3;

type Waiting = Arc<Mutex<VecDeque<u8>>>;

pub struct Mic {
    name: String,
    waiting: Waiting,
    state: Arc<AtomicU8>,
    /// An app records, and the emulator reads our pipe for it.
    read: Arc<AtomicBool>,
    running: Mutex<Option<(Arc<AtomicBool>, JoinHandle<()>)>>,
    stop: Arc<AtomicBool>,
    servers: Vec<JoinHandle<()>>,
}

impl Mic {
    /// Must exist before the emulator starts. None: this system cannot do it yet.
    pub fn new() -> Option<Self> {
        let name = os::feed("Microphone");
        let (waiting, stop) = (Waiting::default(), Arc::new(AtomicBool::new(false)));
        let read = Arc::new(AtomicBool::new(false));
        let mut servers = Vec::new();
        // One more is ready when an app stops and another one starts.
        for _ in 0..os::FEEDS.min(2) {
            let first = Feed::new(&name).ok()?;
            let (name, waiting, stop, read) = (name.clone(), Arc::clone(&waiting), Arc::clone(&stop), Arc::clone(&read));
            servers.push(thread::spawn(move || {
                let mut feed = Ok(first);
                while let Ok(open) = feed {
                    let came = open.reader();
                    if stop.load(Ordering::Relaxed) {
                        break;
                    }
                    if came {
                        read.store(true, Ordering::Relaxed);
                        serve(&mut open.into(), &waiting, &stop);
                    }
                    feed = Feed::new(&name);
                }
            }));
        }
        Some(Self { name, waiting, state: Arc::default(), read, running: Mutex::default(), stop, servers })
    }

    /// The emulator's settings: it plays into nothing and records from our pipe.
    /// Its own `-audio` option knows only "none", and would leave it the PC's
    /// microphone.
    pub fn settings(&self) -> [(&str, &str); 5] {
        [("QEMU_AUDIO_DRV", "wav"), ("QEMU_WAV_IN_PATH", &self.name), ("QEMU_WAV_PATH", os::NOWHERE), ("QEMU_WAV_FREQUENCY", "48000"), ("QEMU_WAV_DAC_FIXED_CHANNELS", "2")]
    }

    /// Once: the emulator has just shown that it records from our pipe, and from
    /// nothing else. Only then may its sound reach Android.
    pub fn proved(&self) -> bool {
        self.read.swap(false, Ordering::Relaxed)
    }

    pub fn state(&self) -> u8 {
        self.state.load(Ordering::Relaxed)
    }

    pub fn toggle(&self, adb: PathBuf) {
        if self.close() {
            return;
        }
        let stop = Arc::new(AtomicBool::new(false));
        let (ended, state, waiting) = (Arc::clone(&stop), Arc::clone(&self.state), Arc::clone(&self.waiting));
        let worker = thread::spawn(move || {
            let result = Recorder::open().and_then(|recorder| {
                state.store(ON, Ordering::Relaxed);
                let _calls = Calls::start(adb.clone());
                let _repair = Repair::start(adb);
                listen(recorder, &waiting, &state, &ended)
            });
            if let Err(error) = result {
                println!("[Microphone] {error}");
                state.store(FAILED, Ordering::Relaxed);
                let until = Instant::now() + Duration::from_secs(4);
                while !ended.load(Ordering::Relaxed) && Instant::now() < until {
                    thread::sleep(Duration::from_millis(50));
                }
            }
            state.store(OFF, Ordering::Relaxed);
        });
        *self.running.lock().unwrap() = Some((stop, worker));
    }

    /// Returns whether it was on.
    pub fn close(&self) -> bool {
        let Some((stop, worker)) = self.running.lock().unwrap().take() else { return false };
        let on = !worker.is_finished();
        stop.store(true, Ordering::Relaxed);
        let _ = worker.join();
        self.waiting.lock().unwrap().clear();
        on
    }
}

impl Drop for Mic {
    fn drop(&mut self) {
        self.close();
        self.stop.store(true, Ordering::Relaxed);
        // One that waits for its reader gets one, and sees that it is over.
        while self.servers.iter().any(|server| !server.is_finished()) {
            os::wake(&self.name);
        }
    }
}

/// While an app records. The emulator stands still when it finds nothing to read,
/// so there is always something: silence fills every gap. A full pipe sets the pace.
fn serve(to: &mut File, waiting: &Mutex<VecDeque<u8>>, stop: &AtomicBool) {
    while !stop.load(Ordering::Relaxed) {
        let piece: Vec<u8> = {
            let mut waiting = waiting.lock().unwrap();
            if waiting.len() < PIECE { vec![0; PIECE] } else { waiting.drain(..PIECE).collect() }
        };
        if to.write_all(&piece).is_err() {
            break;
        }
    }
}

fn listen(mut recorder: Recorder, waiting: &Mutex<VecDeque<u8>>, state: &AtomicU8, stop: &AtomicBool) -> io::Result<()> {
    println!("[Microphone] On");
    let mut heard = Instant::now();
    while !stop.load(Ordering::Relaxed) {
        let sound = recorder.read()?;
        if sound.chunks_exact(2).any(|s| i16::from_le_bytes([s[0], s[1]]).unsigned_abs() > 100) {
            heard = Instant::now();
        }
        state.store(if heard.elapsed() < Duration::from_secs(5) { ON } else { SILENT }, Ordering::Relaxed);
        add(&mut waiting.lock().unwrap(), &sound);
    }
    println!("[Microphone] Off");
    Ok(())
}

/// From one channel to two, and never more than what is still worth hearing.
fn add(waiting: &mut VecDeque<u8>, mono: &[u8]) {
    waiting.extend(mono.chunks_exact(2).flat_map(|s| [s[0], s[1], s[0], s[1]]));
    if waiting.len() > LATE {
        let late = waiting.len() - KEPT;
        waiting.drain(..late);
    }
}

#[test]
fn late_sound_is_dropped() {
    let mut waiting = VecDeque::new();
    add(&mut waiting, &[1, 2, 3, 4]);
    assert_eq!(waiting, [1, 2, 1, 2, 3, 4, 3, 4]);
    for _ in 0..200 {
        add(&mut waiting, &[7; PIECE]);
        assert!(waiting.len() <= LATE && waiting.len() % 4 == 0);
    }
}

/// A pause of about 0.15 s in the emulator can stall Android's recording: it
/// stays open and hands out silence. Preferring another input for an instant
/// makes Android open it again, and the app keeps its call. The two numbers
/// belong to one build of Android, so no other build is ever sent them.
struct Repair {
    log: Option<Family>,
    worker: Option<JoinHandle<()>>,
}

impl Repair {
    const BUILD: &str = "13818094";
    const TAG: &str = "android.hardware.audio@7.1-impl.ranchu";

    fn start(adb: PathBuf) -> Self {
        let none = Self { log: None, worker: None };
        let build = shell(&adb, "getprop ro.build.version.incremental").output();
        if !build.is_ok_and(|build| String::from_utf8_lossy(&build.stdout).trim() == Self::BUILD) {
            return none;
        }
        let mut command = shell(&adb, &format!("logcat -T 1 -v brief -s {}:W", Self::TAG));
        let Ok(mut log) = Family::start(command.stdout(Stdio::piped())) else { return none };
        let lines = BufReader::new(log.child.stdout.take().unwrap()).split(b'\n').map_while(Result::ok);
        let worker = thread::spawn(move || {
            // One input: the remote submix. Then every kind of recording forgets it.
            let device = "i32 1 i32 1 i32 1 i32 25 s16 0 s16 '' i32 -2147483392 i32 0 i32 0";
            let line = format!("for p in 1 5 6 7 9 10; do service call audio 174 i32 $p {device}; service call audio 175 i32 $p; done");
            let (mut last, mut wait) = (None::<Instant>, 2);
            for text in lines {
                let since = last.map_or(u64::MAX, |last| last.elapsed().as_secs());
                if since < wait || !String::from_utf8_lossy(&text).contains("pcm_readi failed") {
                    continue;
                }
                // Errors that go on right afterwards mean that it did not help.
                wait = if since <= wait + 1 { (wait * 2).min(30) } else { 2 };
                let _ = shell(&adb, &line).output();
                println!("[Microphone] Android's recording stalled and was opened again");
                last = Some(Instant::now());
            }
        });
        Self { log: Some(log), worker: Some(worker) }
    }
}

impl Drop for Repair {
    fn drop(&mut self) {
        if let Some(mut log) = self.log.take() {
            let _ = log.child.kill();
            let _ = log.child.wait();
        }
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

/// Lets a call go on when the player leaves its app. Android silences an app a
/// few seconds after that, a browser above all, and freezes it later. Only while
/// the microphone is on, which the game always shows, and undone with it.
struct Calls {
    stop: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
}

impl Calls {
    fn start(adb: PathBuf) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let over = Arc::clone(&stop);
        let worker = thread::spawn(move || {
            let run = |line: &str| shell(&adb, line).output().map(|out| String::from_utf8_lossy(&out.stdout).into_owned()).unwrap_or_default();
            // How long an app keeps what it may do in front: four hours.
            run("settings put global app_ops_constants top_state_settle_time=14400000,fg_service_state_settle_time=14400000,bg_state_settle_time=14400000");
            let mut kept = Vec::new();
            while !over.load(Ordering::Relaxed) {
                for app in recording(&run("dumpsys audio")) {
                    if !kept.contains(&app) {
                        run(&format!("cmd activity set-foreground-service-delegate --user 0 {app} start"));
                        kept.push(app);
                    }
                }
                thread::park_timeout(Duration::from_secs(2));
            }
            for app in kept {
                run(&format!("cmd activity set-foreground-service-delegate --user 0 {app} stop"));
            }
            run(FORGET);
        });
        Self { stop, worker: Some(worker) }
    }
}

impl Drop for Calls {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(worker) = self.worker.take() {
            worker.thread().unpark();
            let _ = worker.join();
        }
    }
}

const FORGET: &str = "settings delete global app_ops_constants";

/// Undoes what a session that ended suddenly has left in Android.
pub fn forget(adb: &Path) {
    let _ = shell(adb, FORGET).stdout(Stdio::null()).spawn().map(|mut child| thread::spawn(move || child.wait()));
}

/// The apps that record now, from `dumpsys audio`.
fn recording(list: &str) -> Vec<String> {
    let Some((_, list)) = list.split_once("RecordActivityMonitor") else { return Vec::new() };
    list.lines()
        .filter(|line| line.contains("source client="))
        .filter_map(|line| line.split_once(" pack:")?.1.split_whitespace().next())
        .filter(|app| app.contains('.') && app.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_'))
        .map(str::to_string)
        .collect()
}

#[test]
fn only_apps_that_record_are_kept() {
    let line = |app: &str| format!(" session:9 -- source client=MIC, dev=MIC -- uid:10150 -- patch:18 -- pack:{app} -- format client=x\n");
    let list = format!("{}\nRecordActivityMonitor dump time: 1\n{}{}{}", line("too.early"), line("com.android.chrome"), line("a.b;reboot"), line("root"));
    assert_eq!(recording(&list), ["com.android.chrome"]);
    assert!(recording("nothing").is_empty());
}
