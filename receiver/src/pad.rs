//! A controller for Android. Android's own `uinput` tool makes it, through ADB,
//! and it goes away with that tool. It has a thread of its own, because ADB can
//! take a second and touches must not wait for it.
use std::io::Write;
use std::path::PathBuf;
use std::process::{ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crate::os::{self, Family};

/// Buttons as bits, two sticks (down and right are positive) and two triggers.
pub const FIELDS: usize = 7;
type State = [i32; FIELDS];

/// Linux codes of the buttons, by bit. The D-pad follows: up, down, left, right.
const BUTTONS: [u32; 11] = [304, 305, 307, 308, 310, 311, 314, 315, 316, 317, 318];
const UP: usize = BUTTONS.len();
const AXES: [u32; FIELDS - 1] = [0, 1, 3, 4, 2, 5];

/// These ids select Android's stock layout for a common USB controller.
fn device() -> String {
    let axis = |code: u32, low: i32, high: i32, flat: i32| {
        format!(r#"{{"code":{code},"info":{{"value":0,"minimum":{low},"maximum":{high},"fuzz":0,"flat":{flat},"resolution":0}}}}"#)
    };
    let axes = [0, 1, 3, 4].map(|code| axis(code, -32768, 32767, 128)).into_iter();
    let axes = axes.chain([2, 5].map(|code| axis(code, 0, 255, 0))).chain([16, 17].map(|code| axis(code, -1, 1, 0)));
    format!(
        r#"{{"id":1,"command":"register","name":"FruitBridge Controller","vid":1118,"pid":654,"bus":"usb","configuration":[{{"type":100,"data":[1,3]}},{{"type":101,"data":{BUTTONS:?}}},{{"type":103,"data":[0,1,2,3,4,5,16,17]}}],"abs_info":[{}]}}"#,
        axes.collect::<Vec<_>>().join(",")
    )
}

/// What changed, as one report. Empty: nothing did.
fn report(old: &State, new: &State) -> Vec<i32> {
    let mut events = Vec::new();
    let bit = |state: &State, bit: usize| state[0] >> bit & 1;
    for (i, &code) in BUTTONS.iter().enumerate() {
        if bit(old, i) != bit(new, i) {
            events.extend([1, code as i32, bit(new, i)]);
        }
    }
    for (code, low) in [(17, UP), (16, UP + 2)] {
        let value = |state: &State| bit(state, low + 1) - bit(state, low);
        if value(old) != value(new) {
            events.extend([3, code, value(new)]);
        }
    }
    for (i, &code) in AXES.iter().enumerate() {
        if old[i + 1] != new[i + 1] {
            events.extend([3, code as i32, new[i + 1]]);
        }
    }
    if !events.is_empty() {
        events.extend([0, 0, 0]);
    }
    events
}

struct Device {
    tool: Family,
    input: ChildStdin,
    /// Android needs a moment to open a new device. Earlier events are lost.
    ready: Instant,
}

impl Device {
    fn new(adb: &PathBuf) -> std::io::Result<Self> {
        let mut command = Command::new(adb);
        // The emulator's own ADB server, never the one of the user's phone.
        command.args(["-s", "emulator-5584", "shell", "-T", "uinput -"]).envs(os::PRIVATE_ADB);
        command.stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null());
        let mut tool = Family::start(&mut command)?;
        let mut input = tool.child.stdin.take().unwrap();
        writeln!(input, "{}", device())?;
        Ok(Self { tool, input, ready: Instant::now() + Duration::from_millis(1500) })
    }

    fn send(&mut self, events: &[i32]) -> std::io::Result<()> {
        writeln!(self.input, r#"{{"id":1,"command":"inject","events":{events:?}}}"#)
    }

    /// Closing its input ends the tool, and Android lets the controller go.
    fn close(self) {
        let Self { mut tool, input, .. } = self;
        drop(input);
        let end = Instant::now() + Duration::from_secs(1);
        while matches!(tool.child.try_wait(), Ok(None)) && Instant::now() < end {
            thread::sleep(Duration::from_millis(20));
        }
        let _ = tool.child.kill();
        let _ = tool.child.wait();
    }
}

pub struct Pad {
    /// A changed field, or None to take the controller away.
    changes: Option<Sender<Option<(usize, i32)>>>,
    worker: Option<JoinHandle<()>>,
}

impl Pad {
    pub fn new(adb: PathBuf) -> Self {
        let (changes, news) = mpsc::channel();
        let worker = thread::spawn(move || {
            let (mut sent, mut wanted): (State, State) = Default::default();
            let mut device: Option<Device> = None;
            let mut retry = Instant::now();
            loop {
                // Only a controller with news that cannot go out yet needs a clock.
                let first = if sent == wanted { news.recv().map_err(|_| RecvTimeoutError::Disconnected) } else { news.recv_timeout(Duration::from_millis(50)) };
                let first = match first {
                    Ok(change) => Some(change),
                    Err(RecvTimeoutError::Timeout) => None,
                    Err(RecvTimeoutError::Disconnected) => break,
                };
                for change in first.into_iter().chain(news.try_iter()) {
                    match change {
                        Some((field, value)) => wanted[field] = value,
                        None => {
                            (sent, wanted) = Default::default();
                            if let Some(device) = device.take() {
                                device.close();
                            }
                        }
                    }
                }
                let events = report(&sent, &wanted);
                if events.is_empty() || Instant::now() < retry {
                    continue;
                }
                if device.is_none() {
                    match Device::new(&adb) {
                        Ok(new) => device = Some(new),
                        Err(error) => {
                            println!("[Pad] {error}");
                            retry = Instant::now() + Duration::from_secs(5);
                        }
                    }
                }
                let Some(open) = device.as_mut().filter(|device| Instant::now() >= device.ready) else { continue };
                if let Err(error) = open.send(&events) {
                    println!("[Pad] {error}");
                    (device, sent) = (None, Default::default());
                    retry = Instant::now() + Duration::from_secs(5);
                    continue;
                }
                sent = wanted;
            }
            if let Some(device) = device {
                device.close();
            }
        });
        Self { changes: Some(changes), worker: Some(worker) }
    }

    pub fn change(&self, change: Option<(usize, i32)>) {
        if let Some(changes) = &self.changes {
            let _ = changes.send(change);
        }
    }
}

impl Drop for Pad {
    fn drop(&mut self) {
        self.changes = None;
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

#[test]
fn reports_hold_only_what_changed() {
    let rest = State::default();
    assert_eq!(report(&rest, &rest), []);
    let mut state = rest;
    state[0] = 1 | 1 << UP; // A, and up on the D-pad.
    state[1] = -32768;
    state[6] = 255;
    assert_eq!(report(&rest, &state), [1, 304, 1, 3, 17, -1, 3, 0, -32768, 3, 5, 255, 0, 0, 0]);
    let mut next = state;
    next[0] = 1 << (UP + 3);
    assert_eq!(report(&state, &next), [1, 304, 0, 3, 17, 0, 3, 16, 1, 0, 0, 0]);
    let text = device();
    assert_eq!(text.matches('{').count(), text.matches('}').count());
}
