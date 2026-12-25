//! Linux: shared files, named pipes, `/proc`, and PulseAudio's own programs.
//! The mod starts this program. Its input brings touches and keys and lasts as
//! long as the mod wants Android; its output takes our log and messages.
use std::ffi::{c_int, c_ulong};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::OpenOptionsExt;
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use crate::input::{Packet, Wait};
use crate::meeting::slots::Slots;
use crate::sound::{BYTES_PER_MS, RATE};
use crate::{STOP, mic, stopping};

pub const EMULATOR: &str = "emulator/emulator";
pub const ADB: &str = "tools/scrcpy/adb";
/// Any installed one.
pub const FFMPEG: &str = "ffmpeg";
pub const NOWHERE: &str = "/dev/null";
/// What `setup-usb.sh` must have brought.
pub const TOOLS: &[&str] = &[ADB];
/// A named pipe has one writer. The emulator waits for it when it opens one.
pub const FEEDS: usize = 1;

unsafe extern "C" {
    fn signal(number: c_int, handler: extern "C" fn(c_int)) -> usize;
    fn prctl(option: c_int, value: c_ulong, ...) -> c_int;
    fn setpriority(which: c_int, who: u32, value: c_int) -> c_int;
    fn fcntl(fd: c_int, command: c_int, ...) -> c_int;
    fn ioctl(fd: c_int, request: c_ulong, ...) -> c_int;
    fn mkfifo(path: *const std::ffi::c_char, mode: u32) -> c_int;
    fn poll(fds: *mut Poll, count: c_ulong, ms: c_int) -> c_int;
}

#[repr(C)]
struct Poll {
    fd: c_int,
    wanted: i16,
    happened: i16,
}

/// What happens to it within this time, 0 for nothing.
fn watch(fd: c_int, wanted: i16, wait: Duration) -> i16 {
    let mut one = Poll { fd, wanted, happened: 0 };
    if unsafe { poll(&mut one, 1, wait.as_millis() as c_int) } > 0 { one.happened } else { 0 }
}

extern "C" fn stop(_: c_int) {
    STOP.store(true, Ordering::Release);
}

/// A helper program that ends with this one.
pub fn quiet(command: &mut Command) -> &mut Command {
    unsafe {
        command.pre_exec(|| {
            prctl(1, 9); // PR_SET_PDEATHSIG, SIGKILL.
            Ok(())
        })
    }
}

/// FruitBridge's own folder: a mod for PengVIn brings no programs of others.
pub fn home() -> io::Result<PathBuf> {
    let share = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).filter(|path| path.is_absolute());
    let user = || std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share"));
    Ok(share.or_else(user).ok_or_else(|| io::Error::other("HOME is missing"))?.join("fruitbridge"))
}

fn runtime() -> io::Result<PathBuf> {
    std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).ok_or_else(|| io::Error::other("XDG_RUNTIME_DIR is missing"))
}

/// The mod makes this folder for its game, only for this user.
fn folder(pid: u32) -> io::Result<PathBuf> {
    Ok(runtime()?.join(format!("fruitbridge-{pid}")))
}

/// The game that started this program.
pub struct Game {
    folder: PathBuf,
    screen: Arc<Slots>,
    /// Wakes the inbox that waits for packets.
    news: Sender<Option<Packet>>,
    packets: Arc<Mutex<Receiver<Option<Packet>>>>,
}

static FOLDER: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
/// The game's own, for what is not about pictures.
static SCREEN: std::sync::OnceLock<Arc<Slots>> = std::sync::OnceLock::new();

impl Game {
    pub fn open(pid: u32, _android: bool) -> io::Result<Self> {
        unsafe {
            signal(15, stop);
            signal(2, stop);
        }
        let folder = folder(pid)?;
        let game = Self::at(folder.clone())?;
        let _ = FOLDER.set(folder);
        let _ = SCREEN.set(Arc::clone(&game.screen));
        let news = game.news.clone();
        thread::spawn(move || {
            let (mut from, mut bytes) = (io::stdin().lock(), [0; 16]);
            // Its end is the end of the game, or the player chose another Android.
            while from.read_exact(&mut bytes).is_ok() {
                let _ = news.send(Some(packet(&bytes)));
            }
            STOP.store(true, Ordering::Release);
            let _ = news.send(None);
        });
        Ok(game)
    }

    fn at(folder: PathBuf) -> io::Result<Self> {
        let screen = Arc::new(Slots::open(&folder.join("screen"), crate::meeting::SIZE, false)?);
        let (news, packets) = mpsc::channel();
        Ok(Self { folder, screen, news, packets: Arc::new(Mutex::new(packets)) })
    }

    /// Whether the phone is out and shows Android. Waits this long for it.
    pub fn shown(&self, wait: Duration) -> bool {
        let end = Instant::now() + wait;
        while !self.screen.shown() {
            if Instant::now() >= end || stopping() {
                return false;
            }
            thread::sleep(Duration::from_millis(10));
        }
        true
    }

    /// The mod turns the phone in the character's hand like Android.
    pub fn turn(&self, turn: u8) {
        self.screen.turn(turn);
    }

    /// Brings the mod short texts, each as one line of our output.
    pub fn teller(&self) -> Option<impl Fn(&str) + Send + 'static> {
        Some(|text: &str| {
            let end = (0..=text.len().min(1000)).rev().find(|&end| text.is_char_boundary(end)).unwrap_or(0);
            println!("\u{2}{}", text.bytes().take(end).map(|byte| format!("{byte:02x}")).collect::<String>());
        })
    }

    pub fn window(&self) -> Window {
        Window(self.folder.join("camera"))
    }
}

fn packet(bytes: &[u8; 16]) -> Packet {
    let word = |at: usize| i32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
    Packet { kind: word(0) as u32, x: word(4), y: word(8) }
}

/// The game's picture. The mod takes it from the game itself, without anything
/// that lies in front of it.
pub struct Window(PathBuf);

impl Window {
    pub fn film(&self, _whole: bool, size: usize, each: &mut dyn FnMut(Option<&[u8]>) -> bool) -> io::Result<()> {
        let camera = Slots::open(&self.0, size, false)?;
        let (mut last, mut picture) = (0, vec![0; size]);
        camera.newer(&mut last, &mut picture); // An old one, from an earlier use.
        loop {
            let new = camera.newer(&mut last, &mut picture);
            if !each(new.then_some(&picture)) {
                return Ok(());
            }
            thread::sleep(Duration::from_millis(5));
        }
    }
}

/// Runs Android on an AMD integrated graphics chip when the game has an AMD card
/// of its own. A game that fills the card's memory stutters if Android takes
/// part of it. FRUITBRIDGE_ANDROID_GPU=main keeps Android on the main card.
pub fn graphics() -> Vec<(&'static str, String)> {
    if std::env::var_os("FRUITBRIDGE_ANDROID_GPU").is_some_and(|gpu| gpu == "main") {
        return Vec::new();
    }
    let (mut integrated, mut cards) = (Vec::new(), 0);
    for device in fs::read_dir("/sys/bus/pci/devices").into_iter().flatten().flatten().map(|device| device.path()) {
        let amd = fs::canonicalize(device.join("driver")).is_ok_and(|driver| driver.ends_with("amdgpu"));
        let memory = fs::read_to_string(device.join("mem_info_vram_total")).ok().and_then(|size| size.trim().parse::<u64>().ok());
        match memory.filter(|_| amd) {
            Some(size) if size < 3 << 30 => integrated.push(device), // It only borrows a little of the PC's.
            Some(_) => cards += 1,
            None => {}
        }
    }
    let [device] = integrated.as_slice() else { return Vec::new() };
    let id = |name| fs::read_to_string(device.join(name)).unwrap_or_default().trim().trim_start_matches("0x").to_string();
    if cards == 0 {
        return Vec::new();
    }
    let place = device.file_name().unwrap_or_default().to_string_lossy().replace([':', '.'], "_");
    println!("[Virtual] Android uses the integrated graphics");
    vec![
        ("DRI_PRIME", format!("pci-{place}")),
        ("MESA_VK_DEVICE_SELECT", format!("{}:{}!", id("vendor"), id("device"))),
        ("MESA_VK_DEVICE_SELECT_FORCE_DEFAULT_DEVICE", "1".into()),
    ]
}

/// Here the mod sends its settings by itself.
pub fn setting(_: &str) -> Option<String> {
    None
}

/// The game's own graphics driver and its settings, which PengVIn gives to
/// everything that it starts. They are made for the game: Android uses the PC's.
pub fn unwanted() -> Vec<std::ffi::OsString> {
    const DRIVER: [&str; 3] = ["VK_DRIVER_FILES", "VK_ICD_FILENAMES", "VK_ADD_DRIVER_FILES"];
    let names = std::env::vars_os().map(|(name, _)| name);
    names
        .filter(|name| {
            let name = name.to_string_lossy();
            DRIVER.contains(&&*name) || ["RADV_", "radv_", "NVK_", "ACO_", "MESA_SHADER_CACHE_"].iter().any(|start| name.starts_with(start))
        })
        .collect()
}

/// Where the emulator reads a camera or the microphone.
pub fn feed(name: &str) -> String {
    let folder = FOLDER.get().cloned().unwrap_or_else(std::env::temp_dir);
    folder.join(name).to_string_lossy().into_owned()
}

/// Gives a feed that waits a reader for a moment, so that it can end.
pub fn wake(name: &str) {
    let reader = OpenOptions::new().read(true).custom_flags(0o4000).open(name); // Without waiting for a writer.
    thread::sleep(Duration::from_millis(15));
    drop(reader);
}

/// One of them, for one reader.
pub struct Feed {
    path: PathBuf,
    pipe: std::sync::OnceLock<File>,
}

impl Feed {
    pub fn new(name: &str) -> io::Result<Self> {
        let path = std::ffi::CString::new(name).map_err(io::Error::other)?;
        if unsafe { mkfifo(path.as_ptr(), 0o600) } != 0 && io::Error::last_os_error().kind() != io::ErrorKind::AlreadyExists {
            return Err(io::Error::last_os_error());
        }
        Ok(Self { path: name.into(), pipe: std::sync::OnceLock::new() })
    }

    /// Waits for a reader.
    pub fn reader(&self) -> bool {
        loop {
            // Refused until somebody has opened the other end.
            match OpenOptions::new().write(true).custom_flags(0o4000).open(&self.path) {
                Ok(pipe) => {
                    unsafe {
                        fcntl(pipe.as_raw_fd(), 4, 0); // Waits from now on.
                        fcntl(pipe.as_raw_fd(), 1031, 1 << 13); // Little room: a full pipe is a delay.
                    }
                    return self.pipe.set(pipe).is_ok();
                }
                Err(error) if error.raw_os_error() == Some(6) => thread::sleep(Duration::from_millis(5)),
                Err(_) => return false,
            }
        }
    }

    pub fn write(&self, video: &[u8]) -> io::Result<()> {
        self.pipe.get().map_or(Ok(()), |mut pipe| pipe.write_all(video))
    }

    /// False: it only looked whether there is something.
    pub fn stays(&self) -> bool {
        thread::sleep(Duration::from_millis(60));
        self.pipe.get().is_some_and(|pipe| watch(pipe.as_raw_fd(), 0, Duration::ZERO) & 8 == 0) // POLLERR.
    }
}

impl From<Feed> for File {
    fn from(feed: Feed) -> Self {
        feed.pipe.into_inner().expect("a feed is used after its reader came")
    }
}

/// The PC's microphones: the name to open one, and the one to show. What the speakers
/// play is never one.
pub fn microphones() -> io::Result<Vec<(String, String)>> {
    let list = Command::new("pactl").args(["list", "sources"]).env("LC_ALL", "C").stdin(Stdio::null()).output()?;
    if !list.status.success() {
        return Err(io::Error::other("The sound server does not answer"));
    }
    Ok(sources(&String::from_utf8_lossy(&list.stdout)))
}

fn sources(list: &str) -> Vec<(String, String)> {
    let mut found: Vec<(String, String)> = Vec::new();
    for line in list.lines() {
        // One tab: what lies deeper belongs to a port or a property.
        if let Some(name) = line.strip_prefix("\tName: ") {
            found.push((name.into(), name.into()));
        } else if let (Some(text), Some(last)) = (line.strip_prefix("\tDescription: "), found.last_mut()) {
            last.1 = text.into();
        }
    }
    found.retain(|(name, _)| !name.ends_with(".monitor"));
    found
}

#[test]
fn only_microphones_are_listed() {
    let list = "Source #1\n\tState: IDLE\n\tName: out.monitor\n\tDescription: Monitor of Out\nSource #2\n\tName: in.usb\n\tDescription: Headset, Mono\n\tProperties:\n\t\tdevice.description = \"x\"\n\t\tName: no\nSource #3\n\tName: bare\n";
    assert_eq!(sources(list), [("in.usb".into(), "Headset, Mono".into()), ("bare".into(), "bare".into())]);
}

/// The one that the player picked in the mod's menu, which writes it there.
fn picked() -> Option<String> {
    let name = std::fs::read_to_string(home().ok()?.join("microphone")).ok()?;
    Some(name.trim().to_string()).filter(|name| !name.is_empty())
}

/// The picked microphone, or the PC's usual one, 16 bit mono.
pub struct Recorder {
    program: Child,
    from: ChildStdout,
}

impl Recorder {
    const PIECE: usize = mic::RATE as usize * 2 / 50; // 20 ms.

    pub fn open() -> io::Result<Self> {
        let usual = || {
            let usual = Command::new("pactl").arg("get-default-source").stdin(Stdio::null()).output()?;
            Ok::<_, io::Error>(String::from_utf8_lossy(&usual.stdout).trim().to_string())
        };
        let name = match picked() {
            // The sound server would open another one instead, unasked.
            Some(name) if !microphones()?.iter().any(|(other, _)| *other == name) => {
                return Err(io::Error::other("The picked microphone is not connected"));
            }
            Some(name) => name,
            None => usual()?,
        };
        // What the speakers play is never a microphone.
        if name.is_empty() || name.ends_with(".monitor") {
            return Err(io::Error::other("No microphone is chosen in the sound settings"));
        }
        let mut command = Command::new("parec");
        command.args(["--raw", "--format=s16le", "--channels=1", "--latency-msec=20", "--client-name=FruitBridge", "--stream-name=Microphone"]);
        command.arg(format!("--rate={}", mic::RATE)).arg(format!("--device={name}"));
        let mut program = quiet(&mut command).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn()?;
        let from = program.stdout.take().unwrap();
        Ok(Self { program, from })
    }

    /// The next 20 ms. Empty: nothing came for a while.
    pub fn read(&mut self) -> io::Result<Vec<u8>> {
        if watch(self.from.as_raw_fd(), 1, Duration::from_millis(300)) == 0 {
            return Ok(Vec::new());
        }
        let mut sound = vec![0; Self::PIECE];
        self.from.read_exact(&mut sound).map_err(|_| io::Error::other("The microphone went away"))?;
        Ok(sound)
    }
}

impl Drop for Recorder {
    fn drop(&mut self) {
        let _ = self.program.kill();
        let _ = self.program.wait();
    }
}

/// The desktop's own clipboard programs, for Wayland and for X11.
fn clipboard(wayland: &[&str], x11: &[&str]) -> Command {
    let words = if std::env::var_os("WAYLAND_DISPLAY").is_some() { wayland } else { x11 };
    let mut command = Command::new(words[0]);
    command.args(&words[1..]).stderr(Stdio::null());
    command
}

/// The text that the PC has copied.
pub fn copied() -> Option<String> {
    let mut command = clipboard(&["wl-paste", "--no-newline", "--type", "text"], &["xclip", "-out", "-selection", "clipboard"]);
    let mut program = quiet(&mut command).stdin(Stdio::null()).stdout(Stdio::piped()).spawn().ok()?;
    let mut from = program.stdout.take()?;
    let (mut text, mut piece, end) = (Vec::new(), [0; 4096], Instant::now() + Duration::from_millis(700));
    // The program that copied it may not answer.
    let whole = loop {
        if text.len() > 1 << 20 || watch(from.as_raw_fd(), 1, end.saturating_duration_since(Instant::now())) == 0 {
            break false;
        }
        match from.read(&mut piece) {
            Ok(0) => break true,
            Ok(count) => text.extend(&piece[..count]),
            Err(_) => break false,
        }
    };
    if !whole {
        let _ = program.kill();
    }
    let good = program.wait().is_ok_and(|status| status.success());
    (whole && good).then(|| String::from_utf8(text).ok()).flatten()
}

pub fn copy(text: &str) {
    // It stays behind to hand the text out, also after this program.
    let mut command = clipboard(&["wl-copy", "--type", "text/plain;charset=utf-8"], &["xclip", "-in", "-selection", "clipboard"]);
    if let Ok(mut program) = command.stdin(Stdio::piped()).stdout(Stdio::null()).spawn() {
        if let Some(mut to) = program.stdin.take() {
            let _ = to.write_all(text.as_bytes());
        }
        thread::spawn(move || program.wait());
    }
}

/// Pictures go to the mod in shared memory.
pub struct Screen(Arc<Slots>);

impl Screen {
    pub fn new(game: &Game) -> io::Result<Self> {
        Ok(Self(Arc::clone(&game.screen)))
    }

    pub fn publish(&mut self, rgba: &[u8]) -> io::Result<bool> {
        self.0.publish(rgba);
        Ok(true)
    }
}

/// Touches and keys from the mod.
pub struct Inbox {
    packets: Arc<Mutex<Receiver<Option<Packet>>>>,
    closing: Arc<AtomicBool>,
}

/// Ends the wait of its inbox.
pub struct Closer(Arc<AtomicBool>, Sender<Option<Packet>>);

impl Drop for Closer {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Release);
        let _ = self.1.send(None);
    }
}

impl Inbox {
    pub fn new(game: &Game) -> io::Result<(Self, Closer)> {
        let closing = Arc::new(AtomicBool::new(false));
        let inbox = Self { packets: Arc::clone(&game.packets), closing: Arc::clone(&closing) };
        Ok((inbox, Closer(closing, game.news.clone())))
    }

    /// Sleeps until something happens: no polling.
    pub fn next(&mut self) -> io::Result<Wait> {
        let packets = self.packets.lock().unwrap();
        while !self.closing.load(Ordering::Acquire) {
            match packets.recv() {
                Ok(Some(packet)) => return Ok(Wait::Packet(packet)),
                Ok(None) if stopping() => return Ok(Wait::Left),
                Ok(None) => {} // Meant for this inbox or for an earlier one.
                Err(_) => break,
            }
        }
        Ok(Wait::Closed)
    }
}

/// A program and everything it starts.
pub struct Family {
    pub child: Child,
}

impl Family {
    pub fn start(command: &mut Command) -> io::Result<Self> {
        let child = quiet(command).spawn()?;
        unsafe { setpriority(0, child.id(), 5) }; // The game goes first.
        Ok(Self { child })
    }

    pub fn has(&self, mut pid: u32) -> bool {
        while pid > 1 && pid != self.child.id() {
            // The name may hold spaces and brackets: the parent comes after the last one.
            let stat = fs::read_to_string(format!("/proc/{pid}/stat")).unwrap_or_default();
            pid = stat.rsplit_once(')').and_then(|(_, rest)| rest.split_whitespace().nth(1)?.parse().ok()).unwrap_or(0);
        }
        pid > 1
    }
}

impl Drop for Family {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Where running emulators describe themselves.
pub fn running_emulators() -> Option<PathBuf> {
    Some(runtime().ok()?.join("avd/running"))
}

/// One Android at a time. The previous one may still be powering off.
pub struct Only(#[allow(dead_code)] File);

impl Only {
    pub fn wait() -> io::Result<Self> {
        let file = File::create(runtime()?.join("fruitbridge-android.lock"))?;
        while file.try_lock().is_err() {
            if stopping() {
                return Err(io::Error::other("The game ended first"));
            }
            thread::sleep(Duration::from_millis(100));
        }
        Ok(Self(file))
    }
}

/// How much the sound server itself keeps.
const SERVER_MS: usize = 30;

/// The PC's usual output, through PulseAudio's or PipeWire's `pacat`.
pub struct Speaker {
    player: Child,
    pipe: ChildStdin,
}

impl Speaker {
    pub fn open() -> io::Result<Self> {
        let mut command = Command::new("pacat");
        let mut player = quiet(&mut command)
            .args(["--playback", "--raw", "--format=s16le", "--channels=2", "--client-name=FruitBridge", "--stream-name=Android"])
            .arg(format!("--rate={RATE}"))
            .arg(format!("--latency-msec={SERVER_MS}"))
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        let pipe = player.stdin.take().unwrap();
        unsafe {
            fcntl(pipe.as_raw_fd(), 1031, 1 << 20); // F_SETPIPE_SZ: never full.
            fcntl(pipe.as_raw_fd(), 4, 0o4000); // F_SETFL, O_NONBLOCK: never waits.
        }
        Ok(Self { player, pipe })
    }

    /// Bytes that are not played yet.
    pub fn waiting(&mut self) -> usize {
        let mut bytes: c_int = 0;
        unsafe { ioctl(self.pipe.as_raw_fd(), 0x541B, &mut bytes as *mut c_int) }; // FIONREAD.
        if bytes > 0 { bytes as usize + SERVER_MS * BYTES_PER_MS } else { 0 }
    }

    pub fn write(&mut self, sound: Vec<u8>) -> io::Result<()> {
        // The mod turns the car's radio off for it. Noise does not count.
        if let Some(screen) = SCREEN.get()
            && sound.chunks_exact(8).any(|frame| i16::from_le_bytes([frame[0], frame[1]]).unsigned_abs() >= 64)
        {
            screen.sing();
        }
        self.pipe.write_all(&sound)
    }
}

impl Drop for Speaker {
    fn drop(&mut self) {
        let _ = self.player.kill();
        let _ = self.player.wait();
    }
}

#[test]
fn packets_reach_the_inbox_and_it_closes() {
    let folder = std::env::temp_dir().join(format!("fruitbridge-inbox-{}", std::process::id()));
    fs::create_dir_all(&folder).unwrap();
    let mods = Slots::open(&folder.join("screen"), crate::meeting::SIZE, true).unwrap();
    let game = Game::at(folder.clone()).unwrap();
    assert!(!game.shown(Duration::from_millis(20)));
    mods.show(true);
    assert!(game.shown(Duration::ZERO));
    let (mut inbox, closer) = Inbox::new(&game).unwrap();
    let mut bytes = [0; 16];
    bytes[0] = 14;
    bytes[4] = 3;
    bytes[8..12].copy_from_slice(&(-5i32).to_le_bytes());
    game.news.send(Some(packet(&bytes))).unwrap();
    assert!(matches!(inbox.next(), Ok(Wait::Packet(Packet { kind: 14, x: 3, y: -5 }))));
    let waiting = thread::spawn(move || matches!(inbox.next(), Ok(Wait::Closed)));
    thread::sleep(Duration::from_millis(30));
    drop(closer);
    assert!(waiting.join().unwrap());
    let _ = fs::remove_dir_all(folder);
}

#[test]
fn a_feed_knows_who_only_looks() {
    let path = std::env::temp_dir().join(format!("fruitbridge-feed-{}", std::process::id())).to_string_lossy().into_owned();
    let feed = Feed::new(&path).unwrap();
    let reader = path.clone();
    let look = thread::spawn(move || drop(File::open(reader).unwrap()));
    assert!(feed.reader());
    look.join().unwrap();
    assert!(!feed.stays());
    drop(feed);
    let feed = Feed::new(&path).unwrap();
    let reader = path.clone();
    let read = thread::spawn(move || {
        let mut text = String::new();
        File::open(reader).unwrap().read_to_string(&mut text).unwrap();
        text
    });
    assert!(feed.reader() && feed.stays());
    File::from(feed).write_all(b"seen").unwrap();
    assert_eq!(read.join().unwrap(), "seen");
    let _ = fs::remove_file(path);
}
