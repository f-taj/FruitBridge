mod live;
use pengvin_mod::actions::{ActionFn, KeyChord};
use pengvin_mod::screens::{ScreenPoint, ScreenWatcher};
use pengvin_mod::{Host, LogLevel, NativeMod};
use std::{ffi::c_void, sync::Mutex, time::Instant};
use vise_bridge::ViseBridgeMod;

unsafe extern "C" {
    fn vise_plugin_init(host: *const c_void, info: *mut c_void) -> i32;
    fn fruitbridge_ui_retry();
    fn fruitbridge_ui_boot_failed();
    fn vise_plugin_shutdown(host: *const c_void);
}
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
    cursor: Option<(u16, u16)>,
    dirty: bool,
    held: bool,
    press: bool,
    skipped: usize,
    previous_sequence: usize,
    max_age_ms: u128,
    retry_at: Option<Instant>,
    rate_sample: Option<(Instant, usize)>,
}
struct Probe {
    host: Host,
    bridge: ViseBridgeMod,
    trial: Mutex<Trial>,
}
// The host invokes registered actions on the script thread while the mod is alive.
unsafe extern "C" fn media_action<const KEY: u8>(user: usize, _: u32) {
    let probe = unsafe { &*(user as *const Probe) };
    if !probe.host.input().window_focused() {
        return;
    }
    let (path, command) = if KEY == 0x74 {
        let m = MATCH.lock().unwrap();
        let cmd: &[u8] = if m.active && m.virtual_mode { b"toggle" } else { b"mute" };
        (endpoint("FRUITBRIDGE_MIC_SOCKET", "mic"), cmd)
    } else {
        (endpoint("FRUITBRIDGE_MEDIA_SOCKET", "music"), &[KEY][..])
    };
    if let Some(path) = path
        && let Ok(socket) = std::os::unix::net::UnixDatagram::unbound()
        && socket.set_nonblocking(true).is_ok()
    {
        let _ = socket.send_to(command, path);
    }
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
        })
    }
    fn register(&self, host: Host) -> Result<(), String> {
        self.bridge.register_bridge();
        let actions: [(&str, &str, u8, ActionFn); 6] = [
            ("volume-down", "Android volume down", 0x33, media_action::<0x33>),
            ("volume-up", "Android volume up", 0x34, media_action::<0x34>),
            ("previous", "Android previous track", 0x35, media_action::<0x35>),
            ("play-pause", "Android play / pause", 0x36, media_action::<0x36>),
            ("next", "Android next track", 0x37, media_action::<0x37>),
            ("microphone", "Virtual Android microphone", 0x74, media_action::<0x74>),
        ];
        for (id, label, key, callback) in actions {
            if host.actions().action(id, label).default_key(KeyChord::key(key))
                .consume(false).on_trigger(callback, self as *const Self as usize).is_none() {
                return Err(format!("FruitBridge: cannot register action {id}"));
            }
        }
        Ok(())
    }
    const HAS_KEY_LISTENER: bool = true;
    const HAS_MOUSE_LISTENER: bool = true;
    fn on_key(&self, vk: u8, down: bool, repeats: u16, _: u8) -> bool {
        if vk != 0x38 || !self.host.input().window_focused() {
            return false;
        }
        let mut t = self.trial.lock().unwrap();
        let m = MATCH.lock().unwrap();
        if !m.active || m.ambiguous || m.generation != t.generation || t.cached.is_empty() {
            return false;
        }
        if down && repeats == 0 {
            t.cursor = if t.cursor.is_some() {
                None
            } else {
                Some((256, 512))
            };
            t.dirty = true;
            if t.press
                && let Some(live) = &t.live
            {
                live.gesture([3, 0, 0]);
            }
            t.press = false;
        }
        true
    }
    fn on_mouse(&self, buttons: u8, dx: i32, dy: i32, _: i32) -> bool {
        let mut t = self.trial.lock().unwrap();
        let pressed = buttons & 1 != 0;
        let previous = t.held;
        t.held = pressed;
        let Some((x, y)) = t.cursor else { return false };
        let m = MATCH.lock().unwrap();
        if !m.active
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
        let x = dx.saturating_add(x as i32).clamp(0, 511) as u16;
        let y = dy.saturating_add(y as i32).clamp(0, 1023) as u16;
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
            t.live = None;
            if t.generation == generation {
                return;
            }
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
                        let x = cx as i32 * W as i32 / 512 + dx;
                        let y = cy as i32 * H as i32 / 1024 + dy;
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
        fruitbridge_screen_active(0);
        if let Some(w) = self.trial.lock().unwrap().watch.take() {
            self.host.screens().unwatch(w);
        }
        self.trial.lock().unwrap().live = None;
        live::join_readers();
        self.bridge.shutdown_bridge();
    }
}
pengvin_mod::declare_mod!(Probe);
