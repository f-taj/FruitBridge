mod camera;
mod handset;
mod live;
mod play;
use pengvin_mod::actions::{ActionFn, ActionId, KeyChord, PadChord};
use pengvin_mod::config::ConfigId;
use pengvin_mod::input::{BLOCK_ALL_PAD, BLOCK_KEYBOARD, BLOCK_MOUSE, PAD_DPAD_UP, Pad};
use pengvin_mod::screens::{ScreenPoint, ScreenWatcher};
use pengvin_mod::overlay::Overlay;
use pengvin_mod::{Host, LogLevel, NativeMod};
use std::{ffi::c_void, sync::{Mutex, OnceLock, atomic::{AtomicU8, AtomicBool, Ordering}}, time::Instant};
use vise_bridge::ViseBridgeMod;

unsafe extern "C" {
    fn vise_plugin_init(host: *const c_void, info: *mut c_void) -> i32;
    fn fruitbridge_ui_retry();
    fn fruitbridge_ui_boot_failed();
    fn fruitbridge_ui_mode_menu();
    fn fruitbridge_ui_large(on: bool);
    fn fruitbridge_ui_selfie(on: bool, shift: f32);
    fn vise_plugin_shutdown(host: *const c_void);
}
const PW: u16 = live::WIDTH as u16;
const PH: u16 = live::HEIGHT as u16;
const W: u32 = 690;
const H: u32 = 1206;
const BARS: [[u8; 3]; 7] = [
    [247, 244, 231],
    [72, 90, 75],
    [190, 115, 97],
    [47, 51, 45],
    [166, 190, 166],
    [117, 76, 62],
    [226, 218, 196],
];
#[derive(Default)]
struct Recognition {
    generation: usize,
    active: bool,
    virtual_mode: bool,
    screen: Option<u64>,
    ambiguous: bool,
}
static ANDROID_PAGE: AtomicBool = AtomicBool::new(false);
// Android's rotation in the current session, 0 to 3; odd values are landscape.
static TURN: AtomicU8 = AtomicU8::new(0);
fn sideways() -> bool { TURN.load(Ordering::Acquire) & 1 == 1 }
static KEEP_CALLS: AtomicBool = AtomicBool::new(false);
static CAMERAS: AtomicBool = AtomicBool::new(true);
static TURN_HANDSET: AtomicBool = AtomicBool::new(true);
/// Asked for by the script: the phone's reference, or None once it is put away.
static HANDSET: Mutex<Option<Option<[u64; 2]>>> = Mutex::new(None);
static INPUT_PAUSED: AtomicBool = AtomicBool::new(false);

#[unsafe(no_mangle)]
extern "C" fn fruitbridge_input_paused(paused: bool) {
    INPUT_PAUSED.store(paused, Ordering::Release);
}

#[unsafe(no_mangle)]
extern "C" fn fruitbridge_android_page(open: bool) {
    ANDROID_PAGE.store(open, Ordering::Release);
}

static MATCH: Mutex<Recognition> = Mutex::new(Recognition {
    generation: 0,
    active: false,
    virtual_mode: false,
    screen: None,
    ambiguous: false,
});

#[unsafe(no_mangle)]
extern "C" fn fruitbridge_screen_active(mode: i32) {
    let mut m = MATCH.lock().unwrap();
    m.generation = m.generation.wrapping_add(1);
    m.active = mode != 0;
    m.virtual_mode = mode == 2;
    m.screen = None;
    m.ambiguous = false;
}
/// The payload carries the phone's 16-byte reference as hexadecimal, or nothing.
#[unsafe(no_mangle)]
extern "C" fn fruitbridge_handset(data: *const u8, len: usize) {
    if data.is_null() || len > 256 { return; }
    let payload = unsafe { std::slice::from_raw_parts(data, len) };
    let Ok(value) = serde_json::from_slice::<serde_json::Value>(payload) else { return };
    *HANDSET.lock().unwrap() = Some(value["ref"].as_str().and_then(handset_reference));
}
fn handset_reference(hex: &str) -> Option<[u64; 2]> {
    if hex.len() != 32 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) { return None; }
    // Printed byte by byte; the game keeps both halves little-endian.
    let half = |part: &str| u64::from_str_radix(part, 16).ok().map(u64::swap_bytes);
    Some([half(&hex[..16])?, half(&hex[16..])?])
}
#[unsafe(no_mangle)]
extern "C" fn fruitbridge_pick_microphone(data: *const u8, len: usize) {
    if data.is_null() || len > 256 { return; }
    let payload = unsafe { std::slice::from_raw_parts(data, len) };
    let Ok(value) = serde_json::from_slice::<serde_json::Value>(payload) else { return };
    let Some(index) = value["index"].as_u64().filter(|n| (1..=64).contains(n)) else { return };
    if let Some(path) = endpoint("FRUITBRIDGE_PICKER_SOCKET", "choose")
        && let Ok(sock) = std::os::unix::net::UnixDatagram::unbound()
        && sock.set_nonblocking(true).is_ok()
    {
        let _ = sock.send_to(&[(index-1) as u8], path);
    }
}
fn endpoint(key: &str, filename: &str) -> Option<std::path::PathBuf> {
    if let Some(path) = std::env::var_os(key) {
        return Some(path.into());
    }
    let dir = std::path::PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR")?)
        .join(format!("fruitbridge-title-{}", std::process::id()));
    Some(dir.join(filename))
}
fn x(i: usize) -> usize {
    (2 * i + 1) * W as usize / 14
}
fn matches(row: &[u8]) -> bool {
    row.len() == W as usize * 4
        && BARS.iter().enumerate().all(|(i, rgb)| {
            row[x(i) * 4..x(i) * 4 + 3]
                .iter()
                .zip(rgb)
                .all(|(a, b)| a.abs_diff(*b) <= 32)
        })
}
unsafe extern "C" fn read(gen_id: usize, id: u64, data: *const u8, len: usize) {
    if id == 0 || data.is_null() || len != W as usize * 4 {
        return;
    }
    // The host lends exactly one row until this callback returns.
    if !matches(unsafe { std::slice::from_raw_parts(data, len) }) {
        return;
    }
    let mut m = MATCH.lock().unwrap();
    if m.active && m.generation == gen_id {
        if m.screen.is_some_and(|previous| previous != id) {
            m.ambiguous = true
        } else {
            m.screen = Some(id)
        }
    }
}
#[derive(Default)]
struct Trial {
    generation: usize,
    watch: Option<u64>,
    started: Option<Instant>,
    next: usize,
    live: Option<live::Live>,
    cached: Vec<u8>,
    upright: Vec<u8>,
    turn: u8,
    cursor: Option<(u16, u16)>,
    cursor_before: bool,
    /// When the mouse last moved in the large window.
    pointed: Option<Instant>,
    dirty: bool,
    held: bool,
    press: bool,
    skipped: usize,
    previous_sequence: usize,
    max_age_ms: u128,
    retry_at: Option<Instant>,
    rate_sample: Option<(Instant, usize)>,
    picture: usize,
}
#[derive(Default)]
struct Cameras {
    link: Option<camera::Link>,
    next_try: Option<Instant>,
    lens: u8,
    selfie: bool,
    sideways: bool,
}
#[derive(Default)]
struct Handset {
    hook: Option<u64>,
    /// Current turn, from -1 to 1, and when it last moved.
    turn: f32,
    moved: Option<Instant>,
    reported: bool,
}
#[derive(Default)]
struct Floating {
    canvas: Option<u32>,
    size: (u32, u32),
    turn: u8,
    picture: usize,
}
const VOLUME_DOWN: usize = 0;
const VOLUME_UP: usize = 1;
const PREVIOUS: usize = 2;
const PLAY_PAUSE: usize = 3;
const NEXT: usize = 4;
const MICROPHONE: usize = 5;
const TOUCH: usize = 6;
const MODE_MENU: usize = 7;
const ROTATE: usize = 8;
const LARGE: usize = 9;
const ACTION_COUNT: usize = 10;

struct Probe {
    host: Host,
    bridge: ViseBridgeMod,
    trial: Mutex<Trial>,
    actions: OnceLock<[ActionId; ACTION_COUNT]>,
    consumed: Mutex<[bool; 256]>,
    cameras: Mutex<Cameras>,
    selfie: AtomicBool,
    window: AtomicBool,
    lens: AtomicU8,
    floating: Mutex<Floating>,
    handset: Mutex<Handset>,
    /// The 3D phone itself shows the landscape picture.
    turned: AtomicBool,
    /// The large window is open and Android owns every control.
    large: AtomicBool,
    /// Asked for by the key or the controller; the next tick acts on it.
    toggle_large: AtomicBool,
    pads: Mutex<play::Pads>,
    microphone: Mutex<Microphone>,
}

/// What the provider last said about the virtual microphone.
#[derive(Default)]
struct Microphone {
    level: Option<u8>,
    checked: Option<Instant>,
    /// Last time a sound arrived, or the microphone was switched on.
    heard: Option<Instant>,
    switched_off: Option<Instant>,
}

impl Probe {
    fn update_microphone(&self) {
        let mut m = self.microphone.lock().unwrap();
        let now = Instant::now();
        if m.checked.is_some_and(|at| now.duration_since(at).as_millis() < 100) {
            return;
        }
        m.checked = Some(now);
        // The provider rewrites the level ten times a second; ignore a stale file.
        let level = endpoint("FRUITBRIDGE_MIC_SOCKET", "mic").and_then(|path| {
            let path = path.with_file_name("mic-level");
            let age = std::fs::metadata(&path).ok()?.modified().ok()?.elapsed().unwrap_or_default();
            let digit = *std::fs::read(&path).ok()?.first()?;
            (age.as_secs() < 3 && digit.is_ascii_digit()).then(|| digit - b'0')
        });
        if m.level.is_some() && level.is_none() {
            m.switched_off = Some(now);
        }
        if level.is_some_and(|l| l > 0) || (level.is_some() && m.level.is_none()) {
            m.heard = Some(now);
        }
        m.level = level;
    }
    /// A small badge at the top right: on with its level, or just switched off.
    fn draw_microphone(&self, surface: &Overlay) {
        let (level, silent) = {
            let m = self.microphone.lock().unwrap();
            let off = m.switched_off.is_some_and(|at| at.elapsed().as_secs() < 3);
            if m.level.is_none() && !off {
                return;
            }
            (m.level, m.heard.is_none_or(|at| at.elapsed().as_secs() >= 4))
        };
        let label = match level {
            None => "MIC OFF",
            Some(_) if silent => "MIC ON - NO SOUND",
            Some(_) => "MIC ON",
        };
        let unit = surface.height * 0.01;
        let scale = surface.text_scale(0.017);
        let (tw, th) = surface.measure(label, scale);
        let bars = if level.is_some() && !silent { unit * 8.0 } else { 0.0 };
        let (w, h) = (tw + bars + unit * 5.0, unit * 3.2);
        let (x, y) = (surface.width - w - unit * 1.2, unit * 1.2);
        surface.rect(x, y, w, h, [0.04, 0.05, 0.04, 0.85], h * 0.5);
        let dot = match level {
            None => [0.6, 0.6, 0.6, 1.0],
            Some(_) if silent => [0.95, 0.7, 0.2, 1.0],
            Some(_) => [0.9, 0.2, 0.2, 1.0],
        };
        surface.circle(x + unit * 1.7, y + h * 0.5, unit * 0.6, dot, 0.0);
        surface.text(x + unit * 3.0, y + (h - th) * 0.5, label, scale, [1.0; 4], 0);
        if bars > 0.0 {
            for i in 0..9u8 {
                let lit = level.is_some_and(|l| l > i);
                let bar = unit * (0.6 + f32::from(i) * 0.15);
                surface.rect(x + unit * 4.0 + tw + f32::from(i) * unit * 0.8, y + h * 0.5 + unit * 0.9 - bar, unit * 0.45, bar,
                    if lit { [0.5, 0.85, 0.5, 1.0] } else { [0.35, 0.37, 0.35, 1.0] }, 0.0);
            }
        }
    }
    /// Follow the lens an Android app has open. The rear lens shares the whole
    /// game; the front lens turns the view into a selfie while the handset is up.
    fn update_cameras(&self) {
        let visible = ANDROID_PAGE.load(Ordering::Acquire) && !INPUT_PAUSED.load(Ordering::Acquire);
        let virtual_mode = MATCH.lock().unwrap().virtual_mode;
        self.follow_lens(visible && virtual_mode);
        self.turn_handset(visible);
        let turned = self.turned.load(Ordering::Acquire);
        let window = self.selfie.load(Ordering::Acquire)
            || (visible && ((sideways() && !turned) || self.large()));
        live::UPRIGHT.store(window, Ordering::Release);
        self.window.store(window, Ordering::Release);
    }
    /// Turn the 3D phone with Android's screen. Without the hook, or with the
    /// setting off, landscape pictures use the floating window instead.
    fn turn_handset(&self, visible: bool) {
        let mut h = self.handset.lock().unwrap();
        if h.hook.is_none() {
            return;
        }
        if let Some(reference) = HANDSET.lock().unwrap().take() {
            let found = handset::track(self.host, reference);
            if reference.is_some() {
                self.host.log(LogLevel::Info, if found {
                    "FruitBridge: 3D phone found"
                } else {
                    "FruitBridge: 3D phone not found; using the floating window"
                });
            }
        }
        let usable = visible && handset::tracked() && TURN_HANDSET.load(Ordering::Acquire);
        self.turned.store(usable && sideways(), Ordering::Release);
        let target = match TURN.load(Ordering::Acquire) {
            1 if usable => 1.0,
            3 if usable => -1.0,
            _ => 0.0,
        };
        let now = Instant::now();
        let elapsed = h.moved.replace(now).map_or(0.0, |at| now.duration_since(at).as_secs_f32().min(0.1));
        let step = elapsed / 0.26;
        h.turn += (target - h.turn).clamp(-step, step);
        handset::set_turn(h.turn);
        if !h.reported && handset::turned() > 0 {
            h.reported = true;
            self.host.log(LogLevel::Info, "FruitBridge: 3D phone turned sideways");
        }
    }
    fn follow_lens(&self, visible: bool) {
        let mut c = self.cameras.lock().unwrap();
        let wanted = CAMERAS.load(Ordering::Acquire);
        if c.link.as_ref().is_some_and(|link| link.ended() || !wanted)
            && let Some(link) = c.link.take()
        {
            link.close(self.host);
        }
        if c.link.is_none() && wanted && c.next_try.is_none_or(|at| Instant::now() >= at) {
            c.next_try = Some(Instant::now() + std::time::Duration::from_secs(1));
            if let Some(path) = endpoint("FRUITBRIDGE_CAMERA_SOCKET", "camera").filter(|p| p.exists()) {
                c.link = Some(camera::Link::start(self.host, path));
            }
        }
        let lens = c.link.as_ref().map_or(camera::CLOSED, camera::Link::lens);
        let extent = self.host.gpu_ext().card_grab_last_extent();
        let selfie = lens == camera::FRONT
            && extent.is_some()
            && visible;
        if selfie != c.selfie || (selfie && sideways() != c.sideways) {
            c.selfie = selfie;
            c.sideways = sideways();
            self.selfie.store(selfie, Ordering::Release);
            let shift = extent.map_or(0.0, |(w, h)| camera::selfie_shift(w as f32, h as f32, sideways()));
            unsafe { fruitbridge_ui_selfie(selfie, shift) };
        }
        self.lens.store(lens, Ordering::Release);
        if lens != c.lens {
            let sent = c.link.as_ref().map_or(0, camera::Link::sent);
            c.lens = lens;
            self.host.log(LogLevel::Info, &format!(
                "FruitBridge: Android camera {} ({sent} pictures sent this session)",
                ["closed", "rear", "front"][lens as usize]));
        }
        let Some(link) = c.link.as_mut() else { return };
        match lens {
            camera::REAR => link.request(self.host, camera::REAR, None),
            // Never fall back to the game view on the front lens.
            camera::FRONT if selfie => {
                let crop = extent.map(|(w, h)| camera::selfie_crop(w, h, sideways()));
                link.request(self.host, camera::FRONT, crop);
            }
            _ => {}
        }
    }

    fn large(&self) -> bool {
        self.large.load(Ordering::Acquire)
    }
    /// Open or close the large window, and keep the game's controls away while it
    /// is open. Everything that ends the Android picture also ends this mode.
    fn update_large(&self) {
        let input = self.host.input();
        let toggle = self.toggle_large.swap(false, Ordering::AcqRel);
        let usable = self.action_available(LARGE);
        if self.large() {
            if toggle || !usable {
                self.set_large(false);
            }
        } else if toggle && usable && input.focus(true) {
            self.set_large(true);
        }
        if self.large() {
            input.block_title(BLOCK_KEYBOARD | BLOCK_MOUSE | BLOCK_ALL_PAD);
        } else if self.pads.lock().unwrap().draining {
            input.block_title(BLOCK_ALL_PAD);
        }
    }
    fn set_large(&self, on: bool) {
        {
            let mut t = self.trial.lock().unwrap();
            if let Some(live) = &t.live {
                if t.press {
                    live.gesture([3, 0, 0]);
                }
                // Closing releases every key and removes the controller.
                live.gesture([play::MODE, u16::from(on), 0]);
            }
            t.press = false;
            t.dirty = true;
            if on {
                t.cursor_before = t.cursor.is_some();
                t.cursor = t.cursor.or(Some((PW / 2, PH / 2)));
                t.pointed = Some(Instant::now());
            } else if !t.cursor_before {
                t.cursor = None;
            }
        }
        let draining = !on && (0..4).any(|slot| self.host.input().pad_state(slot)
            .is_some_and(|pad| play::Pads::holds_sticks(pad.buttons)));
        *self.pads.lock().unwrap() = play::Pads::new(draining);
        self.large.store(on, Ordering::Release);
        if !on {
            self.host.input().focus(false);
        }
        unsafe { fruitbridge_ui_large(on) };
        self.host.log(LogLevel::Info, if on {
            "FruitBridge: large window opened, controls go to Android"
        } else {
            "FruitBridge: large window closed, controls back to the game"
        });
    }

    fn media_path(&self, action: usize) -> Option<std::path::PathBuf> {
        let path = if action == MICROPHONE {
            endpoint("FRUITBRIDGE_MIC_SOCKET", "mic")
        } else {
            endpoint("FRUITBRIDGE_MEDIA_SOCKET", "music")
        }?;
        let ready = path.with_file_name("media-ready").is_file();
        (ready && path.exists()).then_some(path)
    }

    fn action_available(&self, action: usize) -> bool {
        if INPUT_PAUSED.load(Ordering::Acquire) || !self.host.input().window_focused() {
            return false;
        }
        match action {
            MODE_MENU => ANDROID_PAGE.load(Ordering::Acquire),
            TOUCH | ROTATE | LARGE => {
                let t = self.trial.lock().unwrap();
                let m = MATCH.lock().unwrap();
                m.active && !m.ambiguous && m.generation == t.generation && !t.cached.is_empty()
                    && (action == TOUCH || m.virtual_mode)
            }
            _ => self.media_path(action).is_some(),
        }
    }

    fn send_key(&self, code: u16, down: bool) {
        if let Some(live) = &self.trial.lock().unwrap().live {
            live.gesture([play::KEY, code, u16::from(down)]);
        }
    }

    fn toggle_touch(&self) {
        let mut t = self.trial.lock().unwrap();
        let m = MATCH.lock().unwrap();
        if !m.active || m.ambiguous || m.generation != t.generation || t.cached.is_empty() {
            return;
        }
        t.cursor = if t.cursor.is_some() { None } else { Some((PW / 2, PH / 2)) };
        t.dirty = true;
        if t.press && let Some(live) = &t.live {
            live.gesture([3, 0, 0]);
        }
        t.press = false;
    }
}

// Host actions retain launcher-managed bindings. The raw keyboard listener
// below only consumes a chord when FruitBridge can actually use it.
unsafe extern "C" fn invoke_action<const ACTION: usize>(user: usize, _: ActionId) {
    let probe = unsafe { &*(user as *const Probe) };
    // The large window leaves only its own key to FruitBridge.
    if !probe.action_available(ACTION) || (probe.large() && ACTION != LARGE) {
        return;
    }
    if ACTION == LARGE {
        probe.toggle_large.store(true, Ordering::Release);
        return;
    }
    if ACTION == TOUCH {
        probe.toggle_touch();
        return;
    }
    if ACTION == ROTATE {
        if let Some(live) = &probe.trial.lock().unwrap().live {
            live.gesture([6, 0, 0]);
        }
        return;
    }
    if ACTION == MODE_MENU {
        unsafe { fruitbridge_ui_mode_menu() };
        return;
    }
    let command: &[u8] = match ACTION {
        VOLUME_DOWN => b"3",
        VOLUME_UP => b"4",
        PREVIOUS => b"5",
        PLAY_PAUSE => b"6",
        NEXT => b"7",
        MICROPHONE => {
            let m = MATCH.lock().unwrap();
            if !m.active || !m.virtual_mode { b"mute" }
            else if KEEP_CALLS.load(Ordering::Acquire) { b"toggle-keep" }
            else { b"toggle" }
        }
        _ => return,
    };
    if let Some(path) = probe.media_path(ACTION)
        && let Ok(socket) = std::os::unix::net::UnixDatagram::unbound()
        && socket.set_nonblocking(true).is_ok()
    {
        let _ = socket.send_to(command, path);
    }
}

unsafe extern "C" fn change_keep_calls(_: usize, _: ConfigId, on: bool) {
    KEEP_CALLS.store(on, Ordering::Release);
}

unsafe extern "C" fn change_cameras(_: usize, _: ConfigId, on: bool) {
    CAMERAS.store(on, Ordering::Release);
}

unsafe extern "C" fn change_turn_handset(_: usize, _: ConfigId, on: bool) {
    TURN_HANDSET.store(on, Ordering::Release);
}

unsafe extern "C" fn change_brightness(_: usize, _: ConfigId, percent: i64) {
    live::set_brightness(percent);
}

impl NativeMod for Probe {
    fn init(host: Host) -> Result<Self, String> {
        Ok(Self {
            host,
            bridge: ViseBridgeMod::build(
                host,
                "fruitbridge",
                Some(vise_plugin_init),
                Some(vise_plugin_shutdown),
                Some("scripts"),
                None,
            ),
            trial: Mutex::default(),
            actions: OnceLock::new(),
            consumed: Mutex::new([false; 256]),
            cameras: Mutex::default(),
            selfie: AtomicBool::new(false),
            window: AtomicBool::new(false),
            lens: AtomicU8::new(camera::CLOSED),
            floating: Mutex::default(),
            handset: Mutex::default(),
            turned: AtomicBool::new(false),
            large: AtomicBool::new(false),
            toggle_large: AtomicBool::new(false),
            pads: Mutex::default(),
            microphone: Mutex::default(),
        })
    }
    fn register(&self, host: Host) -> Result<(), String> {
        self.bridge.register_bridge();
        let config = host.config();
        if let Some(id) = config.register_int(
            "android_brightness",
            "Android screen brightness (%)",
            "Adjust the physical and virtual Android image on the in-game phone display.",
            live::DEFAULT_BRIGHTNESS, 35, 100, 5, Some(change_brightness), 0,
        ) {
            live::set_brightness(config.get_int(id));
        }
        if let Some(id) = config.register_bool(
            "android_cameras",
            "Game view as Android camera",
            "Virtual Android's rear camera shows the game and its front camera shows your character.",
            true, Some(change_cameras), 0,
        ) {
            CAMERAS.store(config.get_bool(id), Ordering::Release);
        }
        if let Some(id) = config.register_bool(
            "turn_handset",
            "Turn the 3D phone for landscape apps",
            "Turn the phone sideways in your character's hand when Android is in landscape. Off uses a small floating window.",
            true, Some(change_turn_handset), 0,
        ) {
            TURN_HANDSET.store(config.get_bool(id), Ordering::Release);
        }
        match handset::install(host) {
            Ok(hook) => {
                self.handset.lock().unwrap().hook = Some(hook);
                host.log(LogLevel::Info, "FruitBridge: 3D phone rotation ready");
            }
            Err(why) => host.log(LogLevel::Warn, &format!(
                "FruitBridge: 3D phone rotation unavailable, {why}; using the floating window")),
        }
        if let Some(id) = config.register_bool(
            "background_calls",
            "Keep calls in the Android background",
            "While the virtual microphone is on, let Android apps keep recording after you leave them. Applies the next time you turn the microphone on.",
            false, Some(change_keep_calls), 0,
        ) {
            KEEP_CALLS.store(config.get_bool(id), Ordering::Release);
        }
        let actions: [(&str, &str, u8, PadChord, ActionFn); ACTION_COUNT] = [
            ("volume-down", "Android volume down", 0x33, PadChord::UNBOUND, invoke_action::<VOLUME_DOWN>),
            ("volume-up", "Android volume up", 0x34, PadChord::UNBOUND, invoke_action::<VOLUME_UP>),
            ("previous", "Android previous track", 0x35, PadChord::UNBOUND, invoke_action::<PREVIOUS>),
            ("play-pause", "Android play / pause", 0x36, PadChord::UNBOUND, invoke_action::<PLAY_PAUSE>),
            ("next", "Android next track", 0x37, PadChord::UNBOUND, invoke_action::<NEXT>),
            ("microphone", "Virtual Android microphone", 0x74, PadChord::UNBOUND, invoke_action::<MICROPHONE>),
            ("touch-cursor", "Toggle Android touch cursor", 0x38, PadChord::UNBOUND, invoke_action::<TOUCH>),
            ("mode-menu", "Return to FruitBridge mode menu", 0x09, PadChord::new(PAD_DPAD_UP), invoke_action::<MODE_MENU>),
            ("rotate", "Rotate Android screen", 0x39, PadChord::UNBOUND, invoke_action::<ROTATE>),
            ("large-window", "Large Android window with controls", 0x7B, PadChord::UNBOUND, invoke_action::<LARGE>),
        ];
        let mut ids = [0; ACTION_COUNT];
        for (index, (id, label, key, pad, callback)) in actions.into_iter().enumerate() {
            ids[index] = host.actions().action(id, label)
                .default_key(KeyChord::key(key)).default_pad(pad)
                .consume(false).on_trigger(callback, self as *const Self as usize)
                .ok_or_else(|| format!("FruitBridge: cannot register action {id}"))?;
        }
        self.actions.set(ids).map_err(|_| "FruitBridge: actions already registered".to_owned())
    }
    const HAS_OVERLAY: bool = true;
    fn overlay(&self, surface: &Overlay) {
        self.draw_microphone(surface);
        let mut f = self.floating.lock().unwrap();
        if !self.window.load(Ordering::Acquire) {
            if let Some(id) = f.canvas.take() {
                surface.canvas_destroy(id);
            }
            f.picture = 0;
            return;
        }
        let large = self.large();
        let mut cursor = None;
        // Keep the previous picture when the title thread is using the frame.
        if let Ok(t) = self.trial.try_lock() {
            // A controller game should not keep a pointer on top of it.
            cursor = t.cursor.filter(|_| !large || t.pointed.is_some_and(|at| at.elapsed().as_secs() < 3));
            if t.upright.len() == live::WIDTH * live::HEIGHT * 4 && f.picture != t.picture {
                let size = if t.turn & 1 == 1 { (u32::from(PH), u32::from(PW)) } else { (u32::from(PW), u32::from(PH)) };
                if f.size != size && let Some(id) = f.canvas.take() {
                    surface.canvas_destroy(id);
                }
                if f.canvas.is_none() {
                    f.canvas = surface.canvas_create(size.0, size.1);
                    f.size = size;
                }
                if let Some(id) = f.canvas && surface.canvas_update(id, &t.upright, size.0 * 4) {
                    f.picture = t.picture;
                    f.turn = t.turn;
                }
            }
        }
        let Some(id) = f.canvas else { return };
        let [x, y, w, h] = camera::window(surface.width, surface.height, f.turn & 1 == 1, large);
        let edge = surface.height * 0.006;
        surface.rect(x - edge, y - edge, w + 2.0 * edge, h + 2.0 * edge, [0.04, 0.05, 0.04, 1.0], edge * 2.0);
        surface.canvas_draw(id, x, y, w, h, [1.0; 4]);
        if let Some((cx, cy)) = cursor {
            let (px, py) = (f32::from(cx) / f32::from(PW), f32::from(cy) / f32::from(PH));
            let (u, v) = match f.turn { 1 => (py, 1.0 - px), 3 => (1.0 - py, px), _ => (px, py) };
            let (cx, cy) = (x + w * u, y + h * v);
            surface.circle(cx, cy, edge * 1.5, [1.0; 4], 0.0);
            surface.circle(cx, cy, edge * 1.5, [0.0, 0.0, 0.0, 1.0], edge * 0.4);
        }
    }
    const HAS_KEY_LISTENER: bool = true;
    const HAS_MOUSE_LISTENER: bool = true;
    fn on_key(&self, vk: u8, down: bool, repeats: u16, modifiers: u8) -> bool {
        // Consume the complete edge sequence of an owned keyboard action, even
        // when the provider closes or the modifier is released mid-press.
        let mut held = self.consumed.lock().unwrap();
        if !down {
            let owned = std::mem::replace(&mut held[vk as usize], false);
            if self.large() && let Some(code) = play::key_code(vk) {
                self.send_key(code, false);
            }
            return owned;
        }
        if repeats != 0 {
            return held[vk as usize];
        }
        held[vk as usize] = false;
        let Some(ids) = self.actions.get() else { return false };
        let chord = KeyChord::new(vk, modifiers);
        for (action, id) in ids.iter().enumerate() {
            if (!self.large() || action == LARGE)
                && self.host.actions_ext().get_binding(*id).is_some_and(|(key, _)| key == chord)
                && self.action_available(action)
            {
                held[vk as usize] = true;
                return true;
            }
        }
        if self.large() {
            held[vk as usize] = true;
            if let Some(code) = play::key_code(vk) {
                self.send_key(code, true);
            }
            return true;
        }
        false
    }
    const HAS_GAMEPAD_LISTENER: bool = true;
    fn on_gamepad(&self, slot: u32, connected: bool, pad: &mut Pad) -> u32 {
        let mut pads = self.pads.lock().unwrap();
        if !self.large() {
            if pads.draining {
                let held = (0..4).any(|slot| self.host.input().pad_state(slot)
                    .is_some_and(|pad| play::Pads::holds_sticks(pad.buttons)));
                pads.draining = held;
                return u32::MAX;
            }
            return 0;
        }
        let now = Instant::now();
        let state = if connected { play::pad_state(pad) } else { Default::default() };
        if (connected || pads.follows(slot))
            && let Some(news) = pads.news(slot, state, now)
            && let Ok(t) = self.trial.try_lock()
            && t.live.as_ref().is_some_and(|live| live.send(&news, false))
        {
            pads.delivered(state, now);
        }
        if connected && pads.leaving(slot, pad.buttons, now) {
            self.toggle_large.store(true, Ordering::Release);
        }
        u32::MAX
    }
    fn on_mouse(&self, buttons: u8, dx: i32, dy: i32, _: i32) -> bool {
        let mut t = self.trial.lock().unwrap();
        let pressed = buttons & 1 != 0;
        let previous = t.held;
        t.held = pressed;
        let large = self.large();
        let Some((x, y)) = t.cursor else { return large };
        if large && (dx != 0 || dy != 0 || pressed) {
            t.pointed = Some(Instant::now());
        }
        let m = MATCH.lock().unwrap();
        if INPUT_PAUSED.load(Ordering::Acquire)
            || !m.active
            || m.ambiguous
            || m.generation != t.generation
            || !self.host.input().window_focused()
        {
            t.cursor = None;
            if t.press
                && let Some(live) = &t.live
            {
                live.gesture([3, 0, 0]);
            }
            t.press = false;
            t.dirty = true;
            return false;
        }
        // The mouse follows what is on screen: the window or the turned phone.
        let upright = self.window.load(Ordering::Acquire) || self.turned.load(Ordering::Acquire);
        let (dx, dy) = match t.turn {
            1 if upright => (dy.saturating_neg(), dx),
            3 if upright => (dy, dx.saturating_neg()),
            _ => (dx, dy),
        };
        let x = dx.saturating_add(x as i32).clamp(0, i32::from(PW) - 1) as u16;
        let y = dy.saturating_add(y as i32).clamp(0, i32::from(PH) - 1) as u16;
        t.cursor = Some((x, y));
        t.dirty |= dx != 0 || dy != 0;
        let action = if pressed && !previous {
            t.press = true;
            Some(0)
        } else if !pressed && previous && t.press {
            t.press = false;
            Some(1)
        } else if pressed && t.press && (dx != 0 || dy != 0) {
            Some(2)
        } else {
            None
        };
        if let (Some(action), Some(live)) = (action, &t.live) {
            live.gesture([action, x, y]);
        }

        true
    }
    fn tick(&self, _: u32, _: f64, _: bool) {
        self.update_microphone();
        self.update_large();
        self.update_cameras();
        let (generation, active, id, ambiguous, virtual_mode) = {
            let m = MATCH.lock().unwrap();
            (m.generation, m.active, m.screen, m.ambiguous, m.virtual_mode)
        };
        let mut t = self.trial.lock().unwrap();
        let api = self.host.screens();
        if t.generation != generation || ambiguous {
            if let Some(w) = t.watch.take() {
                api.unwatch(w);
            }
            if t.press && let Some(live) = &t.live {
                live.gesture([3, 0, 0]);
            }
            t.live = None;
            if t.generation == generation {
                return;
            }
            TURN.store(0, Ordering::Release);
            *t = Trial {
                generation,
                ..Default::default()
            };
            if !active {
                return;
            }
            let watcher = ScreenWatcher {
                size: ScreenWatcher::SIZE_V1_4,
                width: W,
                height: H,
                read_x: 0,
                read_y: H / 2,
                read_width: W,
                read_height: 1,
                read_every_ms: 250,
                on_read: Some(read),
            };
            t.watch = api.watch(&watcher, generation);
            self.host.log(
                LogLevel::Info,
                if t.watch.is_some() {
                    "FruitBridge: screen watcher armed"
                } else {
                    "FruitBridge: screen API unavailable"
                },
            );
        }
        let (Some(w), Some(id)) = (t.watch, id) else {
            return;
        };
        if !self.host.input().window_focused() && t.cursor.take().is_some() {
            t.dirty = true;
            if t.press
                && let Some(live) = &t.live
            {
                live.gesture([3, 0, 0]);
            }
            t.press = false;
        }
        let mut fresh = false;
        let live_mode = if virtual_mode { endpoint("FRUITBRIDGE_VIRTUAL_SOCKET", "virtual") } else { endpoint("FRUITBRIDGE_VIDEO_SOCKET", "physical") };
        let mut cursor_pixels = Vec::new();
        let (rect, mut pixels) = if let Some(path) = live_mode {
            // scrcpy caps the source at 30 FPS; consume each latest frame at most once.
            if t.live.as_ref().is_none_or(live::Live::ended)
                && virtual_mode && path.parent().map(|dir| dir.join("virtual-error"))
                    .is_some_and(|p| p.is_file())
            {
                api.paint(w, id, (0, 0, 0, 0), &[]);
                unsafe { fruitbridge_ui_boot_failed() };
                fruitbridge_screen_active(0);
                return;
            }
            if t.live.as_ref().is_some_and(live::Live::ended) {
                if !t.cached.is_empty() {
                    if !virtual_mode { unsafe { fruitbridge_ui_retry() }; }
                    api.paint(w, id, (0, 0, 0, 0), &[]);
                    self.host.log(
                        LogLevel::Info,
                        "FruitBridge: USB stream ended; waiting for selected device",
                    );
                }
                t.live = None;
                t.cached.clear();
                t.upright.clear();
                t.turn = 0;
                TURN.store(0, Ordering::Release);
                t.press = false;
                t.cursor = None;
                t.dirty = false;
                t.previous_sequence = 0;
                t.rate_sample = None;
                t.skipped = 0;
                t.max_age_ms = 0;
                t.retry_at = Some(Instant::now() + std::time::Duration::from_secs(1));
                return;
            }
            if t.retry_at.is_some_and(|at| Instant::now() < at) {
                return;
            }
            t.retry_at = None;
            let reader = t.live.get_or_insert_with(|| live::Live::start(path.into()));
            let incoming = reader
                .latest
                .try_lock()
                .ok()
                .and_then(|mut slot| slot.take());
            if let Some(frame) = incoming {
                t.skipped += frame.sequence.saturating_sub(t.previous_sequence + 1);
                t.previous_sequence = frame.sequence;
                t.max_age_ms = t.max_age_ms.max(frame.received.elapsed().as_millis());
                t.cached = frame.bytes;
                t.upright = frame.upright;
                t.turn = frame.turn;
                TURN.store(frame.turn, Ordering::Release);
                t.picture = t.picture.wrapping_add(1).max(1);
                fresh = true;
            } else if !t.dirty || t.cached.is_empty() {
                return;
            }
            t.dirty = false;
            let mut pixels = std::mem::take(&mut t.cached);
            if let Some((cx, cy)) = t.cursor {
                for dy in -7i32..=7 {
                    for dx in -7i32..=7 {
                        let r = dx * dx + dy * dy;
                        if r > 49 || (r < 20 && r > 2) {
                            continue;
                        }
                        let x = cx as i32 * W as i32 / i32::from(PW) + dx;
                        let y = cy as i32 * H as i32 / i32::from(PH) + dy;
                        if (0..W as i32).contains(&x) && (0..H as i32).contains(&y) {
                            let at = 4 * (y * W as i32 + x) as usize;
                            cursor_pixels.push((at, <[u8; 4]>::try_from(&pixels[at..at + 4]).unwrap()));
                            pixels[at..at + 4].copy_from_slice(if r >= 36 {
                                &[0, 0, 0, 255]
                            } else {
                                &[255, 255, 255, 255]
                            });
                        }
                    }
                }
            }
            ((0, 0, W, H), pixels)
        } else {
            let seconds = t
                .started
                .get_or_insert_with(Instant::now)
                .elapsed()
                .as_secs();
            if t.next >= 3 || seconds < 2 * t.next as u64 {
                return;
            }
            let color = [[255, 128, 0, 255], [0, 160, 255, 255], [0, 192, 0, 255]][t.next];
            let pixels = color.repeat(200 * 200);
            ((245, 503, 200, 200), pixels)
        };
        let points: Vec<_> = BARS
            .iter()
            .enumerate()
            .map(|(i, c)| ScreenPoint {
                x: x(i) as u32,
                y: H / 2,
                colour: *c,
                tolerance: 32,
            })
            .collect();
        let painted = api.paint_when(w, id, rect, &pixels, 0, &points, 7);
        if rect == (0, 0, W, H) {
            for (at, pixel) in cursor_pixels {
                pixels[at..at+4].copy_from_slice(&pixel);
            }
            t.cached = pixels;
        }
        if !painted {
            api.unwatch(w);
            t.watch = None;
            t.live = None;
            self.host
                .log(LogLevel::Warn, "FruitBridge: screen paint refused");
            return;
        }
        if t.live.is_some() && !fresh {
            return;
        }
        t.next += 1;
        if t.live.is_some() {
            let now = Instant::now();
            let total = t.next;
            let (start, before) = *t.rate_sample.get_or_insert((now, total));
            let elapsed = now.duration_since(start).as_secs_f64();
            if elapsed >= 5.0 {
                self.host.log(
                    LogLevel::Info,
                    &format!(
                        "FruitBridge: {:.1} accepted video updates/s over {:.1}s",
                        (total - before) as f64 / elapsed,
                        elapsed
                    ),
                );
                self.host.log(LogLevel::Info,&format!("FruitBridge: {} intermediate frames skipped, max receive-to-selection {} ms", t.skipped, t.max_age_ms));
                t.skipped = 0;
                t.max_age_ms = 0;
                t.rate_sample = Some((now, total));
            }
        }
        if t.next > 3 && t.next % 100 != 0 {
            return;
        }
        self.host.log(
            LogLevel::Info,
            &format!("FruitBridge: scoped paint accepted {}", t.next),
        );
    }
    fn shutdown(&self) {
        if self.large() {
            self.set_large(false);
        }
        fruitbridge_screen_active(0);
        self.selfie.store(false, Ordering::Release);
        self.window.store(false, Ordering::Release);
        if let Some(hook) = self.handset.lock().unwrap().hook.take() {
            handset::remove(self.host, hook);
        }
        if let Some(link) = self.cameras.lock().unwrap().link.take() {
            link.close(self.host);
        }
        if let Some(w) = self.trial.lock().unwrap().watch.take() {
            self.host.screens().unwatch(w);
        }
        self.trial.lock().unwrap().live = None;
        live::join_readers();
        self.bridge.shutdown_bridge();
    }
}
pengvin_mod::declare_mod!(Probe);

#[cfg(test)]
mod tests {
    #[test]
    fn a_handset_reference_is_read_in_memory_order() {
        let bytes: Vec<u8> = (1..=16).collect();
        let hex: String = bytes.iter().map(|b| format!("{b:02X}")).collect();
        let want = [&bytes[..8], &bytes[8..]].map(|b| u64::from_le_bytes(b.try_into().unwrap()));
        assert_eq!(super::handset_reference(&hex), Some(want));
        assert_eq!(super::handset_reference(""), None);
        assert_eq!(super::handset_reference(&"+1".repeat(16)), None);
    }
}
