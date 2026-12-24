//! Linux: one Unix socket to the game, `/proc`, and PulseAudio's own player.
//! The game's side of the socket is `poc/pengvin/screen-test/live.rs`.
use std::ffi::{c_int, c_ulong, c_void};
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::net::Shutdown;
use std::os::fd::{AsRawFd, FromRawFd};
use std::os::unix::net::{UnixListener, UnixStream};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::Duration;

use crate::input::{Packet, Wait};
use crate::sound::{BYTES_PER_MS, RATE};
use crate::{STOP, stopping};

pub const EMULATOR: &str = "emulator/emulator";
pub const ADB: &str = "tools/scrcpy/adb";
/// Any installed one.
pub const FFMPEG: &str = "ffmpeg";
pub const NOWHERE: &str = "/dev/null";
/// What the package itself must bring.
pub const TOOLS: &[&str] = &[ADB];

unsafe extern "C" {
    fn signal(number: c_int, handler: extern "C" fn(c_int)) -> usize;
    fn prctl(option: c_int, value: c_ulong, ...) -> c_int;
    fn setpriority(which: c_int, who: u32, value: c_int) -> c_int;
    fn getuid() -> u32;
    fn getsockopt(fd: c_int, level: c_int, name: c_int, value: *mut c_void, length: *mut u32) -> c_int;
    fn fcntl(fd: c_int, command: c_int, ...) -> c_int;
    fn ioctl(fd: c_int, request: c_ulong, ...) -> c_int;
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

/// The game's connection and its number. It is there while the phone shows Android.
#[derive(Default)]
struct Link {
    now: Mutex<(u64, Option<UnixStream>)>,
    new: Condvar,
}

impl Link {
    fn get(&self, wait: Duration) -> Option<(u64, UnixStream)> {
        let now = self.new.wait_timeout_while(self.now.lock().unwrap(), wait, |now| now.1.is_none()).unwrap().0;
        now.1.as_ref().and_then(|link| Some((now.0, link.try_clone().ok()?)))
    }

    fn set(&self, link: UnixStream) {
        let mut now = self.now.lock().unwrap();
        if let Some(old) = now.1.replace(link) {
            let _ = old.shutdown(Shutdown::Both);
        }
        now.0 += 1;
        self.new.notify_all();
    }

    /// Only the one that failed: a newer one may be there already.
    fn lost(&self, number: u64) {
        let mut now = self.now.lock().unwrap();
        if now.0 == number
            && let Some(old) = now.1.take()
        {
            let _ = old.shutdown(Shutdown::Both);
        }
    }
}

/// Only the game itself may see Android, not every program of this user.
fn is_game(link: &UnixStream, pid: u32) -> bool {
    let (mut who, mut length) = ([0u32; 3], 12); // Process, user, group.
    let known = unsafe { getsockopt(link.as_raw_fd(), 1, 17, who.as_mut_ptr().cast(), &mut length) } == 0;
    known && who[0] == pid && who[1] == unsafe { getuid() }
}

fn runtime() -> io::Result<PathBuf> {
    std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).ok_or_else(|| io::Error::other("XDG_RUNTIME_DIR is missing"))
}

/// The game that started this program.
pub struct Game {
    link: Arc<Link>,
}

impl Game {
    pub fn open(pid: u32, android: bool) -> io::Result<Self> {
        unsafe {
            signal(15, stop);
            signal(2, stop);
        }
        let listener = match std::env::var("FRUITBRIDGE_LISTEN_FD").ok().and_then(|fd| fd.parse().ok()) {
            // Safe because the launcher opened it for this program alone.
            Some(fd) => unsafe { UnixListener::from_raw_fd(fd) },
            None => {
                let folder = runtime()?.join(format!("fruitbridge-title-{pid}"));
                let path = folder.join(if android { "virtual" } else { "physical" });
                fs::create_dir_all(&folder)?;
                fs::set_permissions(&folder, std::os::unix::fs::PermissionsExt::from_mode(0o700))?;
                let _ = fs::remove_file(&path);
                UnixListener::bind(path)?
            }
        };
        Ok(Self::listen(listener, pid))
    }

    fn listen(listener: UnixListener, pid: u32) -> Self {
        let link = Arc::new(Link::default());
        let shared = Arc::clone(&link);
        let _ = listener.set_nonblocking(true);
        thread::spawn(move || {
            while !stopping() {
                match listener.accept() {
                    Ok((new, _)) if is_game(&new, pid) => {
                        let _ = new.set_nonblocking(false);
                        // A game that stopped reading must not hold Android up.
                        let _ = new.set_write_timeout(Some(Duration::from_secs(1)));
                        shared.set(new);
                    }
                    Ok(_) => {}
                    Err(_) => thread::sleep(Duration::from_millis(50)),
                }
                if !Path::new(&format!("/proc/{pid}")).exists() {
                    STOP.store(true, Ordering::Release);
                }
            }
        });
        Self { link }
    }

    /// Whether the phone is out and shows Android. Waits this long for it.
    pub fn shown(&self, wait: Duration) -> bool {
        self.link.get(wait).is_some()
    }

    /// The mod for Linux cannot show texts yet.
    pub fn teller(&self) -> Option<impl Fn(&str) + Send + 'static> {
        None::<fn(&str)>
    }
}

/// The mod for Linux still brings its own cameras and microphone.
pub struct Window;

impl Game {
    pub fn window(&self) -> Window {
        Window
    }
}

impl Window {
    pub fn command(&self, _size: (u32, u32), _crop: fn(u32, u32) -> [u32; 4]) -> io::Result<Command> {
        Err(io::ErrorKind::Unsupported.into())
    }
}

pub fn feed(lens: &str) -> String {
    lens.into()
}

pub struct Feed(File);

impl Feed {
    pub fn new(_name: &str) -> io::Result<Self> {
        Err(io::ErrorKind::Unsupported.into())
    }

    pub fn reader(&self) -> bool {
        false
    }

    pub fn stays(&self) -> bool {
        false
    }
}

impl From<Feed> for File {
    fn from(feed: Feed) -> Self {
        feed.0
    }
}

impl From<Feed> for Stdio {
    fn from(feed: Feed) -> Self {
        feed.0.into()
    }
}

pub struct Recorder;

impl Recorder {
    pub fn open() -> io::Result<Self> {
        Err(io::ErrorKind::Unsupported.into())
    }

    pub fn read(&mut self) -> io::Result<Vec<u8>> {
        Err(io::ErrorKind::Unsupported.into())
    }
}

/// The clipboard belongs to the desktop, and every desktop has its own way.
pub fn copied() -> Option<String> {
    None
}

pub fn copy(_text: &str) {}

/// Pictures go to the game as they are, one after the other.
pub struct Screen(Arc<Link>);

impl Screen {
    pub fn new(game: &Game) -> io::Result<Self> {
        Ok(Self(Arc::clone(&game.link)))
    }

    pub fn publish(&mut self, rgba: &[u8]) -> io::Result<bool> {
        let Some((number, mut link)) = self.0.get(Duration::ZERO) else { return Ok(false) };
        let sent = link.write_all(rgba).is_ok();
        if !sent {
            self.0.lost(number); // Half a picture may be on its way: start anew.
        }
        Ok(sent)
    }
}

/// Touches and keys from the game: three numbers each, on the same socket.
pub struct Inbox {
    link: Arc<Link>,
    closing: Arc<AtomicBool>,
    from: Option<(u64, UnixStream)>,
    bytes: [u8; 6],
    filled: usize,
}

/// Ends the wait of its inbox.
pub struct Closer(Arc<AtomicBool>);

impl Drop for Closer {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Release);
    }
}

impl Inbox {
    pub fn new(game: &Game) -> io::Result<(Self, Closer)> {
        let closing = Arc::new(AtomicBool::new(false));
        let inbox = Self { link: Arc::clone(&game.link), closing: Arc::clone(&closing), from: None, bytes: [0; 6], filled: 0 };
        Ok((inbox, Closer(closing)))
    }

    pub fn next(&mut self) -> io::Result<Wait> {
        while !self.closing.load(Ordering::Acquire) {
            let Some((number, link)) = self.from.as_mut() else {
                self.from = self.link.get(Duration::from_millis(100));
                self.filled = 0;
                if let Some((_, link)) = &self.from {
                    link.set_read_timeout(Some(Duration::from_millis(100)))?;
                }
                continue;
            };
            match link.read(&mut self.bytes[self.filled..]) {
                Ok(count) if count > 0 => self.filled += count,
                Err(error) if matches!(error.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted) => continue,
                _ => {
                    self.link.lost(*number);
                    self.from = None;
                    return Ok(Wait::Left);
                }
            }
            if self.filled == 6 {
                self.filled = 0;
                let word = |at: usize| u16::from_be_bytes([self.bytes[at], self.bytes[at + 1]]);
                if let Some(wait) = translate(word(0), word(2), word(4)) {
                    return Ok(wait);
                }
            }
        }
        Ok(Wait::Closed)
    }
}

/// From the numbers of the game's side to the common ones.
fn translate(kind: u16, a: u16, b: u16) -> Option<Wait> {
    let (x, y) = (a.into(), b.into());
    let kind = match kind {
        0 => 1,
        1 => 3,
        2 => 2,
        3 => 6,
        4 => 8,
        5 => 7,
        7 => return Some(Wait::Packet(Packet { kind: if b != 0 { 12 } else { 13 }, x, y: 0 })),
        9 if a == 0 => return Some(Wait::Left), // The large window closed.
        _ => return None, // Rotation and controllers are not here yet.
    };
    Some(Wait::Packet(Packet { kind, x, y }))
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
        self.pipe.write_all(&sound)
    }
}

impl Drop for Speaker {
    fn drop(&mut self) {
        let _ = self.player.kill();
        let _ = self.player.wait();
    }
}

#[cfg(test)]
fn test_game(name: &str) -> (Game, PathBuf) {
    let path = std::env::temp_dir().join(format!("fruitbridge-{name}-{}", std::process::id()));
    let _ = fs::remove_file(&path);
    let game = Game::listen(UnixListener::bind(&path).unwrap(), std::process::id());
    (game, path)
}

#[test]
fn pictures_and_touches_share_the_games_socket() {
    use crate::pictures::SIZE;
    let (game, path) = test_game("link");
    let (mut inbox, closer) = Inbox::new(&game).unwrap();
    let mut screen = Screen::new(&game).unwrap();
    assert!(!game.shown(Duration::ZERO) && !screen.publish(&vec![1; SIZE]).unwrap());
    for round in 0..2u8 {
        let mut mod_side = UnixStream::connect(&path).unwrap();
        assert!(game.shown(Duration::from_secs(2)));
        let mut reader = mod_side.try_clone().unwrap();
        let read = thread::spawn(move || {
            let mut picture = vec![0; SIZE];
            reader.read_exact(&mut picture).unwrap();
            picture[SIZE - 1]
        });
        assert!(screen.publish(&vec![round + 5; SIZE]).unwrap());
        assert_eq!(read.join().unwrap(), round + 5);
        mod_side.write_all(&[0, 2, 1, 0, 0]).unwrap();
        thread::sleep(Duration::from_millis(20));
        mod_side.write_all(&[9, 0, 6, 0, 0, 0, 0, 0, 7, 0, 30, 0, 1]).unwrap(); // A move, a turn, a key.
        assert!(matches!(inbox.next().unwrap(), Wait::Packet(Packet { kind: 2, x: 256, y: 9 })));
        assert!(matches!(inbox.next().unwrap(), Wait::Packet(Packet { kind: 12, x: 30, .. })));
        drop(mod_side);
        assert!(matches!(inbox.next().unwrap(), Wait::Left));
        assert!(!game.shown(Duration::ZERO));
    }
    drop(closer);
    assert!(matches!(inbox.next().unwrap(), Wait::Closed));
    fs::remove_file(path).unwrap();
}

#[test]
fn a_family_knows_its_own() {
    let family = Family::start(Command::new("sh").args(["-c", "sleep 20 & echo $!; wait"]).stdout(Stdio::piped()));
    let mut family = family.unwrap();
    let mut line = [0; 16];
    let count = family.child.stdout.as_mut().unwrap().read(&mut line).unwrap();
    let inner: u32 = std::str::from_utf8(&line[..count]).unwrap().trim().parse().unwrap();
    assert!(family.has(inner) && family.has(family.child.id()));
    assert!(!family.has(std::process::id()) && !family.has(1));
}
