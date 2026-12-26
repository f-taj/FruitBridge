//! The program that brings Android: started for the game, told what to do on its
//! input, and heard on its output. When its input ends, it ends too: also after
//! a crash of the game.
use std::io::{BufRead, BufReader, PipeWriter, Write};
use std::os::fd::{AsFd, AsRawFd};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use std::{fs, thread};

use pengvin_mod::{Host, LogLevel};

use crate::meeting::{SIZE, slots::Slots};

unsafe extern "C" {
    fn fcntl(fd: i32, command: i32, ...) -> i32;
}

/// Touches and keys, as in `receiver/src/input.rs`.
#[derive(Clone, Copy)]
#[repr(u32)]
pub enum Kind {
    Down = 1,
    Move,
    Up,
    Back,
    Home,
    Cancel,
    VolumeUp,
    VolumeDown,
    Previous,
    PlayPause,
    Next,
    KeyDown,
    KeyUp,
    PadField,
    PadOff,
    TextPart,
    TextEnd,
    Microphone,
    Turn,
    Open,
    Accept,
    Decline,
}

#[derive(Default)]
pub struct Input(Mutex<Option<PipeWriter>>);

impl Input {
    /// Never waits: a receiver that reads nothing any more loses it.
    pub fn send(&self, kind: Kind, x: i32, y: i32) {
        self.all(&[packet(kind, x, y)]);
    }

    /// Eight bytes at a time, and never mixed with something else.
    pub fn text(&self, text: &[u8], what: i32) {
        let word = |part: &[u8], at: usize| i32::from_le_bytes([0, 1, 2, 3].map(|i| part.get(at + i).copied().unwrap_or(0)));
        let mut packets: Vec<_> = text.chunks(8).map(|part| packet(Kind::TextPart, word(part, 0), word(part, 4))).collect();
        packets.push(packet(Kind::TextEnd, what, 0));
        self.all(&packets);
    }

    fn all(&self, packets: &[[u8; 16]]) {
        if let Some(pipe) = self.0.lock().unwrap().as_mut() {
            let _ = pipe.write_all(&packets.concat());
        }
    }
}

fn packet(kind: Kind, x: i32, y: i32) -> [u8; 16] {
    let mut bytes = [0; 16];
    bytes[..4].copy_from_slice(&(kind as u32).to_le_bytes());
    bytes[4..8].copy_from_slice(&x.to_le_bytes());
    bytes[8..12].copy_from_slice(&y.to_le_bytes());
    bytes
}

/// Where Virtual Android lives. FruitBridge.ini may name other folders, as on Windows.
pub struct Places {
    pub data: PathBuf,
    pub program: PathBuf,
}

impl Places {
    pub fn new(host: Host) -> Self {
        let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
        let share = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).filter(|path| path.is_absolute());
        Self {
            data: share.unwrap_or_else(|| home.join(".local/share")).join("fruitbridge"),
            program: program(host),
        }
    }

    pub fn setting(&self, name: &str) -> Option<String> {
        let text = fs::read_to_string(self.data.join("FruitBridge.ini")).ok()?;
        let line = text.lines().filter_map(|line| line.split_once('=')).find(|(key, _)| key.trim().eq_ignore_ascii_case(name))?;
        Some(line.1.trim().to_string()).filter(|value| !value.is_empty())
    }

    fn folder(&self, name: &str, usual: &str) -> PathBuf {
        self.data.join(self.setting(name).unwrap_or_else(|| usual.into()))
    }
}

/// The receiver, which this library carries. Developers can put another one into the mod's folder.
fn program(host: Host) -> PathBuf {
    static OURS: &[u8] = include_bytes!(env!("FRUITBRIDGE_RECEIVER"));
    let other = Path::new(host.mod_dir()).join("receiver/fruitbridge");
    if other.is_file() {
        return other;
    }
    let path = Path::new(host.data_dir()).join("receiver");
    if let Err(error) = unpack(&path, OURS) {
        host.log(LogLevel::Warn, &format!("FruitBridge: {}: {error}", path.display()));
    }
    path
}

/// Whole or not at all: an older one may still be running.
fn unpack(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let ready = fs::metadata(path).is_ok_and(|file| file.permissions().mode() & 0o100 != 0) && fs::read(path).is_ok_and(|old| old == bytes);
    if ready {
        return Ok(());
    }
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let new = path.with_extension(format!("new-{}", std::process::id()));
    let result = fs::write(&new, bytes).and_then(|()| fs::set_permissions(&new, fs::Permissions::from_mode(0o700))).and_then(|()| fs::rename(&new, path));
    if result.is_err() {
        let _ = fs::remove_file(&new);
    }
    result
}

#[test]
fn the_receiver_is_unpacked_whole_and_replaced() {
    let folder = std::env::temp_dir().join(format!("fruitbridge-unpack-{}", std::process::id()));
    let path = folder.join("data/receiver");
    for bytes in [b"#!/bin/sh\nexit 7\n".as_slice(), b"#!/bin/sh\nexit 9\n"] {
        unpack(&path, bytes).unwrap();
        unpack(&path, bytes).unwrap();
        assert_eq!(fs::read(&path).unwrap(), bytes);
        assert_eq!(fs::read_dir(path.parent().unwrap()).unwrap().count(), 1);
    }
    let code = std::process::Command::new(&path).status().unwrap().code();
    fs::remove_dir_all(folder).unwrap();
    assert_eq!(code, Some(9));
}

/// The folder that the game's mod and the receiver share.
pub fn folder() -> Option<PathBuf> {
    let runtime = PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR")?);
    // Left by a game that crashed.
    for old in fs::read_dir(&runtime).ok()?.flatten() {
        let name = old.file_name().to_string_lossy().into_owned();
        if let Some(pid) = name.strip_prefix("fruitbridge-").and_then(|pid| pid.parse::<u32>().ok())
            && !Path::new(&format!("/proc/{pid}")).exists()
        {
            let _ = fs::remove_dir_all(old.path());
        }
    }
    let folder = runtime.join(format!("fruitbridge-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::DirBuilder::new().create(&folder).ok()?;
    fs::set_permissions(&folder, std::os::unix::fs::PermissionsExt::from_mode(0o700)).ok()?;
    Some(folder)
}

pub fn screens(folder: &Path) -> std::io::Result<(Slots, Slots)> {
    let camera = crate::meeting::SHOWN.0 as usize * crate::meeting::SHOWN.1 as usize * 4;
    Ok((Slots::open(&folder.join("screen"), SIZE, true)?, Slots::open(&folder.join("camera"), camera, true)?))
}

struct Running {
    emulator: bool,
    ended: Arc<AtomicBool>,
}

/// Keeps the wanted receiver running until `quit`.
pub fn supervise(host: Host, app: &crate::App) {
    let places = &app.places;
    let mut running: Option<Running> = None;
    let mut retry = Instant::now();
    while !app.quit.load(Ordering::Relaxed) {
        thread::sleep(Duration::from_millis(100));
        let emulator = app.emulated.load(Ordering::Relaxed);
        if let Some(now) = &running {
            let alive = !now.ended.load(Ordering::Relaxed);
            if alive && now.emulator == emulator {
                app.switching.store(false, Ordering::Relaxed);
                continue;
            }
            // The end of its input asks it to stop. Android takes a moment to power off.
            app.input.0.lock().unwrap().take();
            app.live(0, 0);
            running = None;
            app.let_go.store(true, Ordering::Relaxed);
            thread::sleep(Duration::from_millis(100));
            app.alive.store(false, Ordering::Relaxed);
            retry = Instant::now() + if alive { Duration::ZERO } else { Duration::from_secs(if emulator { 10 } else { 3 }) };
        }
        app.switching.store(false, Ordering::Relaxed);
        if !app.wanted.load(Ordering::Relaxed) || Instant::now() < retry {
            continue;
        }
        let (sdk, home) = (places.folder("Sdk", "sdk"), places.folder("Home", "home"));
        let installed = places.program.is_file() && if emulator {
            sdk.join("emulator/emulator").is_file()
        } else {
            ["adb", "scrcpy-server"].iter().all(|tool| places.data.join("tools/scrcpy").join(tool).is_file())
        };
        match installed.then(|| start(host, app, emulator, &sdk, &home)) {
            Some(Ok(new)) => {
                running = Some(new);
                app.state.store(crate::WAITING, Ordering::Relaxed);
            }
            other => {
                if let Some(Err(error)) = other {
                    host.log(LogLevel::Warn, &format!("FruitBridge: {error}"));
                }
                app.state.store(crate::MISSING, Ordering::Relaxed);
                retry = Instant::now() + Duration::from_secs(5);
            }
        }
    }
    app.input.0.lock().unwrap().take();
}

fn start(host: Host, app: &crate::App, emulator: bool, sdk: &Path, home: &Path) -> std::io::Result<Running> {
    let (read, write) = std::io::pipe()?;
    unsafe { fcntl(write.as_raw_fd(), 4, 0o4000) }; // F_SETFL, O_NONBLOCK.
    let pid = std::process::id().to_string();
    let text = |path: &Path| path.to_str().map(str::to_string).ok_or_else(|| std::io::Error::other("A folder's name is not text"));
    let mut words = vec![text(&places_program(app))?, "--managed".into(), pid];
    if emulator {
        words.extend(["--virtual".into(), text(sdk)?, text(home)?]);
        if app.vulkan.load(Ordering::Relaxed) {
            words.push("--vulkan".into());
        }
    }
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let started = host.programs().start(&words, Some(read.as_fd()), 0, true)?;
    host.log(LogLevel::Info, &format!("FruitBridge: receiver {} started", started.pid));
    *app.input.0.lock().unwrap() = Some(write);
    let ended = Arc::new(AtomicBool::new(false));
    let over = Arc::clone(&ended);
    let messages = Arc::clone(&app.messages);
    thread::spawn(move || {
        for line in BufReader::new(started.output).split(b'\n').map_while(Result::ok) {
            // A message for the mod, or a line of the log. Messages can be private.
            if let Some(hex) = line.strip_prefix(&[2]) {
                messages.lock().unwrap().push(String::from_utf8_lossy(hex).into_owned());
            } else {
                host.log(LogLevel::Info, &String::from_utf8_lossy(&line));
            }
        }
        over.store(true, Ordering::Relaxed);
    });
    thread::spawn(move || {
        for line in BufReader::new(started.errors).split(b'\n').map_while(Result::ok) {
            host.log(LogLevel::Warn, &String::from_utf8_lossy(&line));
        }
    });
    Ok(Running { emulator, ended })
}

fn places_program(app: &crate::App) -> PathBuf {
    app.places.program.clone()
}
