//! The PC's microphone for Android's apps. It is closed until the player turns
//! it on, and the emulator itself never opens it. Nothing is kept.
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crate::grpc::{self, Upload};
use crate::notes::shell;
use crate::os::{Family, Recorder};

pub const RATE: u32 = 48_000;

/// What the player sees.
pub const OFF: u8 = 0;
pub const ON: u8 = 1;
/// On, but the PC has not heard anything for a while.
pub const SILENT: u8 = 2;
pub const FAILED: u8 = 3;

pub struct Mic {
    port: u16,
    token: String,
    adb: PathBuf,
    state: Arc<AtomicU8>,
    running: Option<(Arc<AtomicBool>, JoinHandle<()>)>,
}

/// One packet for the emulator: 16 bit mono.
pub fn packet(sound: &[u8]) -> Vec<u8> {
    let mut format = Vec::new();
    grpc::number(&mut format, 1, RATE.into());
    grpc::number(&mut format, 3, 1); // Signed 16 bit.
    grpc::number(&mut format, 4, 1); // In real time: what is late is dropped.
    let mut packet = Vec::new();
    grpc::bytes(&mut packet, 1, &format);
    grpc::bytes(&mut packet, 3, sound);
    packet
}

impl Mic {
    pub fn new(port: u16, token: String, adb: PathBuf) -> Self {
        Self { port, token, adb, state: Arc::default(), running: None }
    }

    pub fn state(&self) -> Arc<AtomicU8> {
        Arc::clone(&self.state)
    }

    pub fn toggle(&mut self) {
        if self.stop() {
            return;
        }
        let stop = Arc::new(AtomicBool::new(false));
        let (ended, state) = (Arc::clone(&stop), Arc::clone(&self.state));
        let (port, token, adb) = (self.port, self.token.clone(), self.adb.clone());
        let worker = thread::spawn(move || {
            let repair = Repair::start(adb);
            if let Err(error) = listen(port, &token, &state, &ended) {
                println!("[Microphone] {error}");
                state.store(FAILED, Ordering::Relaxed);
                let until = Instant::now() + Duration::from_secs(4);
                while !ended.load(Ordering::Relaxed) && Instant::now() < until {
                    thread::sleep(Duration::from_millis(50));
                }
            }
            drop(repair);
            state.store(OFF, Ordering::Relaxed);
        });
        self.running = Some((stop, worker));
    }

    /// Returns whether it was on.
    fn stop(&mut self) -> bool {
        let Some((stop, worker)) = self.running.take() else { return false };
        let on = !worker.is_finished();
        stop.store(true, Ordering::Relaxed);
        let _ = worker.join();
        on
    }
}

impl Drop for Mic {
    fn drop(&mut self) {
        self.stop();
    }
}

fn listen(port: u16, token: &str, state: &AtomicU8, stop: &AtomicBool) -> std::io::Result<()> {
    let mut recorder = Recorder::open()?;
    let upload = Upload::start(port, token, "injectAudio")?;
    state.store(ON, Ordering::Relaxed);
    println!("[Microphone] On");
    let mut heard = Instant::now();
    while !stop.load(Ordering::Relaxed) {
        let sound = recorder.read()?;
        let loud = sound.chunks_exact(2).any(|s| i16::from_le_bytes([s[0], s[1]]).unsigned_abs() > 100);
        if loud {
            heard = Instant::now();
        }
        state.store(if heard.elapsed() < Duration::from_secs(5) { ON } else { SILENT }, Ordering::Relaxed);
        if !sound.is_empty() {
            upload.send(&packet(&sound))?;
        }
    }
    println!("[Microphone] Off");
    Ok(())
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
