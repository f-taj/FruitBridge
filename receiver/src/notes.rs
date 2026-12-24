//! Android's notifications, for the game to show while the phone is put away.
//! Android logs every new one. Its text is then read once: nothing is polled.
//! The texts are private: they never go into our own log.
use std::collections::HashSet;
use std::io::{self, BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex, mpsc};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::os::{self, Family};

/// A command inside our Android.
pub fn shell(adb: &Path, line: &str) -> Command {
    let mut command = Command::new(adb);
    // The emulator's own ADB server, never the one of the user's phone.
    command.args(["-s", "emulator-5584", "shell", "-T", line]).envs(os::PRIVATE_ADB);
    command.stdin(Stdio::null()).stderr(Stdio::null());
    os::quiet(&mut command);
    command
}

/// Anything else that ADB does with our Android. Returns what it answers.
pub fn tool(adb: &Path, args: &[&str]) -> io::Result<String> {
    let mut command = Command::new(adb);
    command.args(["-s", "emulator-5584"]).args(args).envs(os::PRIVATE_ADB).stdin(Stdio::null());
    let output = os::quiet(&mut command).output()?;
    if !output.status.success() {
        return Err(io::Error::other(String::from_utf8_lossy(&output.stderr).trim().to_string()));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

#[derive(Clone, Debug, Hash, PartialEq, Eq)]
struct Note {
    id: String,
    /// In milliseconds since 1970, or 0 when the app gives none.
    when: u128,
    title: String,
    text: String,
}

/// The notifications a person would want to know about, from `dumpsys`.
fn read(dump: &str) -> Vec<Note> {
    let list = dump.split_once("Notification List:").map_or("", |(_, rest)| rest);
    let list = list.split("\n  mArchive=").next().unwrap_or("");
    let mut notes = Vec::new();
    for record in list.split("\n    NotificationRecord(").skip(1) {
        let line = |start: &str| record.lines().find_map(|line| line.trim_start().strip_prefix(start)).unwrap_or("");
        // "String (Hello)", also over several lines, or "null".
        let text = |start: &str| {
            let Some((_, rest)) = record.split_once(&format!(" {start}=")) else { return String::new() };
            let value = rest.split("\n                android.").next().unwrap_or("");
            let value = value.split("\n            }").next().unwrap_or("");
            let Some((_, value)) = value.split_once(" (") else { return String::new() };
            let value = value.trim_end();
            let value = value.strip_suffix(')').unwrap_or(value);
            // Marks for the direction of the text would show as boxes.
            value.chars().map(|c| if c.is_control() { ' ' } else { c }).filter(|c| !matches!(c, '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')).collect()
        };
        let head = record.lines().next().unwrap_or("");
        let field = |name: &str| head.split_once(name).and_then(|(_, rest)| rest.split([' ', ':']).next()).unwrap_or("");
        let importance: u32 = field("importance=").parse().unwrap_or(0);
        let flags = line("flags=");
        let system = matches!(field("pkg="), "android" | "com.android.systemui");
        // A running call is an ongoing one too, but it asks for attention.
        if system || importance < 3 || flags.contains("GROUP_SUMMARY") || (importance < 4 && flags.contains("ONGOING")) {
            continue;
        }
        let note = Note { id: line("key=").into(), when: line("when=").split('/').next().and_then(|when| when.parse().ok()).unwrap_or(0), title: text("android.title"), text: text("android.text") };
        if !note.title.is_empty() || !note.text.is_empty() {
            notes.push(note);
        }
    }
    notes
}

fn current(adb: &Path) -> Option<Vec<Note>> {
    let output = shell(adb, "dumpsys notification --noredact").output().ok()?;
    output.status.success().then(|| read(&String::from_utf8_lossy(&output.stdout)))
}

/// Watches while it exists.
pub struct Notes {
    /// What is listening now, and whether to go on.
    state: Arc<Mutex<(Option<Family>, bool)>>,
    worker: Option<JoinHandle<()>>,
}

impl Notes {
    pub fn start(adb: PathBuf, tell: impl Fn(&str) + Send + 'static) -> Self {
        let state = Arc::new(Mutex::new((None, true)));
        let shared = Arc::clone(&state);
        let worker = thread::spawn(move || {
            let mut known: Option<HashSet<Note>> = None;
            // Android announces the unread ones again after every start.
            let began = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |now| now.as_millis());
            loop {
                let lines = {
                    let mut state = shared.lock().unwrap();
                    if !state.1 {
                        break;
                    }
                    let mut command = shell(&adb, "logcat -b events -v raw -T 1 -s notification_enqueue");
                    match Family::start(command.stdout(Stdio::piped())) {
                        Ok(mut family) => {
                            let output = family.child.stdout.take();
                            state.0 = Some(family);
                            output
                        }
                        Err(error) => {
                            println!("[Notes] {error}");
                            None
                        }
                    }
                };
                let (news, arrived) = mpsc::channel();
                let reader = lines.map(|lines| thread::spawn(move || BufReader::new(lines).split(b'\n').map_while(Result::ok).all(|_| news.send(()).is_ok())));
                while arrived.recv().is_ok() {
                    // The log comes before the notification itself, up to seconds
                    // before on a busy PC: look again a little later. A download
                    // reports all the time, so new lines alone cause no reading.
                    for wait in [300, 1000, 2500] {
                        let end = Instant::now() + Duration::from_millis(wait);
                        while Instant::now() < end && shared.lock().unwrap().1 {
                            thread::sleep(Duration::from_millis(50));
                        }
                        if wait < 2500 {
                            arrived.try_iter().for_each(drop);
                        }
                        let Some(now) = current(&adb) else { continue };
                        if let Some(known) = &known {
                            for note in now.iter().filter(|note| (note.when == 0 || note.when >= began) && !known.contains(note)) {
                                tell(&format!("{}\n{}", note.title, note.text));
                            }
                        }
                        known = Some(now.into_iter().collect());
                    }
                }
                if let Some(reader) = reader {
                    let _ = reader.join();
                }
                thread::park_timeout(Duration::from_secs(5));
            }
        });
        Self { state, worker: Some(worker) }
    }
}

impl Drop for Notes {
    fn drop(&mut self) {
        {
            let mut state = self.state.lock().unwrap();
            state.1 = false;
            if let Some(mut family) = state.0.take() {
                let _ = family.child.kill();
                let _ = family.child.wait();
            }
        }
        if let Some(worker) = self.worker.take() {
            worker.thread().unpark();
            let _ = worker.join();
        }
    }
}

#[test]
fn reads_only_what_matters() {
    let record = |pkg: &str, importance: u32, flags: &str, title: &str, text: &str| {
        format!(
            "\n    NotificationRecord(0x01: pkg={pkg} user=UserHandle{{0}} id=1 tag=a importance={importance} key=0|{pkg}|1: Notification(channel=x))\n      flags={flags}\n      key=0|{pkg}|1\n            when=5/5\n            extras={{\n                android.title={title}\n                android.subText=null\n                android.text={text}\n                android.showWhen=Boolean (true)\n            }}\n      publicNotification=\n                android.title=String (Hidden)\n"
        )
    };
    let dump = [
        "Current state:\n  Notification List:".into(),
        record("android", 3, "0", "String (System)", "String (no)"),
        record("com.chat", 4, "AUTO_CANCEL", "String (\u{202a}Ana (work)\u{202c})", "SpannableString (one\ntwo (2))"),
        record("com.chat", 4, "AUTO_CANCEL|GROUP_SUMMARY", "String (Two chats)", "null"),
        record("com.music", 3, "ONGOING_EVENT", "String (Song)", "null"),
        record("com.phone", 4, "ONGOING_EVENT", "String (555-0123)", "String (Incoming call)"),
        record("com.quiet", 2, "0", "String (Quiet)", "null"),
        "\n  mArchive=Archive (0 notifications)\n    NotificationRecord(0x01: pkg=old importance=4".into(),
    ]
    .concat();
    let notes = read(&dump);
    let found: Vec<_> = notes.iter().map(|note| (note.title.as_str(), note.text.as_str())).collect();
    assert!(notes.iter().all(|note| note.when == 5));
    assert_eq!(found, [("Ana (work)", "one two (2)"), ("555-0123", "Incoming call")]);
}
