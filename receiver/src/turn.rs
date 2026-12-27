//! Which way up Android is. An app turns it by itself, like a video that fills
//! the screen. The player can turn it by hand too, and back. The emulator's
//! picture stays upright either way: a turned one lies on its side in it.
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use crate::notes::shell;
use crate::os::Family;

const READ: &str = "dumpsys window displays | grep -m1 -oE 'mCurrentRotation=ROTATION_[0-9]+'";
const RELEASE: &str = "cmd window fixed-to-user-rotation default; cmd window user-rotation free";

#[derive(Clone, Copy, Default, PartialEq)]
enum Forced {
    #[default]
    No,
    Player,
    Camera,
}

pub struct Turn {
    adb: PathBuf,
    /// Quarter turns: 1 and 3 are landscape.
    now: AtomicU8,
    /// Who chose it, against the app.
    forced: Mutex<Forced>,
    /// How the player holds the game's phone.
    side: AtomicBool,
    released: AtomicBool,
}

impl Turn {
    pub fn new(adb: PathBuf) -> Arc<Self> {
        Arc::new(Self { adb, now: AtomicU8::new(0), forced: Mutex::default(), side: AtomicBool::new(false), released: AtomicBool::new(false) })
    }

    pub fn now(&self) -> u8 {
        self.now.load(Ordering::Relaxed)
    }

    fn read(&self, text: &str) {
        if let Some(turn) = parse(text) {
            self.now.store(turn, Ordering::Relaxed);
        }
    }

    fn run(&self, line: &str) {
        if let Ok(out) = shell(&self.adb, line).output() {
            self.read(&String::from_utf8_lossy(&out.stdout));
        }
    }

    /// The other way, whatever the app wants; then back to what the app wants.
    pub fn flip(self: &Arc<Self>) {
        let this = Arc::clone(self);
        thread::spawn(move || {
            // Pressed again while it turns: once is enough.
            let Ok(mut forced) = this.forced.try_lock() else { return };
            this.run(READ);
            let before = this.now() & 1;
            if std::mem::take(&mut *forced) != Forced::No {
                this.run(&format!("{RELEASE}; sleep .7; {READ}"));
                if this.now() & 1 != before {
                    return;
                }
            }
            *forced = Forced::Player;
            this.force(1 - before);
        });
    }

    /// As the player holds the game's phone: on its side whatever the app wants, until it is
    /// upright again.
    pub fn hold(self: &Arc<Self>, side: bool) {
        self.side.store(side, Ordering::Release);
        let this = Arc::clone(self);
        thread::spawn(move || {
            // One after the other, and each does what was wanted last.
            let mut forced = this.forced.lock().unwrap();
            let side = this.side.load(Ordering::Acquire);
            *forced = Forced::Player;
            this.force(side.into());
            if side {
                return;
            }
            this.run(&format!("{RELEASE}; sleep .7; {READ}"));
            if this.now() & 1 == 0 {
                *forced = Forced::No;
            } else {
                this.force(0);
            }
        });
    }

    fn force(&self, turn: u8) {
        self.run(&format!("cmd window user-rotation lock {turn}; cmd window fixed-to-user-rotation enabled; sleep .2; {READ}"));
    }

    /// Landscape while an app uses the back camera, which shares the wide picture of
    /// the game: tiny on an upright screen. The player can still turn it by hand.
    pub fn camera(self: &Arc<Self>, open: bool) {
        let this = Arc::clone(self);
        thread::spawn(move || {
            let mut forced = this.forced.lock().unwrap();
            if !open {
                if *forced == Forced::Camera {
                    *forced = Forced::No;
                    this.run(&format!("{RELEASE}; sleep .7; {READ}"));
                }
                return;
            }
            this.run(READ);
            if *forced == Forced::No && this.now() & 1 == 0 {
                *forced = Forced::Camera;
                this.force(1);
            }
        });
    }
}

fn parse(text: &str) -> Option<u8> {
    match text.trim().rsplit_once("ROTATION_")?.1 {
        "0" => Some(0),
        "90" => Some(1),
        "180" => Some(2),
        "270" => Some(3),
        _ => None,
    }
}

/// Follows Android while the phone is out.
pub struct Watch {
    stop: Arc<AtomicBool>,
    log: Arc<Mutex<Option<Family>>>,
    worker: Option<JoinHandle<()>>,
}

impl Watch {
    pub fn start(turn: &Arc<Turn>) -> Self {
        let (stop, log) = (Arc::new(AtomicBool::new(false)), Arc::new(Mutex::new(None::<Family>)));
        let (over, open, turn) = (Arc::clone(&stop), Arc::clone(&log), Arc::clone(turn));
        let worker = thread::spawn(move || {
            while !over.load(Ordering::Acquire) {
                // Android remembers a choice of the player from an earlier session.
                let first = if turn.released.load(Ordering::Relaxed) { "" } else { RELEASE };
                let line = format!("{first}\nwhile {READ}; do sleep .4; done");
                let Ok(mut family) = Family::start(shell(&turn.adb, &line).stdout(Stdio::piped())) else { return };
                let lines = BufReader::new(family.child.stdout.take().unwrap()).lines();
                {
                    let mut open = open.lock().unwrap();
                    if over.load(Ordering::Acquire) {
                        let _ = family.child.kill();
                    }
                    *open = Some(family);
                }
                for line in lines.map_while(Result::ok) {
                    turn.read(&line);
                    turn.released.store(true, Ordering::Relaxed);
                }
                if let Some(mut family) = open.lock().unwrap().take() {
                    let _ = family.child.kill();
                    let _ = family.child.wait();
                }
                thread::park_timeout(Duration::from_secs(1));
            }
        });
        Self { stop, log, worker: Some(worker) }
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(family) = self.log.lock().unwrap().as_mut() {
            let _ = family.child.kill();
        }
        if let Some(worker) = self.worker.take() {
            worker.thread().unpark();
            let _ = worker.join();
        }
    }
}

#[test]
fn androids_answer_is_understood() {
    assert_eq!(parse("mCurrentRotation=ROTATION_90\n"), Some(1));
    assert_eq!(parse("mCurrentRotation=ROTATION_270"), Some(3));
    assert_eq!((parse("mCurrentRotation=ROTATION_0"), parse(""), parse("ROTATION_45")), (Some(0), None, None));
}
