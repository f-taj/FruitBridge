//! Windows: shared memory, named pipes, job objects, `waveOut` and `waveIn`.
use std::ffi::c_void;
use std::fs::File;
use std::io::{self, Read, Write};
use std::mem::size_of;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::ptr;
use std::sync::mpsc::{RecvTimeoutError, sync_channel};
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicU8, AtomicU32, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use crate::input::{Packet, Wait};
use crate::meeting::{SHOWN, crop};
use crate::pictures::{HEIGHT, SIZE, WIDTH};
use crate::{STOP, mic, sound};

pub const EMULATOR: &str = "emulator/emulator.exe";
pub const ADB: &str = "tools/scrcpy/adb.exe";
/// Beside this program.
pub const FFMPEG: &str = "ffmpeg.exe";
pub const NOWHERE: &str = "NUL";
/// What the package itself must bring.
pub const TOOLS: &[&str] = &[ADB, FFMPEG];

const SYNCHRONIZE: u32 = 0x0010_0000;
const FOREVER: u32 = u32::MAX;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GlobalAlloc(flags: u32, bytes: usize) -> isize;
    fn GlobalLock(memory: isize) -> *mut c_void;
    fn GlobalUnlock(memory: isize) -> i32;
    fn GlobalSize(memory: isize) -> usize;
    fn GlobalFree(memory: isize) -> isize;
    fn CreateFileMappingW(file: isize, security: *const c_void, protect: u32, high: u32, low: u32, name: *const u16) -> isize;
    fn MapViewOfFile(mapping: isize, access: u32, high: u32, low: u32, bytes: usize) -> *mut c_void;
    fn UnmapViewOfFile(address: *const c_void) -> i32;
    fn CreateEventW(security: *const c_void, manual: i32, set: i32, name: *const u16) -> isize;
    fn OpenEventW(access: u32, inherit: i32, name: *const u16) -> isize;
    fn SetEvent(event: isize) -> i32;
    fn CreateMutexW(security: *const c_void, owned: i32, name: *const u16) -> isize;
    fn ReleaseMutex(mutex: isize) -> i32;
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> isize;
    fn WaitForSingleObject(handle: isize, ms: u32) -> u32;
    fn WaitForMultipleObjects(count: u32, handles: *const isize, all: i32, ms: u32) -> u32;
    fn CloseHandle(handle: isize) -> i32;
    fn GetLastError() -> u32;
    fn CreateJobObjectW(security: *const c_void, name: *const u16) -> isize;
    fn SetInformationJobObject(job: isize, class: i32, info: *const c_void, length: u32) -> i32;
    fn AssignProcessToJobObject(job: isize, process: isize) -> i32;
    fn IsProcessInJob(process: isize, job: isize, result: *mut i32) -> i32;
    fn CreateNamedPipeW(name: *const u16, open: u32, mode: u32, instances: u32, out: u32, input: u32, timeout: u32, security: *const c_void) -> isize;
    fn ConnectNamedPipe(pipe: isize, overlapped: *mut Overlapped) -> i32;
    fn PeekNamedPipe(pipe: isize, buffer: *mut u8, bytes: u32, read: *mut u32, waiting: *mut u32, left: *mut u32) -> i32;
    fn DisconnectNamedPipe(pipe: isize) -> i32;
    fn ReadFile(file: isize, buffer: *mut u8, bytes: u32, read: *mut u32, overlapped: *mut Overlapped) -> i32;
    fn GetOverlappedResult(file: isize, overlapped: *mut Overlapped, bytes: *mut u32, wait: i32) -> i32;
    fn CancelIoEx(file: isize, overlapped: *mut Overlapped) -> i32;
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

/// Tests have names of their own, so they never meet a running game.
fn name(text: &str) -> Vec<u16> {
    wide(&if cfg!(test) { format!("{text}_test_{}", std::process::id()) } else { text.into() })
}

struct Handle(isize);

impl Handle {
    fn new(raw: isize) -> io::Result<Self> {
        if raw == 0 || raw == -1 { Err(io::Error::last_os_error()) } else { Ok(Self(raw)) }
    }

    fn event() -> io::Result<Self> {
        Self::new(unsafe { CreateEventW(ptr::null(), 1, 0, ptr::null()) })
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.0) };
    }
}

/// Keeps the handles for as long as it waits for them.
fn when_any(handles: [Handle; 2], then: impl FnOnce() + Send + 'static) {
    thread::spawn(move || {
        let raw = handles.each_ref().map(|handle| handle.0);
        unsafe { WaitForMultipleObjects(2, raw.as_ptr(), 0, FOREVER) };
        then();
        drop(handles);
    });
}

/// Android's quarter turns. At 1 and 3 its picture lies on its side.
static TURN: AtomicU8 = AtomicU8::new(0);
/// The game, for those who only have a word for the mod.
static PID: AtomicU32 = AtomicU32::new(0);

/// Brings the mod a short text. Without a mod that takes it, nothing happens.
fn tell(pid: u32, text: &[u8]) {
    if let Ok(mut slot) = std::fs::OpenOptions::new().write(true).open(format!(r"\\.\mailslot\FruitBridge_Notes_{pid}")) {
        let _ = slot.write_all(text);
    }
}

/// The game that started this program.
pub struct Game {
    pid: u32,
    visible: Handle,
}

impl Game {
    /// Android on this PC has its own stop event: it outlives the game a little,
    /// to power off.
    pub fn open(pid: u32, android: bool) -> io::Result<Self> {
        let open = |text: String| Handle::new(unsafe { OpenEventW(SYNCHRONIZE, 0, wide(&text).as_ptr()) });
        let stop = open(format!("Local\\FruitBridge_Stop{}_{pid}", if android { "Virtual" } else { "" }))?;
        let game = Handle::new(unsafe { OpenProcess(SYNCHRONIZE, 0, pid) })?;
        let visible = open(format!("Local\\FruitBridge_Visible_{pid}"))?;
        when_any([stop, game], || STOP.store(true, Ordering::Release));
        PID.store(pid, Ordering::Relaxed);
        Ok(Self { pid, visible })
    }

    /// Whether the phone is out and shows Android. Waits this long for it.
    pub fn shown(&self, wait: Duration) -> bool {
        unsafe { WaitForSingleObject(self.visible.0, wait.as_millis() as u32) == 0 }
    }

    /// The mod shows a landscape Android in a window of its own.
    pub fn turn(&self, turn: u8) {
        TURN.store(turn, Ordering::Relaxed);
    }

    /// Brings the mod short texts.
    pub fn teller(&self) -> Option<impl Fn(&str) + Send + 'static> {
        let pid = self.pid;
        Some(move |text: &str| {
            let end = (0..=text.len().min(1000)).rev().find(|&end| text.is_char_boundary(end)).unwrap_or(0);
            tell(pid, &text.as_bytes()[..end]);
        })
    }
}

/// The game's window, for its picture.
pub struct Window(u32);

impl Game {
    pub fn window(&self) -> Window {
        Window(self.pid)
    }
}

impl Window {
    /// The game's largest window, and its size in real pixels.
    fn find(&self) -> Option<(isize, u32, u32)> {
        struct Search(u32, Option<(isize, u32, u32)>);
        unsafe extern "system" fn each(window: isize, search: isize) -> i32 {
            unsafe {
                let search = &mut *(search as *mut Search);
                let (mut pid, mut area) = (0, [0i32; 4]);
                GetWindowThreadProcessId(window, &mut pid);
                if pid == search.0 && IsWindowVisible(window) != 0 && GetClientRect(window, &mut area) != 0 {
                    let [_, _, width, height] = area.map(|side| side.max(0) as u32);
                    if width >= 320 && height >= 240 && search.1.is_none_or(|(_, w, h)| width * height > w * h) {
                        search.1 = Some((window, width, height));
                    }
                }
            }
            1
        }
        let mut search = Search(self.0, None);
        unsafe {
            SetThreadDpiAwarenessContext(-4); // Real pixels, on every screen.
            EnumWindows(each, &raw mut search as isize);
        }
        search.1
    }

    /// Hands over raw RGBA pictures of the window, and of nothing in front of it,
    /// until it is told to stop: the whole one with black bars, or the character.
    pub fn film(&self, whole: bool, size: usize, each: &mut dyn FnMut(Option<&[u8]>) -> bool) -> io::Result<()> {
        let (window, across, down) = self.find().ok_or_else(|| io::Error::other("The game has no window"))?;
        let turn = TURN.load(Ordering::Relaxed);
        let lies = turn & 1 == 1;
        let [x, y, w, h] = if whole { [0, 0, across, down] } else { crop(across, down, lies) };
        let (width, height) = if lies { (SHOWN.1, SHOWN.0) } else { SHOWN };
        // The emulator's camera stays fixed while Android turns, so apps turn its picture:
        // one way for the back camera, the other way for the front one.
        let back = match (turn, whole) {
            (1, false) | (3, true) => ",transpose=cclock",
            (1, true) | (3, false) => ",transpose=clock",
            _ => "",
        };
        // As large as fits. The picture's format wants even numbers.
        let (wide, high) = if whole { (width.min(height * w / h) & !1, height.min(width * h / w) & !1) } else { (width, height) };
        let mut command = Command::new(FFMPEG);
        let source = format!(
            "gfxcapture=hwnd={window}:capture_cursor=0:max_framerate=30:crop_left={x}:crop_top={y}:crop_right={}:crop_bottom={}\
             :width={wide}:height={high}:resize_mode=scale:scale_mode=bicubic,hwdownload,format=bgra,format=rgba,pad={width}:{height}:-1:-1{back}",
            across - x - w,
            down - y - h
        );
        command.args(["-loglevel", "error", "-f", "lavfi", "-i", &source, "-f", "rawvideo", "-"]);
        command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
        let mut capture = Family::start(&mut command)?;
        let mut from = capture.child.stdout.take().unwrap();
        let (to, pictures) = sync_channel(1);
        let reader = thread::spawn(move || {
            let mut picture = vec![0; size];
            while from.read_exact(&mut picture).is_ok() && to.send(picture.clone()).is_ok() {}
        });
        // A window that stands still gives nothing new: its last picture stays.
        let mut last = None::<Vec<u8>>;
        loop {
            match pictures.recv_timeout(Duration::from_millis(200)) {
                Ok(picture) => last = Some(picture),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => break,
            }
            if !each(last.as_deref()) || turn != TURN.load(Ordering::Relaxed) {
                break;
            }
        }
        let _ = capture.child.kill();
        let _ = capture.child.wait();
        drop(pictures);
        let _ = reader.join();
        Ok(())
    }
}

/// How many of one feed wait at once: the emulator looks at it and at once opens
/// it again to read, so the next one must be there already.
pub const FEEDS: usize = 3;

/// Which graphics card the emulator uses: Windows decides.
pub fn graphics() -> [(&'static str, String); 0] {
    []
}

/// Where a camera's video can be read.
pub fn feed(lens: &str) -> String {
    format!(r"\\.\pipe\FruitBridge_Camera_{lens}_{}", std::process::id())
}

/// Gives a feed that waits a reader for a moment, so that it can end.
pub fn wake(name: &str) {
    drop(std::fs::OpenOptions::new().read(true).open(name));
    thread::sleep(Duration::from_millis(5));
}

/// A camera's video for one reader.
pub struct Feed(File);

impl Feed {
    pub fn new(name: &str) -> io::Result<Self> {
        // Both ways, only to notice a reader that leaves. Little room: a full
        // pipe would be a delay. Only for this PC.
        let pipe = Handle::new(unsafe { CreateNamedPipeW(wide(name).as_ptr(), 3, 8, 16, 1 << 13, 0, 0, ptr::null()) })?;
        let raw = pipe.0;
        std::mem::forget(pipe);
        Ok(Self(unsafe { OwnedHandle::from_raw_handle(raw as _) }.into()))
    }

    /// Waits for a reader.
    pub fn reader(&self) -> bool {
        unsafe { ConnectNamedPipe(self.0.as_raw_handle() as isize, ptr::null_mut()) != 0 || GetLastError() == 535 }
    }

    pub fn write(&self, video: &[u8]) -> io::Result<()> {
        (&self.0).write_all(video)
    }

    /// False: it only looked whether there is something.
    pub fn stays(&self) -> bool {
        thread::sleep(Duration::from_millis(60));
        let pipe = self.0.as_raw_handle() as isize;
        unsafe { PeekNamedPipe(pipe, ptr::null_mut(), 0, ptr::null_mut(), ptr::null_mut(), ptr::null_mut()) != 0 }
    }
}

impl From<Feed> for File {
    fn from(feed: Feed) -> Self {
        feed.0
    }
}

#[link(name = "user32")]
unsafe extern "system" {
    fn EnumWindows(each: unsafe extern "system" fn(isize, isize) -> i32, data: isize) -> i32;
    fn GetWindowThreadProcessId(window: isize, pid: *mut u32) -> u32;
    fn IsWindowVisible(window: isize) -> i32;
    fn GetClientRect(window: isize, area: *mut [i32; 4]) -> i32;
    fn SetThreadDpiAwarenessContext(context: isize) -> isize;
    fn OpenClipboard(window: isize) -> i32;
    fn CloseClipboard() -> i32;
    fn EmptyClipboard() -> i32;
    fn GetClipboardData(format: u32) -> isize;
    fn SetClipboardData(format: u32, data: isize) -> isize;
}

/// The PC's clipboard, open for as long as this exists.
struct Clipboard;

impl Clipboard {
    const TEXT: u32 = 13; // UTF-16.

    /// Another program may be using it for a moment.
    fn open() -> Option<Self> {
        (0..10).find_map(|_| {
            let open = unsafe { OpenClipboard(0) } != 0;
            if !open {
                thread::sleep(Duration::from_millis(5));
            }
            open.then_some(Self)
        })
    }
}

impl Drop for Clipboard {
    fn drop(&mut self) {
        unsafe { CloseClipboard() };
    }
}

/// The text that the PC has copied.
pub fn copied() -> Option<String> {
    let _open = Clipboard::open()?;
    unsafe {
        let data = GetClipboardData(Clipboard::TEXT);
        let text = GlobalLock(data).cast::<u16>();
        if text.is_null() {
            return None;
        }
        let room = GlobalSize(data) / 2;
        let length = (0..room).find(|&at| *text.add(at) == 0).unwrap_or(room);
        let copy = String::from_utf16_lossy(std::slice::from_raw_parts(text, length));
        GlobalUnlock(data);
        Some(copy)
    }
}

pub fn copy(text: &str) {
    let text = wide(text);
    let Some(_open) = Clipboard::open() else { return };
    unsafe {
        EmptyClipboard();
        let data = GlobalAlloc(2, text.len() * 2); // Movable, as the clipboard wants it.
        let room = GlobalLock(data).cast::<u16>();
        if room.is_null() {
            return;
        }
        room.copy_from_nonoverlapping(text.as_ptr(), text.len());
        GlobalUnlock(data);
        if SetClipboardData(Clipboard::TEXT, data) == 0 {
            GlobalFree(data);
        }
    }
}

const HEADER: usize = 64;
const MAGIC: u32 = 0x5650_4846;

/// The picture in shared memory. The mod reads it from there.
pub struct Screen {
    _mapping: Handle,
    mutex: Handle,
    ready: Handle,
    view: *mut u8,
    sequence: u32,
}

impl Screen {
    pub fn new(_: &Game) -> io::Result<Self> {
        Self::create()
    }

    fn create() -> io::Result<Self> {
        unsafe {
            let mapping = CreateFileMappingW(-1, ptr::null(), 4, 0, (HEADER + SIZE) as u32, name("Local\\FruitBridge_FB_v3").as_ptr());
            let taken = GetLastError() == 183;
            let mapping = Handle::new(mapping)?;
            if taken {
                return Err(io::Error::new(io::ErrorKind::AlreadyExists, "Another receiver has the screen"));
            }
            let mutex = Handle::new(CreateMutexW(ptr::null(), 0, name("Local\\FruitBridge_FB_Mutex").as_ptr()))?;
            let ready = Handle::new(CreateEventW(ptr::null(), 0, 0, name("Local\\FruitBridge_FB_Ready").as_ptr()))?;
            let view = MapViewOfFile(mapping.0, 2, 0, 0, HEADER + SIZE).cast::<u8>();
            if view.is_null() {
                return Err(io::Error::last_os_error());
            }
            Ok(Self { _mapping: mapping, mutex, ready, view, sequence: 0 })
        }
    }

    /// False: the mod is reading the previous one. Try again soon.
    pub fn publish(&mut self, rgba: &[u8]) -> io::Result<bool> {
        assert_eq!(rgba.len(), SIZE);
        if !matches!(unsafe { WaitForSingleObject(self.mutex.0, 5) }, 0 | 0x80) {
            return Ok(false);
        }
        self.sequence = self.sequence.wrapping_add(1).max(1);
        unsafe {
            ptr::copy_nonoverlapping(rgba.as_ptr(), self.view.add(HEADER), SIZE);
            self.view.cast::<[u32; 5]>().write([MAGIC, WIDTH as u32, HEIGHT as u32, self.sequence, TURN.load(Ordering::Relaxed).into()]);
            ReleaseMutex(self.mutex.0);
            SetEvent(self.ready.0);
        }
        Ok(true)
    }
}

impl Drop for Screen {
    fn drop(&mut self) {
        unsafe {
            // The mod may hold the memory a little longer: leave no old picture.
            if matches!(WaitForSingleObject(self.mutex.0, 20), 0 | 0x80) {
                ptr::write_bytes(self.view, 0, HEADER);
                ReleaseMutex(self.mutex.0);
            }
            UnmapViewOfFile(self.view.cast());
        }
    }
}

#[repr(C)]
#[derive(Default)]
struct Overlapped {
    internal: [usize; 2],
    offset: [u32; 2],
    event: isize,
}

/// Touches and keys from the mod.
pub struct Inbox {
    pipe: Handle,
    arrived: Handle,
    closing: Arc<Handle>,
    connected: bool,
    bytes: [u8; 1024],
    start: usize,
    end: usize,
}

/// Ends the wait of its inbox.
pub struct Closer(Arc<Handle>);

impl Drop for Closer {
    fn drop(&mut self) {
        unsafe { SetEvent(self.0.0) };
    }
}

impl Inbox {
    pub fn new(_: &Game) -> io::Result<(Self, Closer)> {
        Self::create()
    }

    fn create() -> io::Result<(Self, Closer)> {
        // Inbound, overlapped, the only one with this name, and only for this PC.
        let pipe = unsafe {
            CreateNamedPipeW(name(r"\\.\pipe\FruitBridge_Input_v1").as_ptr(), 1 | 0x4000_0000 | 0x0008_0000, 8, 1, 0, 4096, 0, ptr::null())
        };
        let closing = Arc::new(Handle::event()?);
        let inbox = Self {
            pipe: Handle::new(pipe)?,
            arrived: Handle::event()?,
            closing: Arc::clone(&closing),
            connected: false,
            bytes: [0; 1024],
            start: 0,
            end: 0,
        };
        Ok((inbox, Closer(closing)))
    }

    /// Sleeps until something happens: no polling.
    pub fn next(&mut self) -> io::Result<Wait> {
        loop {
            if self.end - self.start >= 16 {
                let word = |at: usize| i32::from_le_bytes(self.bytes[self.start + at..][..4].try_into().unwrap());
                let packet = Packet { kind: word(0) as u32, x: word(4), y: word(8) };
                self.start += 16;
                return Ok(Wait::Packet(packet));
            }
            self.bytes.copy_within(self.start..self.end, 0);
            (self.start, self.end) = (0, self.end - self.start);
            let result = if self.connected { self.read() } else { self.connect() };
            match result {
                Ok(Some(count)) => {
                    self.end += count;
                    self.connected = true;
                }
                Ok(None) => return Ok(Wait::Closed),
                // The game let go of it, or ended.
                Err(error) if matches!(error.raw_os_error(), Some(109 | 232 | 233)) => {
                    unsafe { DisconnectNamedPipe(self.pipe.0) };
                    (self.start, self.end) = (0, 0);
                    if std::mem::replace(&mut self.connected, false) {
                        return Ok(Wait::Left);
                    }
                }
                Err(error) => return Err(error),
            }
        }
    }

    fn connect(&mut self) -> io::Result<Option<usize>> {
        let mut over = Overlapped { event: self.arrived.0, ..Default::default() };
        let done = unsafe { ConnectNamedPipe(self.pipe.0, &mut over) };
        self.finish(done, &mut over)
    }

    fn read(&mut self) -> io::Result<Option<usize>> {
        let mut over = Overlapped { event: self.arrived.0, ..Default::default() };
        let room = &mut self.bytes[self.end..];
        let done = unsafe { ReadFile(self.pipe.0, room.as_mut_ptr(), room.len() as u32, ptr::null_mut(), &mut over) };
        self.finish(done, &mut over)
    }

    /// The bytes that arrived, or None when it is being closed. Windows is always
    /// done with `over` and the buffer when this returns.
    fn finish(&self, done: i32, over: &mut Overlapped) -> io::Result<Option<usize>> {
        let mut closed = false;
        if done == 0 {
            match unsafe { GetLastError() } {
                535 => return Ok(Some(0)), // The mod was faster and is already there.
                997 => {
                    closed = unsafe { WaitForMultipleObjects(2, [self.closing.0, self.arrived.0].as_ptr(), 0, FOREVER) } == 0;
                    if closed {
                        unsafe { CancelIoEx(self.pipe.0, over) };
                    }
                }
                error => return Err(io::Error::from_raw_os_error(error as i32)),
            }
        }
        let mut count = 0;
        let done = unsafe { GetOverlappedResult(self.pipe.0, over, &mut count, 1) };
        if closed {
            return Ok(None);
        }
        if done == 0 { Err(io::Error::last_os_error()) } else { Ok(Some(count as usize)) }
    }
}

/// A helper program without a window.
pub fn quiet(command: &mut Command) -> &mut Command {
    command.creation_flags(0x0800_0000)
}

/// A program and everything it starts. None of it outlives this program.
pub struct Family {
    pub child: Child,
    job: Handle,
}

impl Family {
    pub fn start(command: &mut Command) -> io::Result<Self> {
        let job = Handle::new(unsafe { CreateJobObjectW(ptr::null(), ptr::null()) })?;
        let mut limits = [0u64; 18]; // JOBOBJECT_EXTENDED_LIMIT_INFORMATION
        limits[2] = 0x2000; // Kill on close.
        if unsafe { SetInformationJobObject(job.0, 9, limits.as_ptr().cast(), 144) } == 0 {
            return Err(io::Error::last_os_error());
        }
        // Below normal priority: the game goes first.
        let mut child = command.creation_flags(0x0800_0000 | 0x0000_4000).spawn()?;
        if unsafe { AssignProcessToJobObject(job.0, child.as_raw_handle() as isize) } == 0 {
            let error = io::Error::last_os_error();
            let _ = child.kill();
            return Err(error);
        }
        Ok(Self { child, job })
    }

    pub fn has(&self, pid: u32) -> bool {
        let Ok(process) = Handle::new(unsafe { OpenProcess(0x1000, 0, pid) }) else { return false };
        let mut ours = 0;
        unsafe { IsProcessInJob(process.0, self.job.0, &mut ours) != 0 && ours != 0 }
    }
}

/// Where running emulators describe themselves.
pub fn running_emulators() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("Temp/avd/running"))
}

/// One Android at a time. The previous one may still be powering off.
pub struct Only(#[allow(dead_code)] Handle);

impl Only {
    pub fn wait() -> io::Result<Self> {
        let single = Handle::new(unsafe { CreateMutexW(ptr::null(), 0, wide("Local\\FruitBridge_Virtual").as_ptr()) })?;
        while !matches!(unsafe { WaitForSingleObject(single.0, 100) }, 0 | 0x80) {
            if crate::stopping() {
                return Err(io::Error::other("The game ended first"));
            }
        }
        Ok(Self(single))
    }
}

#[repr(C, packed)]
struct Format {
    tag: u16,
    channels: u16,
    rate: u32,
    bytes_per_second: u32,
    block: u16,
    bits: u16,
    extra: u16,
}

#[repr(C)]
struct Header {
    data: *mut u8,
    length: u32,
    recorded: u32,
    user: usize,
    flags: u32,
    loops: u32,
    next: *mut c_void,
    reserved: usize,
}

const HEADER_SIZE: u32 = size_of::<Header>() as u32;

#[link(name = "winmm")]
unsafe extern "system" {
    fn waveInGetNumDevs() -> u32;
    fn waveInGetDevCapsW(which: usize, caps: *mut Caps, size: u32) -> u32;
    fn waveInMessage(device: isize, message: u32, first: usize, second: usize) -> u32;
    fn waveOutOpen(out: *mut isize, device: u32, format: *const Format, callback: usize, user: usize, flags: u32) -> u32;
    fn waveInOpen(device: *mut isize, which: u32, format: *const Format, callback: isize, user: usize, flags: u32) -> u32;
    fn waveInPrepareHeader(device: isize, header: *mut Header, size: u32) -> u32;
    fn waveInUnprepareHeader(device: isize, header: *mut Header, size: u32) -> u32;
    fn waveInAddBuffer(device: isize, header: *mut Header, size: u32) -> u32;
    fn waveInGetID(device: isize, which: *mut u32) -> u32;
    fn waveInStart(device: isize) -> u32;
    fn waveInReset(device: isize) -> u32;
    fn waveInClose(device: isize) -> u32;
    fn waveOutPrepareHeader(out: isize, header: *mut Header, size: u32) -> u32;
    fn waveOutUnprepareHeader(out: isize, header: *mut Header, size: u32) -> u32;
    fn waveOutWrite(out: isize, header: *mut Header, size: u32) -> u32;
    fn waveOutReset(out: isize) -> u32;
    fn waveOutClose(out: isize) -> u32;
}

/// WAVEINCAPSW.
#[repr(C, packed)]
struct Caps {
    ids: [u16; 2],
    version: u32,
    name: [u16; 32],
    formats: u32,
    channels: [u16; 2],
}

/// Windows' own name for an input, which stays the same when others come and go.
/// Takes its place in the list. An open one does not tell its name.
fn endpoint(device: isize) -> Option<String> {
    let (mut size, mut name) = (0u32, [0u16; 200]);
    unsafe {
        if waveInMessage(device, 0x812, &raw mut size as usize, 0) != 0 || !(4..=400).contains(&size) {
            return None;
        }
        if waveInMessage(device, 0x811, name.as_mut_ptr() as usize, size as usize) != 0 {
            return None;
        }
    }
    Some(String::from_utf16_lossy(name.split(|&c| c == 0).next()?)).filter(|name| !name.is_empty())
}

#[link(name = "advapi32")]
unsafe extern "system" {
    fn RegGetValueW(key: isize, path: *const u16, name: *const u16, flags: u32, kind: *mut u32, data: *mut u16, size: *mut u32) -> i32;
}

/// The whole name of an input as the sound settings show it: `waveIn` cuts it after 31 letters.
fn full_name(endpoint: &str) -> Option<String> {
    let path = format!(r"SOFTWARE\Microsoft\Windows\CurrentVersion\MMDevices\Audio\Capture\{}\Properties", endpoint.rsplit_once('.')?.1);
    let read = |name: &str| {
        let (mut text, mut size) = ([0u16; 200], 400);
        // HKEY_LOCAL_MACHINE, only texts.
        let result = unsafe { RegGetValueW(0x8000_0002u32 as i32 as isize, wide(&path).as_ptr(), wide(name).as_ptr(), 2, ptr::null_mut(), text.as_mut_ptr(), &mut size) };
        (result == 0).then(|| String::from_utf16_lossy(text.split(|&c| c == 0).next().unwrap_or(&[])))
    };
    Some(format!("{} ({})", read("{a45c254e-df1c-4efd-8020-67d146a850e0},2")?, read("{b3f8fa53-0004-438e-9003-51a46e139bfc},6")?))
}

/// The PC's microphones: the name to open one, and the one to show. Opens none.
pub fn microphones() -> io::Result<Vec<(String, String)>> {
    let one = |which: usize| {
        let mut caps = Caps { ids: [0; 2], version: 0, name: [0; 32], formats: 0, channels: [0; 2] };
        if unsafe { waveInGetDevCapsW(which, &mut caps, size_of::<Caps>() as u32) } != 0 {
            return None;
        }
        let text = caps.name;
        let text = String::from_utf16_lossy(text.split(|&c| c == 0).next()?);
        let name = endpoint(which as isize)?;
        let text = full_name(&name).unwrap_or(text);
        Some((name, text.replace(['\t', '\r', '\n'], " ")))
    };
    Ok((0..unsafe { waveInGetNumDevs() } as usize).filter_map(one).collect())
}

fn check(code: u32) -> io::Result<()> {
    if code == 0 { Ok(()) } else { Err(io::Error::other(format!("audio output error {code}"))) }
}

/// The PC's usual output. The buffers stay at their address until Windows has
/// finished with them.
pub struct Speaker {
    device: isize,
    queue: Vec<(Box<Header>, Vec<u8>)>,
}

// Only one thread has it at a time, and its buffers belong to it.
unsafe impl Send for Speaker {}

impl Speaker {
    pub fn open() -> io::Result<Self> {
        let rate = sound::RATE;
        let format = Format { tag: 1, channels: 2, rate, bytes_per_second: rate * 4, block: 4, bits: 16, extra: 0 };
        let mut device = 0;
        // The default device, also after the user chooses another one.
        check(unsafe { waveOutOpen(&mut device, u32::MAX, &format, 0, 0, 0) })?;
        Ok(Self { device, queue: Vec::new() })
    }

    /// Bytes that are not played yet.
    pub fn waiting(&mut self) -> usize {
        let device = self.device;
        self.queue.retain_mut(|(header, _)| {
            let done = unsafe { (&raw const header.flags).read_volatile() } & 1 != 0;
            if done {
                unsafe { waveOutUnprepareHeader(device, &mut **header, HEADER_SIZE) };
            }
            !done
        });
        self.queue.iter().map(|(_, sound)| sound.len()).sum()
    }

    pub fn write(&mut self, mut sound: Vec<u8>) -> io::Result<()> {
        // The mod turns a car's radio off for Android: it is told again and again.
        static TOLD: Mutex<Option<Instant>> = Mutex::new(None);
        if sound.chunks_exact(8).any(|frame| i16::from_le_bytes([frame[0], frame[1]]).unsigned_abs() >= 64) {
            let mut told = TOLD.lock().unwrap();
            if told.is_none_or(|at| at.elapsed() > Duration::from_millis(200)) {
                *told = Some(Instant::now());
                tell(PID.load(Ordering::Relaxed), &[2]);
            }
        }
        let mut header = Box::new(Header {
            data: sound.as_mut_ptr(),
            length: sound.len() as u32,
            recorded: 0,
            user: 0,
            flags: 0,
            loops: 0,
            next: ptr::null_mut(),
            reserved: 0,
        });
        check(unsafe { waveOutPrepareHeader(self.device, &mut *header, HEADER_SIZE) })?;
        let written = check(unsafe { waveOutWrite(self.device, &mut *header, HEADER_SIZE) });
        if written.is_ok() {
            self.queue.push((header, sound));
        } else {
            unsafe { waveOutUnprepareHeader(self.device, &mut *header, HEADER_SIZE) };
        }
        written
    }
}

impl Drop for Speaker {
    fn drop(&mut self) {
        unsafe {
            waveOutReset(self.device);
            for (header, _) in &mut self.queue {
                waveOutUnprepareHeader(self.device, &mut **header, HEADER_SIZE);
            }
            waveOutClose(self.device);
        }
    }
}

/// The picked microphone, or the PC's usual one, 16 bit mono.
pub struct Recorder {
    device: isize,
    picked: Option<String>,
    arrived: Handle,
    /// Filled in turn. They stay at their address until it is closed.
    buffers: Vec<(Box<Header>, Vec<u8>)>,
    next: usize,
}

impl Recorder {
    const PIECE: usize = mic::RATE as usize * 2 / 50; // 20 ms.

    pub fn open() -> io::Result<Self> {
        Self::choose(super::picked())
    }

    fn choose(picked: Option<String>) -> io::Result<Self> {
        let gone = || io::Error::other("The picked microphone is not connected");
        // Never another one instead, unasked.
        let which = match &picked {
            Some(name) => (0..unsafe { waveInGetNumDevs() }).find(|&at| endpoint(at as isize).as_ref() == Some(name)).ok_or_else(gone)?,
            None => u32::MAX,
        };
        let rate = mic::RATE;
        let format = Format { tag: 1, channels: 1, rate, bytes_per_second: rate * 2, block: 2, bits: 16, extra: 0 };
        let arrived = Handle::new(unsafe { CreateEventW(ptr::null(), 0, 0, ptr::null()) })?;
        let mut device = 0;
        check(unsafe { waveInOpen(&mut device, which, &format, arrived.0, 0, 0x5_0000) })
            .map_err(|_| io::Error::other("No microphone, or Windows does not allow its use"))?;
        let mut recorder = Self { device, picked, arrived, buffers: Vec::new(), next: 0 };
        // The list may have changed since. Nothing is recorded before `waveInStart`.
        let mut open = u32::MAX;
        if recorder.picked.is_some() && (unsafe { waveInGetID(device, &mut open) } != 0 || endpoint(open as isize) != recorder.picked) {
            return Err(gone());
        }
        for _ in 0..10 {
            let mut sound = vec![0u8; Self::PIECE];
            let (data, length) = (sound.as_mut_ptr(), sound.len() as u32);
            let header = Header { data, length, recorded: 0, user: 0, flags: 0, loops: 0, next: ptr::null_mut(), reserved: 0 };
            recorder.buffers.push((Box::new(header), sound));
            let header = &mut *recorder.buffers.last_mut().unwrap().0;
            check(unsafe { waveInPrepareHeader(device, header, HEADER_SIZE) })?;
            check(unsafe { waveInAddBuffer(device, header, HEADER_SIZE) })?;
        }
        check(unsafe { waveInStart(device) })?;
        Ok(recorder)
    }

    /// The next 20 ms. Empty: nothing came for a while.
    pub fn read(&mut self) -> io::Result<Vec<u8>> {
        let (header, sound) = &mut self.buffers[self.next];
        for wait in [300, 0] {
            if unsafe { (&raw const header.flags).read_volatile() } & 1 != 0 {
                let copy = sound[..(header.recorded as usize).min(Self::PIECE)].to_vec();
                check(unsafe { waveInAddBuffer(self.device, &mut **header, HEADER_SIZE) })?;
                self.next = (self.next + 1) % self.buffers.len();
                return Ok(copy);
            }
            unsafe { WaitForSingleObject(self.arrived.0, wait) };
        }
        if self.picked.as_ref().is_some_and(|name| !microphones().is_ok_and(|all| all.iter().any(|(other, _)| other == name))) {
            return Err(io::Error::other("The microphone went away"));
        }
        Ok(Vec::new())
    }
}

impl Drop for Recorder {
    fn drop(&mut self) {
        unsafe {
            waveInReset(self.device);
            for (header, _) in &mut self.buffers {
                waveInUnprepareHeader(self.device, &mut **header, HEADER_SIZE);
            }
            waveInClose(self.device);
        }
    }
}

#[test]
fn a_missing_microphone_never_becomes_another() {
    // Opens none: this name belongs to no device.
    let error = Recorder::choose(Some("{0.0.1.00000000}.{fruitbridge}".into())).err().unwrap();
    assert!(error.to_string().contains("not connected"));
    let all = microphones().unwrap();
    let mut names: Vec<_> = all.iter().map(|(name, _)| name).collect();
    names.sort();
    names.dedup();
    assert!(names.len() == all.len() && all.iter().all(|(name, text)| !name.is_empty() && !text.contains('\t')));
}

#[test]
fn the_end_is_noticed_and_not_before() {
    for which in 0..2 {
        let ours = Handle::new(unsafe { CreateEventW(ptr::null(), 1, 0, name("Local\\FruitBridge_Ends").as_ptr()) }).unwrap();
        let again = Handle::new(unsafe { OpenEventW(SYNCHRONIZE, 0, name("Local\\FruitBridge_Ends").as_ptr()) }).unwrap();
        let mut handles = [again, Handle::event().unwrap()];
        handles.rotate_left(which);
        let (tell, told) = std::sync::mpsc::channel();
        when_any(handles, move || tell.send(()).unwrap());
        assert!(told.recv_timeout(Duration::from_millis(100)).is_err());
        unsafe { SetEvent(ours.0) };
        told.recv_timeout(Duration::from_secs(2)).unwrap();
    }
}

#[test]
fn one_writer_and_no_old_picture() {
    let mut screen = Screen::create().unwrap();
    assert!(Screen::create().is_err());
    let picture = vec![42; SIZE];
    let head = screen.view.cast::<[u32; 4]>();
    assert!(screen.publish(&picture).unwrap() && screen.publish(&picture).unwrap());
    assert_eq!(unsafe { *head }, [MAGIC, WIDTH as u32, HEIGHT as u32, 2]);
    drop(screen);
    assert!(Screen::create().is_ok());
}

#[test]
fn packets_arrive_whole_and_the_wait_ends() {
    use std::io::Write;
    let (mut inbox, closer) = Inbox::create().unwrap();
    let path = String::from_utf16(&name(r"\\.\pipe\FruitBridge_Input_v1")).unwrap();
    let path = path.trim_end_matches('\0').to_string();
    let mod_side = thread::spawn(move || {
        for _ in 0..2 {
            let mut pipe = loop {
                match std::fs::OpenOptions::new().write(true).open(&path) {
                    Ok(pipe) => break pipe,
                    Err(_) => thread::sleep(Duration::from_millis(5)),
                }
            };
            let mut bytes: Vec<u8> = [2i32, 3, 4, 0, 12, 30, 0, 0].iter().flat_map(|v| v.to_le_bytes()).collect();
            bytes.extend([9; 5]); // Cut off: never a packet.
            pipe.write_all(&bytes[..10]).unwrap();
            thread::sleep(Duration::from_millis(20));
            pipe.write_all(&bytes[10..]).unwrap();
        }
    });
    for _ in 0..2 {
        assert!(matches!(inbox.next().unwrap(), Wait::Packet(Packet { kind: 2, x: 3, y: 4 })));
        assert!(matches!(inbox.next().unwrap(), Wait::Packet(Packet { kind: 12, x: 30, y: 0 })));
        assert!(matches!(inbox.next().unwrap(), Wait::Left));
    }
    mod_side.join().unwrap();
    let waiting = thread::spawn(move || matches!(inbox.next().unwrap(), Wait::Closed));
    thread::sleep(Duration::from_millis(30));
    drop(closer);
    assert!(waiting.join().unwrap());
}

/// The package brings the tools next to the program.
pub fn home() -> io::Result<PathBuf> {
    let program = std::env::current_exe()?;
    program.parent().map(PathBuf::from).ok_or_else(|| io::Error::other("No program folder"))
}

/// Nothing in the environment is only for the game.
pub fn unwanted() -> Vec<std::ffi::OsString> {
    Vec::new()
}

/// From FruitBridge.ini, next to the program.
pub fn setting(name: &str) -> Option<String> {
    let text = std::fs::read_to_string(home().ok()?.join("FruitBridge.ini")).ok()?;
    let line = text.lines().filter_map(|line| line.split_once('=')).find(|(key, _)| key.trim().eq_ignore_ascii_case(name))?;
    Some(line.1.trim().to_string())
}
