// SPDX-License-Identifier: GPL-3.0-or-later
//! FruitBridge for PengVIn. Copyright (c) 2026 ftaj.
//! Joins the game to what every version shares: the script `fruitbridge.luau` and
//! the receiver. It does what `windows/plugin` does there, with PengVIn's own
//! functions: it paints Android's picture on the phone, lets Android have the mouse,
//! keyboard and controller, and gives the game's picture to Android's cameras.
mod film;
mod handset;
mod hotkeys;
mod keys;
mod microphones;
#[path = "../../receiver/src/meeting.rs"]
mod meeting;
mod paint;
mod receiver;
mod tone;

use std::ffi::{CStr, CString, c_char, c_void};
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU8, AtomicU32, Ordering::Relaxed};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use hotkeys::Hotkeys;
use meeting::{HEIGHT, SIZE, WIDTH, slots::Slots};
use pengvin_mod::input::{BLOCK_ALL_PAD, BLOCK_KEYBOARD, BLOCK_MOUSE, VK_RETURN};
use pengvin_mod::overlay::Overlay;
use pengvin_mod::phone::PhoneState;
use pengvin_mod::{Host, LogLevel, NativeMod};
use paint::{Fit, Painter};
use receiver::{Input, Kind, Places};
use tone::Tone;
use vise_bridge::ViseBridgeMod;

unsafe extern "C" {
    fn vise_plugin_init(host: *const c_void, info: *mut c_void) -> i32;
    fn vise_plugin_shutdown(host: *const c_void);
    fn fruitbridge_emit(name: *const c_char, json: *const c_char);
    fn fruitbridge_join(event: extern "C" fn(*const c_char, *const c_char, usize), tick: extern "C" fn());
}

pub const WAITING: u8 = 0;
pub const LIVE: u8 = 1;
pub const MISSING: u8 = 2;
const STATES: [&str; 3] = ["waiting", "live", "missing"];

fn emit(name: &CStr, json: &str) {
    if let Ok(json) = CString::new(json) {
        unsafe { fruitbridge_emit(name.as_ptr(), json.as_ptr()) };
    }
}

/// How long after a notification its key opens it. The card shows for 7 seconds:
/// who presses as it goes away still gets it.
const OPENS: Duration = Duration::from_secs(8);
/// The receiver repeats a call while it rings.
const RINGS: Duration = Duration::from_secs(5);

/// `PhoneState::LANDSCAPE`, which older SDKs do not name.
const ON_ITS_SIDE: u32 = 4;

/// A press that moved less than this did not want to turn the camera.
const CLICK: i32 = 12;

pub struct App {
    host: Host,
    places: Places,
    screen: Slots,
    camera: Slots,
    input: Input,
    /// From the receiver, in hexadecimal.
    messages: Arc<Mutex<Vec<String>>>,
    quit: AtomicBool,
    /// The phone is out and shows Android.
    visible: AtomicBool,
    wanted: AtomicBool,
    emulated: AtomicBool,
    switching: AtomicBool,
    let_go: AtomicBool,
    state: AtomicU8,
    /// Android runs: it has shown a picture since it was started. Also while the phone is put away.
    alive: AtomicBool,
    /// When a notification was last shown.
    noted: Mutex<Option<Instant>>,
    /// When a call last rang, and whether it is one of the phone itself.
    rang: Mutex<Option<(Instant, bool)>>,
    brightness: AtomicU32,
    /// The newest picture for the phone, and whether it is not painted yet.
    ready: Mutex<(Vec<u8>, bool)>,
    painter: Mutex<Painter>,
    refused: AtomicBool,
    /// The newest picture for the game's own screen, its number, and Android's turn in it.
    sharp: Mutex<(Vec<u8>, u32, u8)>,
    /// The phone in the character's hand, as the script last named it.
    phone: Mutex<Option<Option<[u64; 2]>>>,
    /// The player wants the 3D phone to turn, and it does.
    may_turn: AtomicBool,
    /// Games in Virtual Android may use Vulkan: see the receiver's `games`.
    vulkan: AtomicBool,
    turned: AtomicBool,
    /// The player holds the phone on its side: PengVIn turned it.
    side: AtomicBool,
    /// Android was told so.
    side_told: AtomicBool,
    /// FruitBridge's tile, and the one chosen on PengVIn's home screen on its side.
    tile: AtomicU32,
    chosen: AtomicU32,
    /// The player opens ours there.
    opens: AtomicBool,
    /// Where the script wants that one: left, top, width and height
    /// on a screen 1080 high, how wide that screen is, and where the hint goes. Then the hint.
    place: Mutex<([f32; 7], String)>,
    /// The PC's microphone as the receiver last told it, and when.
    microphone: Mutex<Option<(u8, Instant)>>,
    /// The camera that an app uses: 0 none, 1 back, 2 front.
    lens: AtomicU8,
    film: film::Film,
    /// How far the mouse turned the camera since the script was told.
    look: [AtomicI32; 2],
    /// The back camera goes around the character: Android is shown beside it.
    around: AtomicBool,
    /// The right button is down and turns the camera: how far so far, or -1.
    turning: AtomicI32,
    cursor: AtomicBool,
    cursor_before: AtomicBool,
    held: AtomicBool,
    large: AtomicBool,
    x: AtomicI32,
    y: AtomicI32,
    /// Buttons of the mouse at the last look.
    buttons: AtomicU8,
    /// Presses that the game never saw: it must not see their ends either.
    kept: [AtomicBool; 256],
    /// Those of them that Android got.
    typed: [AtomicBool; 256],
    hotkeys: Hotkeys,
    /// The game's pause menu is open, or the script does not run: all keys are the game's.
    paused: AtomicBool,
    pad: Mutex<[i32; 7]>,
    told: Mutex<Told>,
    microphones: Mutex<microphones::List>,
}

#[derive(Default)]
struct Told {
    status: Option<(u8, u32, u8, bool)>,
    cursor: Option<(bool, i32, i32, bool)>,
    large: bool,
    keys: Option<Instant>,
    /// The receiver's count while Android is heard, and when it changed.
    sung: (u32, Option<Instant>),
    loud: bool,
}

static APP: OnceLock<App> = OnceLock::new();

impl App {
    fn on(&self, value: &AtomicBool) -> bool {
        value.load(Relaxed)
    }

    fn live(&self, lens: u8, microphone: u8) {
        self.lens.store(lens, Relaxed);
        *self.microphone.lock().unwrap() = Some((microphone, Instant::now()));
        // The sign of the microphone is ours, above the large window.
        emit(c"fruitbridge.live", &format!(r#"{{"lens":{lens},"mic":0}}"#));
    }

    fn end_large(&self) {
        if !self.large.swap(false, Relaxed) {
            return;
        }
        *self.pad.lock().unwrap() = [0; 7];
        self.input.send(Kind::PadOff, 0, 0);
        for (vk, typed) in self.typed.iter().enumerate() {
            if typed.swap(false, Relaxed) && let Some(code) = keys::code(vk as u8) {
                self.input.send(Kind::KeyUp, code.into(), 0);
            }
        }
    }

    fn set_cursor(&self, on: bool) {
        if !on {
            self.end_large();
        }
        if self.cursor.swap(on, Relaxed) && !on && self.held.swap(false, Relaxed) {
            self.input.send(Kind::Cancel, 0, 0);
        }
    }

    /// The large window has the cursor always on, and gives back what was before.
    fn set_large(&self, on: bool) {
        if on == self.on(&self.large) {
            return;
        }
        if on {
            self.cursor_before.store(self.on(&self.cursor), Relaxed);
            self.set_cursor(true);
            self.large.store(true, Relaxed);
        } else if self.on(&self.cursor_before) {
            self.end_large();
        } else {
            self.set_cursor(false);
        }
    }

    /// Android's quarter turns: 1 to the left, 3 to the right.
    fn turn(&self) -> u8 {
        if self.on(&self.visible) && self.state.load(Relaxed) == LIVE { self.screen.turned() } else { 0 }
    }

    /// PengVIn turns the phone in the hand with a key of its own: Android goes with it. An older
    /// PengVIn does not, and says that the phone is upright.
    fn follow(&self) {
        let phone = self.host.phone().state();
        let side = phone.flags & ON_ITS_SIDE != 0;
        self.side.store(side, Relaxed);
        let chosen = if side && phone.flags & PhoneState::FREE != 0 && phone.open == 0 { phone.selected } else { 0 };
        if self.chosen.swap(chosen, Relaxed) != chosen {
            emit(c"fruitbridge.aside", &format!(r#"{{"s":"{chosen}"}}"#));
        }
        if self.opens.swap(false, Relaxed) {
            emit(c"fruitbridge.aside.open", "{}");
        }
        if !self.on(&self.alive) {
            self.side_told.store(false, Relaxed);
        } else if self.on(&self.visible) && !self.on(&self.switching) && self.state.load(Relaxed) == LIVE && self.side_told.swap(side, Relaxed) != side {
            self.input.send(Kind::Turn, if side { 1 } else { 2 }, 0);
        }
    }

    /// Landscape, and the 3D phone does not turn: a small window shows it.
    fn beside(&self) -> bool {
        self.turn() & 1 == 1 && !self.on(&self.turned)
    }

    /// Android is on the game's own screen too: large, or beside what a camera films.
    fn own_window(&self) -> bool {
        self.on(&self.large) || self.lens.load(Relaxed) == 2 || self.on(&self.around) || self.beside()
    }

    fn usable(&self) -> bool {
        self.on(&self.visible) && self.state.load(Relaxed) == LIVE && self.host.input().window_focused()
    }

    /// Whether one of the player's hotkeys does something now. If not, its key is the game's.
    fn takes(&self, hotkey: usize) -> bool {
        if self.on(&self.paused) || !self.on(&self.wanted) || !self.host.input().window_focused() {
            return false;
        }
        let emulated = self.on(&self.emulated);
        if self.on(&self.large) {
            return matches!(hotkey, hotkeys::LARGE | hotkeys::MICROPHONE);
        }
        match hotkey {
            hotkeys::MICROPHONE => emulated && self.on(&self.alive),
            hotkeys::MENU => self.on(&self.visible),
            hotkeys::TOUCH => self.usable(),
            hotkeys::ROTATE => self.usable(),
            hotkeys::LARGE => self.usable(),
            hotkeys::ANSWER => self.rings().is_some() || (!self.on(&self.visible) && self.noted.lock().unwrap().is_some_and(|at| at.elapsed() < OPENS)),
            hotkeys::DECLINE => self.rings() == Some(true),
            _ => self.on(&self.alive),
        }
    }

    /// A call waits for an answer. True: it can be answered and declined from here.
    fn rings(&self) -> Option<bool> {
        self.rang.lock().unwrap().filter(|(at, _)| at.elapsed() < RINGS).map(|(_, phone)| phone)
    }

    fn event(&self, name: &str, json: &str) {
        // Every payload of ours holds one text: after the first `:"`.
        let value = json.split_once(":\"").map_or("", |(_, rest)| rest.split('"').next().unwrap_or(""));
        match name {
            "fruitbridge.screen.open" => {
                let emulator = value == "virtual";
                if self.emulated.swap(emulator, Relaxed) != emulator {
                    self.switching.store(true, Relaxed);
                    self.alive.store(false, Relaxed);
                    *self.noted.lock().unwrap() = None;
                    *self.rang.lock().unwrap() = None;
                }
                *self.ready.lock().unwrap() = Default::default();
                if !self.painter.lock().unwrap().open(self.host) {
                    self.host.log(LogLevel::Warn, "FruitBridge: this PengVIn cannot paint the phone's screen. Update it");
                }
                self.state.store(WAITING, Relaxed);
                self.told.lock().unwrap().status = None;
                self.wanted.store(true, Relaxed);
                self.visible.store(true, Relaxed);
                self.screen.show(true);
            }
            "fruitbridge.screen.close" => {
                self.visible.store(false, Relaxed);
                self.screen.show(false);
                self.set_cursor(false);
                self.painter.lock().unwrap().close(self.host);
            }
            "fruitbridge.place" => {
                let mut parts = value.splitn(8, ',');
                let numbers: Vec<f32> = parts.by_ref().take(7).filter_map(|number| number.parse().ok()).collect();
                if let (Ok(place), Some(hint)) = (numbers.try_into(), parts.next()) {
                    *self.place.lock().unwrap() = (place, hint.into());
                }
            }
            "fruitbridge.handset" => *self.phone.lock().unwrap() = Some(handset::reference(value)),
            "fruitbridge.tile" => self.tile.store(value.parse().unwrap_or(0), Relaxed),
            "fruitbridge.paused" => self.paused.store(value != "0", Relaxed),
            "fruitbridge.around" => self.around.store(value == "1", Relaxed),
            "fruitbridge.turn" if self.usable() => self.input.send(Kind::Turn, 0, 0),
            "fruitbridge.touch.toggle" => self.set_cursor(!self.on(&self.cursor) && self.usable()),
            "fruitbridge.large.toggle" => self.set_large(!self.on(&self.large) && self.usable()),
            "fruitbridge.media" if self.on(&self.wanted) => {
                let kind = match value {
                    "volume_up" => Kind::VolumeUp,
                    "volume_down" => Kind::VolumeDown,
                    "previous" => Kind::Previous,
                    "play_pause" => Kind::PlayPause,
                    "next" => Kind::Next,
                    _ => return,
                };
                self.input.send(kind, 0, 0);
            }
            "fruitbridge.pad" if self.on(&self.large) => {
                let mut sent = self.pad.lock().unwrap();
                let now: Vec<i32> = value.split(',').filter_map(|number| number.parse().ok()).collect();
                if now.len() == sent.len() {
                    for (i, (sent, now)) in sent.iter_mut().zip(now).enumerate() {
                        if std::mem::replace(sent, now) != now {
                            self.input.send(Kind::PadField, i as i32, now);
                        }
                    }
                }
            }
            // What it is, and the text in hexadecimal.
            "fruitbridge.text" if self.on(&self.wanted) && self.on(&self.emulated) => {
                let (what, hex) = value.split_at(value.len().min(1));
                let text: Vec<u8> = hex.as_bytes().chunks_exact(2).take(900)
                    .map_while(|pair| u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok()).collect();
                if let Ok(what @ 1..=3) = what.parse() {
                    self.input.text(&text, what);
                }
            }
            "fruitbridge.microphone" if self.on(&self.wanted) && self.on(&self.emulated) => self.input.send(Kind::Microphone, 0, 0),
            "fruitbridge.answer" if self.on(&self.wanted) => {
                *self.noted.lock().unwrap() = None;
                match value {
                    "open" => self.input.send(Kind::Open, 0, 0),
                    "accept" => self.input.send(Kind::Accept, 0, 0),
                    "decline" => self.input.send(Kind::Decline, 0, 0),
                    _ => {}
                }
            }
            // The code of a phone that wants to be paired over Wi-Fi.
            "fruitbridge.pair" if self.on(&self.wanted) && !self.on(&self.emulated) => {
                if value.len() == 6 && value.bytes().all(|digit| digit.is_ascii_digit()) {
                    self.input.text(value.as_bytes(), 4);
                }
            }
            "fruitbridge.microphones" => microphones::list(self.host),
            "fruitbridge.microphone.pick" => {
                let picked = value.parse().is_ok_and(|at| microphones::pick(self, at));
                let on = self.microphone.lock().unwrap().is_some_and(|(state, at)| state > 0 && at.elapsed() < Duration::from_secs(2));
                // Off and on again: it is opened only then.
                if picked && on && self.on(&self.emulated) {
                    self.input.send(Kind::Microphone, 0, 0);
                    self.input.send(Kind::Microphone, 0, 0);
                }
            }
            "shutdown" => {
                self.visible.store(false, Relaxed);
                self.screen.show(false);
                self.set_cursor(false);
                self.painter.lock().unwrap().close(self.host);
                self.wanted.store(false, Relaxed);
            }
            _ => {}
        }
    }

    /// Tells the script what the receiver has said.
    fn hear(&self) {
        for hex in std::mem::take(&mut *self.messages.lock().unwrap()) {
            if !self.on(&self.wanted) {
                continue;
            }
            // 01, then the camera and the microphone in use, again and again while one is.
            if let Some([b'3', lens @ b'0'..=b'2', b'3', microphone @ b'0'..=b'3']) = hex.strip_prefix("01").map(str::as_bytes) {
                self.live(lens - b'0', microphone - b'0');
            } else if let Some(step) = hex.strip_prefix("033") {
                emit(c"fruitbridge.paired", &format!(r#"{{"s":"{step}"}}"#));
            } else if self.places.setting("Notifications").as_deref() == Some("0") {
            } else if let Some(call) = hex.strip_prefix("04") {
                // 'p' for one of the phone itself, then who calls. Nothing: it is over.
                *self.rang.lock().unwrap() = (!call.is_empty()).then(|| (Instant::now(), call.starts_with("70")));
                emit(c"fruitbridge.ring", &format!(r#"{{"s":"{call}"}}"#));
            } else {
                // With the phone out no card shows, so there is none to open later.
                if !self.on(&self.visible) {
                    *self.noted.lock().unwrap() = Some(Instant::now());
                }
                emit(c"fruitbridge.note", &format!(r#"{{"s":"{hex}"}}"#));
            }
        }
    }

    /// On the thread of the scripts.
    fn tick(&self) {
        self.hear();
        self.follow();
        microphones::tell(self);
        if self.on(&self.cursor) && !self.usable() {
            self.set_cursor(false);
        }
        for (hotkey, name) in self.hotkeys.take() {
            if self.takes(hotkey) {
                emit(c"fruitbridge.key", &format!(r#"{{"s":"{name}"}}"#));
            }
        }
        let mut told = self.told.lock().unwrap();
        // Again and again: the script may start later, and the player may change them.
        if told.keys.is_none_or(|at| at.elapsed() > Duration::from_secs(1)) {
            told.keys = Some(Instant::now());
            emit(c"fruitbridge.keys", &format!(r#"{{"s":"{}"}}"#, self.hotkeys.list(self.host)));
        }
        let cursor = (self.on(&self.cursor), self.x.load(Relaxed), self.y.load(Relaxed), self.on(&self.held));
        if told.cursor.is_none_or(|old| old != cursor && (old.0 || cursor.0)) {
            told.cursor = Some(cursor);
            emit(c"fruitbridge.cursor", &format!(r#"{{"on":{},"x":{},"y":{},"down":{}}}"#, cursor.0, cursor.1, cursor.2, cursor.3));
        }
        let large = self.on(&self.large);
        if std::mem::replace(&mut told.large, large) != large {
            emit(c"fruitbridge.large", if large { r#"{"on":true}"# } else { r#"{"on":false}"# });
            self.host.log(LogLevel::Info, if large { "FruitBridge: large window open" } else { "FruitBridge: large window closed" });
        }
        let [x, y] = [&self.look[0], &self.look[1]].map(|look| look.swap(0, Relaxed));
        if x != 0 || y != 0 {
            emit(c"fruitbridge.look", &format!(r#"{{"x":{x},"y":{y}}}"#));
        }
        // For the car's radio, also with the phone put away.
        let sung = self.screen.sung();
        if told.sung.0 != sung {
            told.sung = (sung, Some(Instant::now()));
        }
        let loud = told.sung.1.is_some_and(|at| at.elapsed() < Duration::from_millis(600));
        if std::mem::replace(&mut told.loud, loud) != loud {
            emit(c"fruitbridge.loud", if loud { r#"{"on":true}"# } else { r#"{"on":false}"# });
        }
        if !self.on(&self.visible) {
            return;
        }
        let state = self.state.load(Relaxed);
        let status = (state, self.brightness.load(Relaxed), self.turn(), self.beside());
        if told.status.replace(status) != Some(status) {
            emit(c"fruitbridge.status", &format!(r#"{{"state":"{}","brightness":{},"turn":{},"beside":{}}}"#, STATES[usize::from(state)], status.1, status.2, status.3));
        }
        drop(told);
        let Ok(mut ready) = self.ready.try_lock() else { return };
        let mut painter = self.painter.lock().unwrap();
        if ready.0.is_empty() || !(ready.1 || painter.waits()) {
            return;
        }
        if !painter.paint(self.host, &ready.0) && !self.refused.swap(true, Relaxed) {
            self.host.log(LogLevel::Warn, "FruitBridge: PengVIn refused a picture");
        }
        let new = std::mem::take(&mut ready.1);
        drop((ready, painter));
        // Without a key: the script leaves the picture to us.
        if new {
            emit(c"fruitbridge.frame", &format!(r#"{{"w":{WIDTH},"h":{HEIGHT}}}"#));
        }
    }

    /// Prepares the pictures, off the game's threads.
    fn read(&self) {
        let (mut last, mut seen, mut raw, mut work) = (0, Instant::now(), vec![0; SIZE], vec![0; SIZE]);
        let (mut tone, mut plain, mut have, mut sharp) = (Tone::default(), Tone::default(), false, false);
        let (fit, mut fitted, mut painted, mut pointed) = (Fit::default(), Vec::new(), Vec::new(), None);
        let (mut lies, mut wide) = (0, Vec::new());
        plain.set(100, true);
        while !self.on(&self.quit) {
            let visible = self.on(&self.visible) && !self.on(&self.switching);
            if self.let_go.swap(false, Relaxed) || !visible {
                (have, seen) = (false, Instant::now());
                thread::sleep(Duration::from_millis(if visible { 1 } else { 20 }));
                if !visible {
                    continue;
                }
            }
            let new = self.screen.newer(&mut last, &mut raw);
            let other = tone.set(self.brightness.load(Relaxed), false);
            if new {
                (have, seen) = (true, Instant::now());
            }
            let own = self.own_window();
            let turn = self.turn();
            if own && have && (new || !sharp || turn != lies) {
                lies = turn;
                plain.convert(&raw, &mut work, WIDTH);
                if turn & 1 == 1 {
                    paint::upright(&work, &mut wide, turn == 3);
                    std::mem::swap(&mut work, &mut wide);
                }
                let mut to = self.sharp.lock().unwrap();
                std::mem::swap(&mut to.0, &mut work);
                work.resize(SIZE, 0);
                (to.1, to.2) = (to.1.wrapping_add(1).max(1), turn);
            }
            sharp = own && have;
            let cursor = (self.on(&self.cursor) && !own).then(|| (self.x.load(Relaxed), self.y.load(Relaxed), self.on(&self.held)));
            let fresh = new || (other && have);
            if fresh {
                tone.convert(&raw, &mut work, WIDTH);
                fit.convert(&work, &mut fitted);
            }
            if fresh || (have && cursor != pointed) {
                pointed = cursor;
                painted.clone_from(&fitted);
                if let Some((x, y, down)) = cursor {
                    paint::cursor(&mut painted, x, y, down);
                }
                let mut ready = self.ready.lock().unwrap();
                std::mem::swap(&mut ready.0, &mut painted);
                ready.1 = true;
                self.state.store(LIVE, Relaxed);
                self.alive.store(true, Relaxed);
            } else if seen.elapsed() > Duration::from_secs(2) && self.state.load(Relaxed) == LIVE {
                // A living receiver repeats a still picture twice a second.
                self.state.store(WAITING, Relaxed);
                self.alive.store(false, Relaxed);
            }
            thread::sleep(Duration::from_millis(3));
        }
    }
}

impl App {
    /// Takes the pictures for Android's cameras, off the game's threads.
    fn film(&self) {
        let mut desk = film::Desk::default();
        while !self.on(&self.quit) {
            let busy = self.film.take(self.host, &mut desk, &self.camera);
            thread::sleep(Duration::from_millis(if busy { 2 } else { 20 }));
        }
    }
}

/// A fault of ours must not go on into VISE's C++ code: that would close the game.
/// It is told once, and one that comes back all the time ends our part.
fn guarded(app: &App, what: impl FnOnce()) {
    static FAULTS: AtomicU32 = AtomicU32::new(0);
    if FAULTS.load(Relaxed) < 20 && std::panic::catch_unwind(std::panic::AssertUnwindSafe(what)).is_err() && FAULTS.fetch_add(1, Relaxed) == 0 {
        app.host.log(LogLevel::Error, "FruitBridge: a fault of its own. If it stops working, start the game again");
    }
}

extern "C" fn fruitbridge_event(name: *const c_char, json: *const c_char, length: usize) {
    let json = unsafe { std::slice::from_raw_parts(json.cast::<u8>(), length) };
    if let (Some(app), Ok(name)) = (APP.get(), unsafe { CStr::from_ptr(name) }.to_str()) {
        guarded(app, || app.event(name, &String::from_utf8_lossy(json)));
    }
}

extern "C" fn fruitbridge_tick() {
    if let Some(app) = APP.get() {
        guarded(app, || app.tick());
    }
}

struct FruitBridge {
    bridge: ViseBridgeMod,
    app: &'static App,
    /// The picture on the game's own screen: PengVIn's number for it, and ours.
    canvas: Mutex<(Option<u32>, u32, u8)>,
    turning: Mutex<Turning>,
    threads: Mutex<Vec<JoinHandle<()>>>,
}

unsafe extern "C" fn change_brightness(_: usize, _: pengvin_mod::config::ConfigId, percent: i64) {
    if let Some(app) = APP.get() {
        app.brightness.store(percent.clamp(20, 100) as u32, Relaxed);
    }
}

/// Whether the 3D phone shows Android the right way round. PengVIn turns it to the left only.
fn shown(turn: u8, side: bool, usable: bool) -> bool {
    if side { turn != 3 } else { usable }
}

/// How far we turn the phone ourselves: not one that PengVIn has turned already.
fn goal(turn: u8, side: bool, usable: bool) -> f32 {
    match turn {
        _ if side || !usable => 0.0,
        1 => 1.0,
        3 => -1.0,
        _ => 0.0,
    }
}

#[test]
fn the_phone_is_turned_once() {
    // By an app or by our key: we turn it.
    assert_eq!([0, 1, 3].map(|turn| goal(turn, false, true)), [0.0, 1.0, -1.0]);
    // By PengVIn's key: it is turned already.
    assert_eq!([0, 1, 3].map(|turn| goal(turn, true, true)), [0.0; 3]);
    assert_eq!([0, 1, 3].map(|turn| goal(turn, false, false)), [0.0; 3]);
    // Upside down in the hand: the small window shows it.
    assert!(shown(1, true, false) && !shown(3, true, true));
    assert!(shown(1, false, true) && !shown(1, false, false));
}

/// The movement of the 3D phone.
#[derive(Default)]
struct Turning {
    hook: Option<u64>,
    moved: Option<Instant>,
    /// From -1 to 1, a quarter turn each way.
    at: f32,
    told: bool,
}

unsafe extern "C" fn change_turning(_: usize, _: pengvin_mod::config::ConfigId, on: bool) {
    if let Some(app) = APP.get() {
        app.may_turn.store(on, Relaxed);
    }
}

unsafe extern "C" fn change_vulkan(_: usize, _: pengvin_mod::config::ConfigId, on: bool) {
    if let Some(app) = APP.get() {
        app.vulkan.store(on, Relaxed);
    }
}

impl FruitBridge {
    /// The 3D phone turns like Android. Where that cannot be, a small window opens.
    fn turn_phone(&self) {
        let app = self.app;
        let mut turning = self.turning.lock().unwrap();
        if turning.hook.is_none() {
            app.turned.store(shown(app.turn(), app.on(&app.side), false), Relaxed);
            return;
        }
        let named = app.phone.lock().unwrap().take();
        if let Some(reference) = named
            && !handset::track(app.host, reference)
            && reference.is_some()
        {
            app.host.log(LogLevel::Warn, "FruitBridge: 3D phone not found; landscape apps use a window");
        }
        let usable = app.on(&app.visible) && app.on(&app.may_turn) && handset::tracked();
        let side = app.on(&app.side);
        app.turned.store(shown(app.turn(), side, usable), Relaxed);
        let goal = goal(app.turn(), side, usable);
        let now = Instant::now();
        let step = turning.moved.replace(now).map_or(0.0, |at| (now - at).as_secs_f32().min(0.1)) / 0.26;
        turning.at += (goal - turning.at).clamp(-step, step);
        handset::set_turn(turning.at);
        if handset::turned() > 0 && !std::mem::replace(&mut turning.told, true) {
            app.host.log(LogLevel::Info, "FruitBridge: 3D phone turned sideways");
        }
    }

    /// Android on the game's own screen.
    fn draw_window(&self, surface: &Overlay) {
        let app = self.app;
        let mut canvas = self.canvas.lock().unwrap();
        let ([x, y, w, h, wide, hint_x, hint_y], hint) = app.place.lock().unwrap().clone();
        // The game's picture is in the middle of the window, with black bars if the shapes differ.
        let unit = (surface.height / 1080.0).min(surface.width / wide.max(1.0));
        let (left, top) = ((surface.width - wide * unit) / 2.0, (surface.height - 1080.0 * unit) / 2.0);
        let (x, y) = (x * unit + left, y * unit + top);
        let (w, h) = (w * unit, h * unit);
        if !app.own_window() || !app.on(&app.visible) || app.state.load(Relaxed) != LIVE || w <= 0.0 {
            if let (Some(id), ..) = std::mem::take(&mut *canvas) {
                surface.canvas_destroy(id);
            }
            return;
        }
        if let Ok(sharp) = app.sharp.try_lock() && sharp.1 != canvas.1 && sharp.0.len() == SIZE {
            if (canvas.2 ^ sharp.2) & 1 == 1 && let Some(old) = canvas.0.take() {
                surface.canvas_destroy(old);
            }
            let (across, down) = if sharp.2 & 1 == 1 { (HEIGHT, WIDTH) } else { (WIDTH, HEIGHT) };
            canvas.0 = canvas.0.or_else(|| surface.canvas_create(across as u32, down as u32));
            if canvas.0.is_some_and(|id| surface.canvas_update(id, &sharp.0, across as u32 * 4)) {
                (canvas.1, canvas.2) = (sharp.1, sharp.2);
            }
        }
        let (Some(id), 1.., _) = *canvas else { return };
        let edge = 8.0 * unit;
        surface.rect(x - edge, y - edge, w + 2.0 * edge, h + 2.0 * edge, [0.04, 0.05, 0.04, 1.0], 14.0 * unit);
        surface.canvas_draw(id, x, y, w, h, [1.0; 4]);
        surface.text(hint_x * unit + left, hint_y * unit + top, &hint, surface.text_scale(20.0 / 1080.0), [1.0; 4], 0);
        if app.on(&app.cursor) {
            let (across, down) = (app.x.load(Relaxed) as f32 / WIDTH as f32, app.y.load(Relaxed) as f32 / HEIGHT as f32);
            let (across, down) = match canvas.2 {
                1 => (down, 1.0 - across),
                3 => (1.0 - down, across),
                _ => (across, down),
            };
            let (cx, cy) = (x + w * across, y + h * down);
            let (radius, colour) = if app.on(&app.held) { (12.0, [1.0, 0.8, 0.24, 1.0]) } else { (8.8, [0.78, 0.78, 0.78, 0.85]) };
            surface.circle(cx, cy, (radius + 3.0) * unit, [0.0, 0.0, 0.0, 0.8], 0.0);
            surface.circle(cx, cy, radius * unit, colour, 0.0);
        }
    }
}

fn draw_microphone(surface: &Overlay, state: u8) {
    let text = ["MIC ON", "MIC ON - NO SOUND", "NO MICROPHONE"][usize::from(state) - 1];
    let unit = surface.height / 1080.0;
    let scale = surface.text_scale(20.0 / 1080.0);
    let (wide, high) = surface.measure(text, scale);
    let (width, height) = (wide + 60.0 * unit, 38.0 * unit);
    let (x, y) = ((surface.width - width) / 2.0, 14.0 * unit);
    surface.rect(x, y, width, height, [0.04, 0.05, 0.04, 0.9], height / 2.0);
    if state < 3 {
        surface.circle(x + 22.0 * unit, y + height / 2.0, 6.0 * unit, [0.88, 0.24, 0.2, 1.0], 0.0);
    }
    surface.text(x + 38.0 * unit, y + (height - high) / 2.0, text, scale, [1.0; 4], 0);
}

impl NativeMod for FruitBridge {
    const HAS_OVERLAY: bool = true;
    const HAS_KEY_LISTENER: bool = true;
    const HAS_MOUSE_LISTENER: bool = true;

    fn init(host: Host) -> Result<Self, String> {
        let folder = receiver::folder().ok_or("FruitBridge: XDG_RUNTIME_DIR cannot be used")?;
        let (screen, camera) = receiver::screens(&folder).map_err(|error| format!("FruitBridge: {error}"))?;
        let app = App {
            host,
            places: Places::new(host),
            screen,
            camera,
            input: Input::default(),
            messages: Arc::default(),
            quit: AtomicBool::new(false),
            visible: AtomicBool::new(false),
            wanted: AtomicBool::new(false),
            emulated: AtomicBool::new(false),
            switching: AtomicBool::new(false),
            let_go: AtomicBool::new(false),
            state: AtomicU8::new(WAITING),
            alive: AtomicBool::new(false),
            noted: Mutex::default(),
            rang: Mutex::default(),
            brightness: AtomicU32::new(75),
            ready: Mutex::default(),
            painter: Mutex::default(),
            refused: AtomicBool::new(false),
            sharp: Mutex::default(),
            phone: Mutex::default(),
            may_turn: AtomicBool::new(true),
            vulkan: AtomicBool::new(false),
            turned: AtomicBool::new(false),
            side: AtomicBool::new(false),
            side_told: AtomicBool::new(false),
            tile: AtomicU32::new(0),
            chosen: AtomicU32::new(0),
            opens: AtomicBool::new(false),
            place: Mutex::default(),
            microphone: Mutex::default(),
            lens: AtomicU8::new(0),
            film: film::Film::default(),
            look: [const { AtomicI32::new(0) }; 2],
            turning: AtomicI32::new(-1),
            around: AtomicBool::new(false),
            cursor: AtomicBool::new(false),
            cursor_before: AtomicBool::new(false),
            held: AtomicBool::new(false),
            large: AtomicBool::new(false),
            x: AtomicI32::new(WIDTH as i32 / 2),
            y: AtomicI32::new(HEIGHT as i32 / 2),
            buttons: AtomicU8::new(0),
            kept: [const { AtomicBool::new(false) }; 256],
            typed: [const { AtomicBool::new(false) }; 256],
            hotkeys: Hotkeys::default(),
            paused: AtomicBool::new(true),
            pad: Mutex::default(),
            told: Mutex::default(),
            microphones: Mutex::default(),
        };
        APP.set(app).map_err(|_| "FruitBridge is loaded twice")?;
        let app = APP.get().unwrap();
        let bridge = ViseBridgeMod::build(host, "fruitbridge", Some(vise_plugin_init), Some(vise_plugin_shutdown), Some("scripts"), None);
        let threads = vec![thread::spawn(|| APP.get().unwrap().read()), thread::spawn(|| APP.get().unwrap().film()), thread::spawn(move || receiver::supervise(host, APP.get().unwrap()))];
        Ok(Self { bridge, app, canvas: Mutex::default(), turning: Mutex::default(), threads: Mutex::new(threads) })
    }

    fn register(&self, host: Host) -> Result<(), String> {
        let config = host.config();
        if let Some(id) = config.register_int(
            "android_brightness",
            "Android screen brightness (%)",
            "Adjust the Android image on the in-game phone.",
            75, 20, 100, 5, Some(change_brightness), 0,
        ) {
            self.app.brightness.store(config.get_int(id).clamp(20, 100) as u32, Relaxed);
        }
        if let Some(id) = config.register_bool(
            "turn_handset",
            "Turn the 3D phone for landscape apps",
            "Turn the phone sideways in your character's hand when Android is in landscape. Off uses a small window.",
            true, Some(change_turning), 0,
        ) {
            self.app.may_turn.store(config.get_bool(id), Relaxed);
        }
        if let Some(id) = config.register_bool(
            "game_vulkan",
            "Vulkan for Android games (experimental)",
            "For Minecraft and some other games in Virtual Android. Usually no faster than off. It can freeze Android. Applies when you start the game again.",
            false, Some(change_vulkan), 0,
        ) {
            self.app.vulkan.store(config.get_bool(id), Relaxed);
        }
        match handset::install(host) {
            Ok(hook) => self.turning.lock().unwrap().hook = Some(hook),
            Err(why) => host.log(LogLevel::Warn, &format!("FruitBridge: the 3D phone cannot turn, {why}; landscape apps use a window")),
        }
        self.app.hotkeys.register(host)?;
        unsafe { fruitbridge_join(fruitbridge_event, fruitbridge_tick) };
        self.bridge.register_bridge();
        Ok(())
    }

    fn tick(&self, _: u32, _: f64, _: bool) {
        let app = self.app;
        if app.on(&app.large) {
            app.host.input().block_title(BLOCK_KEYBOARD | BLOCK_MOUSE | BLOCK_ALL_PAD);
        }
        self.turn_phone();
        // The front camera needs the phone in the hand. The back one goes on sharing the game.
        let lens = app.lens.load(Relaxed);
        let lens = if lens == 2 && !app.on(&app.visible) { 0 } else { lens };
        app.film.ask(app.host, lens, app.screen.turned());
    }

    fn overlay(&self, surface: &Overlay) {
        self.draw_window(surface);
        // Last, so nothing covers it. While the microphone is in use this is told again and again.
        let told = *self.app.microphone.lock().unwrap();
        if let Some((state @ 1..=3, at)) = told && at.elapsed() < Duration::from_secs(2) {
            draw_microphone(surface, state);
        }
    }

    fn on_key(&self, vk: u8, down: bool, _: u16, modifiers: u8) -> bool {
        let app = self.app;
        let at = usize::from(vk);
        let (kept, typed) = (&app.kept[at], &app.typed[at]);
        if !down {
            if typed.swap(false, Relaxed) && let Some(code) = keys::code(vk) {
                app.input.send(Kind::KeyUp, code.into(), 0);
            }
            return kept.swap(false, Relaxed);
        }
        if app.on(kept) {
            return true; // Repeats itself. Android does that on its own.
        }
        // PengVIn would try to open our tile in a way that only its own apps know.
        let chosen = app.chosen.load(Relaxed);
        if vk == VK_RETURN && modifiers == 0 && chosen != 0 && chosen == app.tile.load(Relaxed) && !app.on(&app.paused) && !app.on(&app.visible) {
            app.opens.store(true, Relaxed);
            kept.store(true, Relaxed);
            return true;
        }
        // PengVIn tells about a hotkey by itself. Here it is only kept from the game.
        if app.hotkeys.find(app.host, vk, modifiers).is_some_and(|hotkey| app.takes(hotkey)) {
            kept.store(true, Relaxed);
            return true;
        }
        if !app.on(&app.large) {
            return false;
        }
        let Some(code) = keys::code(vk) else { return false };
        kept.store(true, Relaxed);
        typed.store(true, Relaxed);
        app.input.send(Kind::KeyDown, code.into(), 0);
        true
    }

    fn on_mouse(&self, buttons: u8, dx: i32, dy: i32, _: i32) -> bool {
        let app = self.app;
        let before = app.buttons.swap(buttons, Relaxed);
        let pressed = |bit: u8| buttons & bit != 0 && before & bit == 0;
        let filming = app.lens.load(Relaxed) != 0 && app.on(&app.visible);
        let look = || {
            app.look[0].fetch_add(dx, Relaxed);
            app.look[1].fetch_add(dy, Relaxed);
        };
        if !app.on(&app.cursor) {
            app.turning.store(-1, Relaxed);
            // With the phone out the game does not look around by itself.
            if filming {
                look();
            }
            return false;
        }
        // The mouse is Android's: the camera turns while the right button is down.
        // Without a movement it is the usual button.
        if filming && pressed(2) {
            app.turning.store(0, Relaxed);
            return true;
        }
        let far = app.turning.load(Relaxed);
        if far >= 0 {
            if buttons & 2 != 0 {
                app.turning.store(far.saturating_add(dx.abs() + dy.abs()), Relaxed);
                look();
                return true;
            }
            app.turning.store(-1, Relaxed);
            if far < CLICK {
                app.input.send(Kind::Back, 0, 0);
            }
        }
        // The cursor lives in the upright picture, but moves as the player sees it.
        let (dx, dy) = match app.turn() {
            0 if app.on(&app.side) && !app.own_window() => (-dy, dx),
            1 => (-dy, dx),
            3 => (dy, -dx),
            _ => (dx, dy),
        };
        let limit = |at: &AtomicI32, by: i32, size: usize| {
            let new = at.load(Relaxed).saturating_add(by).clamp(0, size as i32 - 1);
            at.store(new, Relaxed);
            new
        };
        let (x, y) = (limit(&app.x, dx, WIDTH), limit(&app.y, dy, HEIGHT));
        if pressed(1) {
            app.held.store(true, Relaxed);
            app.input.send(Kind::Down, x, y);
        } else if buttons & 1 == 0 && app.held.swap(false, Relaxed) {
            app.input.send(Kind::Up, x, y);
        } else if app.on(&app.held) && (dx != 0 || dy != 0) {
            app.input.send(Kind::Move, x, y);
        }
        if pressed(2) {
            app.input.send(Kind::Back, 0, 0);
        }
        if pressed(4) {
            app.input.send(Kind::Home, 0, 0);
        }
        true
    }

    fn shutdown(&self) {
        if let Some(hook) = self.turning.lock().unwrap().hook.take() {
            handset::remove(self.app.host, hook);
        }
        self.app.event("shutdown", "");
        self.app.quit.store(true, Relaxed);
        for thread in self.threads.lock().unwrap().drain(..) {
            let _ = thread.join();
        }
    }
}

pengvin_mod::declare_mod!(FruitBridge);
