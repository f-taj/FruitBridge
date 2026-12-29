//! Android's notifications, for the game to show while the phone is put away.
//! Android logs every new one. Its text is then read once: nothing is polled.
//! The texts are private: they never go into our own log.
use std::collections::HashSet;
use std::io::{self, BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex, mpsc};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::input::Answer;
use crate::answer_of;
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
    app: String,
    /// In milliseconds since 1970, or 0 when the app gives none.
    when: u128,
    title: String,
    text: String,
    /// A call that waits for an answer.
    ringing: bool,
    /// Its changes should not call for attention, only its arrival.
    once: bool,
}

/// The value after "android.title=": "String (Hello)", also over several lines, or
/// "null". How far the lines are moved in depends on Android's version.
fn extra(record: &str, name: &str) -> String {
    let mut lines = record.lines();
    let start = format!("{name}=");
    let Some(first) = lines.find(|line| line.trim_start().starts_with(&start)) else { return String::new() };
    let deep = first.len() - first.trim_start().len();
    let mut value = first.trim_start()[start.len()..].to_string();
    for line in lines {
        let inner = line.trim_start();
        let depth = line.len() - inner.len();
        let next = depth == deep && inner.split_once('=').is_some_and(|(name, _)| name.contains('.') && !name.contains(' '));
        if next || (inner == "}" && depth < deep) {
            break;
        }
        value.push('\n');
        value.push_str(line);
    }
    let Some((_, value)) = value.split_once(" (") else { return String::new() };
    let value = value.trim_end();
    let value = value.strip_suffix(')').unwrap_or(value);
    // Marks for the direction of the text would show as boxes.
    value.chars().map(|c| if c.is_control() { ' ' } else { c }).filter(|c| !matches!(c, '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')).collect()
}

/// Android's flags: as words, or as one number before Android 15.
fn flag(flags: &str, word: &str, bit: u32) -> bool {
    match flags.trim().strip_prefix("0x") {
        Some(number) => u32::from_str_radix(number, 16).is_ok_and(|flags| flags & bit != 0),
        None => flags.contains(word),
    }
}

/// The notifications a person would want to know about, from `dumpsys`.
fn read(dump: &str) -> Vec<Note> {
    let list = dump.split_once("Notification List:").map_or("", |(_, rest)| rest);
    let list = list.split("\n  mArchive=").next().unwrap_or("");
    let mut notes = Vec::new();
    for record in list.split("\n    NotificationRecord(").skip(1) {
        let line = |start: &str| record.lines().find_map(|line| line.trim_start().strip_prefix(start)).unwrap_or("");
        let head = record.lines().next().unwrap_or("");
        let field = |name: &str| head.split_once(name).and_then(|(_, rest)| rest.split([' ', ':', ')']).next()).unwrap_or("");
        let importance: u32 = field("importance=").parse().unwrap_or(0);
        let flags = line("flags=");
        let app = field("pkg=");
        // Do not disturb holds this one back.
        if matches!(app, "android" | "com.android.systemui") || line("mIntercept=") == "true" {
            continue;
        }
        // Newer calls say what they are. Others fill the screen until they are answered.
        let ringing = field("category=") == "call"
            && match line("android.callType=") {
                "" => !matches!(line("fullscreenIntent="), "" | "null"),
                kind => kind.contains("(1)"),
            };
        // A running call is an ongoing one too, but it asks for attention.
        let ongoing = flag(flags, "ONGOING", 2);
        if !ringing && (importance < 3 || flag(flags, "GROUP_SUMMARY", 0x200) || (importance < 4 && ongoing)) {
            continue;
        }
        let note = Note {
            id: line("key=").into(),
            app: app.into(),
            when: line("when=").split('/').next().and_then(|when| when.parse().ok()).unwrap_or(0),
            title: extra(record, "android.title"),
            text: extra(record, "android.text"),
            ringing,
            once: flag(flags, "ONLY_ALERT_ONCE", 8),
        };
        if ringing || !note.title.is_empty() || !note.text.is_empty() {
            notes.push(note);
        }
    }
    notes
}

/// What the player does not know yet, the newest last: Android lists by importance.
fn fresh<'a>(now: &'a [Note], known: &HashSet<Note>, since: u128) -> Vec<&'a Note> {
    let told = |note: &Note| known.contains(note) || (note.once && known.iter().any(|old| old.id == note.id));
    let mut new: Vec<_> = now.iter().filter(|note| !note.ringing && (note.when == 0 || note.when >= since) && !told(note)).collect();
    new.sort_by_key(|note| note.when);
    new
}

/// Runs a line inside Android.
type Shell = Box<dyn Fn(&str) -> Command + Send + Sync>;

/// What was shown last, and Android's side of it: the player can open or answer it.
pub struct Desk {
    shell: Shell,
    /// Older ones are not new: Android announces the unread ones again after every start.
    since: u128,
    last: Mutex<Option<Note>>,
    /// The call that rings, and whether it is one of the phone itself. Android can
    /// answer only those from outside, not the ones of apps.
    call: Mutex<Option<(Note, bool)>>,
    /// Android's list is open for one notification: a second press waits for nothing.
    opening: Mutex<()>,
}

const RINGS: &str = "dumpsys telephony.registry | grep -q mCallState=1";

/// Opens an app as its icon does. None: this is no name of an app.
fn open(app: &str) -> Option<String> {
    let good = !app.is_empty() && app.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'_'));
    good.then(|| {
        format!("a=$(cmd package resolve-activity --brief -a android.intent.action.MAIN -c android.intent.category.LAUNCHER {app} | tail -n 1); case \"$a\" in */*) am start -n \"$a\";; esac")
    })
}

/// What is on Android's screen, as text. The file holds private texts: it does not stay.
const SHADE: &str = "f=/data/local/tmp/fruitbridge-shade.xml; cmd statusbar expand-notifications; sleep 0.4; uiautomator dump --compressed $f >/dev/null; cat $f; rm -f $f";

/// The middle of the notification with this title in Android's open list. Two can have
/// the same title: the one with this text goes first.
fn find(screen: &str, title: &str, text: &str) -> Option<(i32, i32)> {
    let nodes: Vec<&str> = screen.split("<node ").skip(1).collect();
    let value = |node: &str, name: &str| {
        let value = node.split_once(&format!("{name}=\""))?.1.split('"').next()?;
        let value = value.replace("&#10;", " ").replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'");
        Some(value.replace("&#39;", "'").replace("&amp;", "&"))
    };
    let is = |node: &str, wanted: &str| !wanted.is_empty() && value(node, " text").or_else(|| value(node, "text")).is_some_and(|text| text == wanted);
    let titles: Vec<usize> = (0..nodes.len()).filter(|&at| is(nodes[at], title)).collect();
    let near = |at: usize| nodes[at + 1..].iter().take(7).take_while(|node| !is(node, title)).any(|node| is(node, text));
    let at = *titles.iter().find(|&&at| near(at)).or(titles.first())?;
    let bounds = value(nodes[at], "bounds")?;
    let sides: Vec<i32> = bounds.split(['[', ']', ',']).filter_map(|side| side.parse().ok()).collect();
    let [left, top, right, bottom] = sides[..] else { return None };
    (right > left && bottom > top).then_some(((left + right) / 2, (top + bottom) / 2))
}

impl Desk {
    /// Taps the notification itself, as a finger would. If it is not there any more,
    /// or Android does not tell where it is, its app opens.
    fn open(&self, note: &Note) -> bool {
        let Ok(_one) = self.opening.try_lock() else { return true };
        let screen = self.run(SHADE).output().map(|output| String::from_utf8_lossy(&output.stdout).into_owned()).unwrap_or_default();
        let line = match find(&screen, &note.title, &note.text) {
            Some((x, y)) => Some(format!("input tap {x} {y}")),
            None => open(&note.app).map(|open| format!("cmd statusbar collapse; {open}")),
        };
        line.is_some_and(|line| self.does(&line))
    }

    fn does(&self, line: &str) -> bool {
        self.run(line).stdout(Stdio::null()).status().is_ok_and(|status| status.success())
    }

    pub fn new(since: u128, shell: impl Fn(&str) -> Command + Send + Sync + 'static) -> Arc<Self> {
        Arc::new(Self { shell: Box::new(shell), since, last: Mutex::default(), call: Mutex::default(), opening: Mutex::default() })
    }

    fn run(&self, line: &str) -> Command {
        (self.shell)(line)
    }

    fn current(&self, over: &impl Fn() -> bool) -> Option<Vec<Note>> {
        // What Android has archived is long, and nobody reads it here.
        let text = answer_of(&mut self.run("dumpsys notification --noredact | sed '/^  mArchive=/q'"), Duration::from_secs(10), over).ok()?;
        let text = String::from_utf8_lossy(&text);
        text.contains("  mArchive=").then(|| read(&text))
    }

    /// ADB takes a moment: nobody waits for it.
    pub fn answer(self: &Arc<Self>, answer: Answer) {
        let desk = Arc::clone(self);
        thread::spawn(move || {
            let call = desk.call.lock().unwrap().clone();
            let done = match (answer, call) {
                // Only while it rings: at another moment these keys do something else.
                (Answer::Accept, Some((_, true))) => desk.does(&format!("{RINGS} && input keyevent KEYCODE_CALL")),
                (Answer::Decline, Some((_, true))) => desk.does(&format!("{RINGS} && input keyevent KEYCODE_ENDCALL")),
                (Answer::Open | Answer::Accept, Some((note, _))) => desk.open(&note),
                (Answer::Open, None) => {
                    let last = desk.last.lock().unwrap().clone();
                    last.is_none_or(|note| desk.open(&note))
                }
                _ => true,
            };
            if !done {
                println!("[Notes] Android did not do it: {answer:?}");
            }
        });
    }

    /// Reads what is there now and tells what is new.
    fn look(&self, known: &mut Option<HashSet<Note>>, tell: &impl Fn(&str), over: &impl Fn() -> bool) {
        // No answer this time does not mean that a call is over.
        let Some(now) = self.current(over) else { return };
        let ring = now.iter().find(|note| note.ringing).cloned();
        let before = self.call.lock().unwrap().clone();
        let call = ring.map(|note| {
            let phone = match &before {
                Some((old, phone)) if old.id == note.id => *phone,
                _ => answer_of(&mut self.run(RINGS), Duration::from_secs(5), over).is_ok(),
            };
            (note, phone)
        });
        self.call.lock().unwrap().clone_from(&call);
        // Again and again while it rings, so that nothing stays when this ends.
        match &call {
            Some((note, phone)) => tell(&format!("\u{4}{}{}\n{}", if *phone { 'p' } else { 'a' }, note.title, note.text)),
            None if before.is_some() => tell("\u{4}"),
            None => {}
        }
        if let Some(known) = known {
            // The key opens the one that is told last.
            for note in fresh(&now, known, self.since) {
                *self.last.lock().unwrap() = Some(note.clone());
                tell(&format!("{}\n{}", note.title, note.text));
            }
        }
        *known = Some(now.into_iter().collect());
    }

    fn rings(&self) -> bool {
        self.call.lock().unwrap().is_some()
    }
}

/// Now, as Android writes it in a notification.
pub fn now() -> u128 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |now| now.as_millis())
}

/// Watches while it exists.
pub struct Notes {
    /// What is listening now, and whether to go on.
    state: Arc<Mutex<(Option<Family>, bool)>>,
    worker: Option<JoinHandle<()>>,
}

impl Notes {
    pub fn start(desk: Arc<Desk>, tell: impl Fn(&str) + Send + 'static) -> Self {
        let state = Arc::new(Mutex::new((None, true)));
        let shared = Arc::clone(&state);
        let worker = thread::spawn(move || {
            let mut known: Option<HashSet<Note>> = None;
            let on = || shared.lock().unwrap().1;
            let over = || !on();
            loop {
                let lines = {
                    let mut state = shared.lock().unwrap();
                    if !state.1 {
                        break;
                    }
                    let mut command = desk.run("logcat -b events -v raw -T 1 -s notification_enqueue");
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
                let reader = lines.map(|lines| thread::spawn(move || BufReader::new(lines).split(b'\n').map_while(Result::ok).all(|line| news.send(String::from_utf8_lossy(&line).contains("category=call")).is_ok())));
                // What is there already is not new. A call that rings already is.
                desk.look(&mut known, &tell, &over);
                let mut more = false;
                while more || desk.rings() || arrived.recv().is_ok() {
                    more = false;
                    // The log comes before the notification itself, up to seconds
                    // before on a busy PC: look again a little later. A download
                    // reports all the time, so new lines alone cause no reading.
                    for wait in if desk.rings() { [1000].as_slice() } else { &[300, 1000, 2500] } {
                        let mut end = Instant::now() + Duration::from_millis(*wait);
                        while Instant::now() < end && on() {
                            // A call does not wait for the rest.
                            for call in arrived.try_iter() {
                                more |= call || *wait == 2500;
                                if call {
                                    end = end.min(Instant::now() + Duration::from_millis(300));
                                }
                            }
                            thread::sleep(Duration::from_millis(50));
                        }
                        if !on() {
                            break;
                        }
                        desk.look(&mut known, &tell, &over);
                    }
                    if !on() {
                        break;
                    }
                }
                if let Some(reader) = reader {
                    let _ = reader.join();
                }
                if on() {
                    thread::park_timeout(Duration::from_secs(5));
                }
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

#[test]
fn older_androids_and_calls_are_read() {
    // Android 14 moves the lines in less and writes the flags as a number.
    let record = |pkg: &str, importance: u32, category: &str, flags: &str, more: &str| {
        format!(
            "\n    NotificationRecord(0x0a: pkg={pkg} user=UserHandle{{0}} id=1 tag=null importance={importance} key=0|{pkg}|1|null|1: Notification(channel=c shortcut=null contentView=null vibrate=null sound=null defaults=0x0 flags={flags} color=0x0 category={category} vis=PRIVATE))\n      uid=1 userId=0\n      flags={flags}\n      key=0|{pkg}|1|null|1\n{more}\n      mIntercept={}\n",
            pkg == "com.asleep"
        )
    };
    let extras = |title: &str, text: &str, more: &str| format!("      fullscreenIntent={more}\n      extras={{\n        android.title=String ({title})\n        android.reduced.images=Boolean (true)\n        android.text=String ({text})\n      }}");
    let dump = [
        "\n  Notification List:".into(),
        record("com.chat", 4, "msg", "0x10", &extras("Ana", "one\ntwo = 2", "null")),
        record("com.chat", 4, "msg", "0x210", &extras("Two chats", "x", "null")),
        record("com.asleep", 4, "msg", "0x10", &extras("Night", "x", "null")),
        record("com.incallui", 4, "call", "0x2", &extras("Leo", "Incoming call", "PendingIntent{1}")),
        record("com.talk", 3, "call", "0x62", &(extras("Mia", "Calling", "null") + "\n        android.callType=Integer (1)")),
        record("com.talk2", 3, "call", "0x62", &(extras("Mia", "Talking", "PendingIntent{1}") + "\n        android.callType=Integer (2)")),
    ]
    .concat();
    let notes = read(&dump);
    let found: Vec<_> = notes.iter().map(|note| (note.app.as_str(), note.title.as_str(), note.text.as_str(), note.ringing)).collect();
    assert_eq!(found, [("com.chat", "Ana", "one two = 2", false), ("com.incallui", "Leo", "Incoming call", true), ("com.talk", "Mia", "Calling", true)]);
}

#[test]
fn only_names_of_apps_are_opened() {
    assert!(open("com.chat_2.app").is_some());
    assert!(open("").is_none() && open("a;reboot").is_none() && open("a b").is_none());
}

#[test]
fn the_notification_is_found_on_the_screen() {
    let node = |text: &str, bounds: &str| format!("<node index=\"0\" text=\"{text}\" resource-id=\"x\" bounds=\"{bounds}\">");
    let screen = [node("Ana &amp; Leo", "[0,10][100,30]"), node("old", "[0,30][100,50]"), node("Ana &amp; Leo", "[10,60][110,80]"), node("it&apos;s", "[10,80][110,99]")].concat();
    assert_eq!(find(&screen, "Ana & Leo", "it's"), Some((60, 70)));
    assert_eq!(find(&screen, "Ana & Leo", "other"), Some((50, 20)));
    assert_eq!((find(&screen, "Mia", "old"), find("", "Mia", ""), find(&screen, "", "")), (None, None, None));
}

#[test]
fn a_change_is_told_only_if_the_app_wants_it() {
    let note = |id: &str, when: u128, text: &str, once: bool| Note { id: id.into(), app: "a".into(), when, title: "t".into(), text: text.into(), ringing: false, once };
    let known: HashSet<Note> = [note("copy", 5, "10 %", true), note("chat", 5, "hello", false)].into();
    let now = [note("chat", 9, "bye", false), note("copy", 6, "20 %", true), note("new", 7, "x", true), note("old", 3, "x", false), note("chat", 5, "hello", false)];
    let told: Vec<_> = fresh(&now, &known, 4).iter().map(|note| note.text.as_str()).collect();
    assert_eq!(told, ["x", "bye"]);
}
