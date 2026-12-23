//! Virtual Android: our own Android Emulator, started for the game and powered
//! off after it. Everything goes through the emulator's authenticated local
//! port. ADB is not used, because a second ADB server could take the phone
//! that the user has connected with USB.
use std::ffi::c_void;
use std::fs;
use std::io;
use std::os::windows::io::AsRawHandle;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::ptr;
use std::sync::{Arc, Condvar, Mutex};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use crate::framebuffer::{FRAME_SIZE, Framebuffer, HEIGHT, WIDTH};
use crate::grpc::{self, Client, Subscription};
use crate::{STOP, control, ipc, sound, transport};

const NAME: &str = "FruitBridge";
const PORT: u16 = 5584;
const GRPC_PORT: u16 = 8566;
const IMAGE: &str = "system-images/android-36/google_apis_playstore/x86_64/";

#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateJobObjectW(attributes: *const c_void, name: *const u16) -> isize;
    fn SetInformationJobObject(job: isize, class: i32, info: *const c_void, length: u32) -> i32;
    fn AssignProcessToJobObject(job: isize, process: isize) -> i32;
    fn IsProcessInJob(process: isize, job: isize, result: *mut i32) -> i32;
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> isize;
    fn OpenEventW(access: u32, inherit: i32, name: *const u16) -> isize;
    fn CreateMutexW(attributes: *const c_void, owner: i32, name: *const u16) -> isize;
    fn WaitForSingleObject(handle: isize, ms: u32) -> u32;
    fn CloseHandle(handle: isize) -> i32;
}

struct Handle(isize);

impl Handle {
    fn new(raw: isize) -> io::Result<Self> {
        if raw == 0 { Err(io::Error::last_os_error()) } else { Ok(Self(raw)) }
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.0) };
    }
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

/// Waits without missing the end of the game.
fn pause(time: Duration) {
    let end = Instant::now() + time;
    while !STOP.load(Ordering::Acquire) && Instant::now() < end {
        thread::sleep(Duration::from_millis(50).min(end.saturating_duration_since(Instant::now())));
    }
}

fn picture_request() -> Vec<u8> {
    let mut format = Vec::new();
    grpc::number(&mut format, 1, 1); // RGBA.
    grpc::number(&mut format, 3, WIDTH as u64);
    grpc::number(&mut format, 4, HEIGHT as u64);
    format
}

/// The newest picture that the emulator sent.
type Newest = Arc<(Mutex<Option<Vec<u8>>>, Condvar)>;

/// The emulator sends a picture whenever Android draws one, and none while
/// nothing changes. It can also write to a shared file, but 37.3.10 for Windows
/// then keeps handing over the first picture.
fn pictures(token: &str, newest: &Newest) -> Subscription {
    let newest = Arc::clone(newest);
    Subscription::start(GRPC_PORT, token.into(), "streamScreenshot", picture_request(), move |picture| {
        *newest.0.lock().unwrap() = Some(picture);
        newest.1.notify_one();
    })
}

/// Turns a picture into BGRA. False: Android's screen was off.
fn unpack(picture: &[u8], bgra: &mut [u8]) -> bool {
    let Some(rgba) = grpc::find_bytes(picture, 4).filter(|rgba| rgba.len() == bgra.len()) else { return false };
    for (to, from) in bgra.chunks_exact_mut(4).zip(rgba.chunks_exact(4)) {
        to.copy_from_slice(&[from[2], from[1], from[0], 255]);
    }
    true
}

fn key_event(key: &str) -> Vec<u8> {
    let mut event = Vec::new();
    grpc::number(&mut event, 2, 2); // Down and up.
    grpc::bytes(&mut event, 4, key.as_bytes());
    event
}

/// Touches and keys, on a connection of their own.
struct Input(Client);

impl Input {
    /// One lost touch is no reason to power Android off.
    fn send(&mut self, method: &str, message: &[u8]) -> io::Result<()> {
        if let Err(error) = self.0.call(method, message) {
            println!("[Input] {error}");
        }
        Ok(())
    }
}

impl ipc::Input for Input {
    fn touch(&mut self, action: u8, x: i32, y: i32, _: u16, _: u16) -> io::Result<()> {
        let mut touch = Vec::new();
        grpc::number(&mut touch, 1, x.max(0) as u64);
        grpc::number(&mut touch, 2, y.max(0) as u64);
        grpc::number(&mut touch, 4, if action == control::ACTION_UP { 0 } else { 1024 });
        let mut event = Vec::new();
        grpc::bytes(&mut event, 1, &touch);
        self.send("sendTouch", &event)
    }

    fn press_key(&mut self, keycode: u32) -> io::Result<()> {
        let key = match keycode {
            3 => "GoHome",
            4 => "GoBack",
            24 => "AudioVolumeUp",
            25 => "AudioVolumeDown",
            85 => "MediaPlayPause",
            87 => "MediaTrackNext",
            88 => "MediaTrackPrevious",
            _ => return Ok(()),
        };
        self.send("sendKey", &key_event(key))
    }

    fn key(&mut self, code: u32, down: bool) -> io::Result<()> {
        let mut event = Vec::new();
        grpc::number(&mut event, 1, 1); // Linux input codes.
        grpc::number(&mut event, 2, u64::from(!down));
        grpc::number(&mut event, 3, code.into());
        self.send("sendKey", &event)
    }
}

/// Writes the settings of our Android. Its data stays in this folder.
/// `hw.keyboard` lets Home, Back, volume and playback keys through. Android still
/// shows its own keyboard for typing. Without `hw.audioInput` the emulator never
/// opens the PC's microphone. It opens no output either: see `sound`.
fn prepare(home: &Path) -> io::Result<()> {
    let devices = home.join("avd");
    let data = devices.join(format!("{NAME}.avd"));
    fs::create_dir_all(&data)?;
    let config = data.join("config.ini");
    let text = format!(
        "AvdId={NAME}\navd.ini.displayname={NAME}\navd.ini.encoding=UTF-8\nPlayStore.enabled=true\n\
         abi.type=x86_64\nhw.cpu.arch=x86_64\nhw.cpu.ncore=4\nhw.ramSize=3072\nvm.heapSize=256\n\
         image.sysdir.1={IMAGE}\ntag.id=google_apis_playstore\ntag.display=Google Play\ntarget=android-36\n\
         hw.lcd.width={WIDTH}\nhw.lcd.height={HEIGHT}\nhw.lcd.density=240\ndisk.dataPartition.size=16G\n\
         hw.gpu.enabled=yes\nhw.gpu.mode=host\nhw.keyboard=yes\nhw.audioInput=no\nhw.audioOutput=yes\nhw.camera.back=none\nhw.camera.front=none\n\
         showDeviceFrame=no\nskin.dynamic=yes\nskin.name={WIDTH}x{HEIGHT}\nskin.path=_no_skin\n\
         fastboot.forceColdBoot=yes\n"
    );
    fs::write(&config, text)?;
    // Both are rewritten every time: updates apply, and the folder can be moved.
    fs::write(
        devices.join(format!("{NAME}.ini")),
        format!("avd.ini.encoding=UTF-8\npath={}\ntarget=android-36\n", data.display()),
    )
}

struct Emulator {
    child: Child,
    job: Handle,
}

impl Emulator {
    fn start(sdk: &Path, home: &Path) -> io::Result<Self> {
        prepare(home)?;
        // Whatever happens to this program, the emulator never outlives it.
        let job = Handle::new(unsafe { CreateJobObjectW(ptr::null(), ptr::null()) })?;
        let mut limits = [0u64; 18]; // JOBOBJECT_EXTENDED_LIMIT_INFORMATION
        limits[2] = 0x2000; // Kill on close.
        if unsafe { SetInformationJobObject(job.0, 9, limits.as_ptr().cast(), 144) } == 0 {
            return Err(io::Error::last_os_error());
        }
        // The log of the last run is kept, in case it ended badly.
        let _ = fs::rename(home.join("emulator.log"), home.join("emulator.previous.log"));
        let log = fs::File::create(home.join("emulator.log"))?;
        let mut child = Command::new(sdk.join("emulator/emulator.exe"))
            .args(["-avd", NAME, "-port", &PORT.to_string(), "-no-window", "-no-audio", "-no-metrics"])
            .args(["-no-snapshot", "-no-boot-anim", "-gpu", "host", "-accel", "on"])
            .args(["-netdelay", "none", "-netspeed", "full"])
            .args(["-grpc", &GRPC_PORT.to_string(), "-grpc-use-token"])
            // Emulator 37.3.10 can lose the order of Android's Vulkan commands.
            .args(["-feature", "-VulkanQueueSubmitWithCommands"])
            .env("ANDROID_HOME", sdk)
            .env("ANDROID_SDK_ROOT", sdk)
            .env("ANDROID_USER_HOME", home)
            .env("ANDROID_EMULATOR_HOME", home)
            .env("ANDROID_AVD_HOME", home.join("avd"))
            // The emulator starts an ADB server of its own. On this port the user's
            // ADB does not meet it, and without USB it cannot take the user's phone.
            .env("ANDROID_ADB_SERVER_PORT", "5039")
            .env("ADB_USB", "0")
            .env("ADB_LIBUSB", "0")
            .env("ADB_MDNS", "0")
            .stdin(Stdio::null())
            .stdout(log.try_clone()?)
            .stderr(log)
            .creation_flags(0x0800_0000 | 0x0000_4000) // No window, below normal priority.
            .spawn()?;
        if unsafe { AssignProcessToJobObject(job.0, child.as_raw_handle() as isize) } == 0 {
            let error = io::Error::last_os_error();
            let _ = child.kill();
            return Err(error);
        }
        Ok(Self { child, job })
    }

    fn running(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }

    /// The access token that our own emulator writes when its port is ready.
    fn token(&self) -> Option<String> {
        let folder = PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("Temp/avd/running");
        for entry in fs::read_dir(folder).ok()?.flatten() {
            let name = entry.file_name().into_string().unwrap_or_default();
            let Some(pid) = name.strip_prefix("pid_").and_then(|n| n.strip_suffix(".ini")?.parse().ok()) else {
                continue;
            };
            let Ok(process) = Handle::new(unsafe { OpenProcess(0x1000, 0, pid) }) else { continue };
            let mut ours = 0;
            if unsafe { IsProcessInJob(process.0, self.job.0, &mut ours) } == 0 || ours == 0 {
                continue;
            }
            let text = fs::read_to_string(entry.path()).ok()?;
            let field = |key: &str| {
                text.lines().find_map(|line| line.split_once('=').filter(|(k, _)| *k == key).map(|(_, v)| v.trim().to_string()))
            };
            if field("grpc.port")? == GRPC_PORT.to_string() {
                return field("grpc.token");
            }
        }
        None
    }

    /// Waits until Android has started. None: the game ended first.
    fn boot(&mut self) -> io::Result<Option<String>> {
        let start = Instant::now();
        while !STOP.load(Ordering::Acquire) {
            if !self.running() {
                return Err(io::Error::other("The emulator stopped. See emulator.log"));
            }
            if start.elapsed() > Duration::from_secs(240) {
                return Err(io::Error::other("Android did not start in time"));
            }
            if let Some(token) = self.token() {
                let status = Client::connect(GRPC_PORT, &token).and_then(|mut c| c.call("getStatus", &[]));
                if status.is_ok_and(|status| grpc::find_number(&status, 3) == Some(1)) {
                    println!("[Virtual] Android started in {:.1} s", start.elapsed().as_secs_f32());
                    return Ok(Some(token));
                }
            }
            pause(Duration::from_millis(300));
        }
        Ok(None)
    }

    /// Powers Android off properly, so its data is saved.
    fn stop(&mut self) {
        let start = Instant::now();
        while self.running() && start.elapsed() < Duration::from_secs(45) {
            // Asked again now and then: Android ignores it while it starts.
            if start.elapsed().as_millis() % 10_000 < 250 {
                if let Some(token) = self.token() {
                    let mut state = Vec::new();
                    grpc::number(&mut state, 1, 5); // Shut down.
                    let asked = Client::connect(GRPC_PORT, &token).and_then(|mut c| c.call("setVmState", &state));
                    if let Err(error) = asked {
                        println!("[Virtual] Power off: {error}");
                    }
                }
            }
            thread::sleep(Duration::from_millis(250));
        }
        let clean = !self.running();
        println!("[Virtual] Android {} after {:.1} s", if clean { "powered off" } else { "ended by force" }, start.elapsed().as_secs_f32());
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn free(port: u16) -> bool {
    std::net::TcpStream::connect_timeout(&([127, 0, 0, 1], port).into(), Duration::from_millis(200)).is_err()
}

/// Runs Virtual Android until the game ends or the user picks another mode.
pub fn run(parent: u32, sdk: &Path, home: &Path) -> io::Result<()> {
    for file in ["emulator/emulator.exe".to_string(), format!("{IMAGE}system.img")] {
        fs::metadata(sdk.join(file))?;
    }
    // This program outlives a game that crashes, to power Android off.
    let game = Handle::new(unsafe { OpenProcess(0x0010_0000, 0, parent) })?;
    thread::spawn(move || {
        unsafe { WaitForSingleObject(game.0, u32::MAX) };
        STOP.store(true, Ordering::Release);
    });
    let visible = Handle::new(unsafe {
        OpenEventW(0x0010_0000, 0, wide(&format!("Local\\FruitBridge_Visible_{parent}")).as_ptr())
    })?;
    // One Android at a time. The previous one may still be powering off.
    let single = Handle::new(unsafe { CreateMutexW(ptr::null(), 0, wide("Local\\FruitBridge_Virtual").as_ptr()) })?;
    while !matches!(unsafe { WaitForSingleObject(single.0, 100) }, 0 | 0x80) {
        if STOP.load(Ordering::Acquire) {
            return Ok(());
        }
    }
    if !free(PORT) || !free(PORT + 1) || !free(GRPC_PORT) {
        return Err(io::Error::other("Another emulator is using our ports"));
    }
    println!("[Virtual] Starting Android...");
    let mut emulator = Emulator::start(sdk, home)?;
    let result = match emulator.boot() {
        Ok(Some(token)) => stream(&mut emulator, &token, &visible),
        Ok(None) => Ok(()),
        Err(error) => Err(error),
    };
    if let Err(error) = &result {
        eprintln!("[Virtual] Error: {error}");
    }
    emulator.stop();
    result
}

fn stream(emulator: &mut Emulator, token: &str, visible: &Handle) -> io::Result<()> {
    // The USB receiver may need a moment to let go of these.
    let until = Instant::now() + Duration::from_secs(5);
    let framebuffer = loop {
        match Framebuffer::new() {
            Err(_) if Instant::now() < until => thread::sleep(Duration::from_millis(100)),
            result => break result?,
        }
    };
    transport::VIDEO_SIZE.store((WIDTH as u32) << 16 | HEIGHT as u32, Ordering::Release);
    let running = Arc::new(AtomicBool::new(true));
    let input = ipc::start(Input(Client::connect(GRPC_PORT, token)?), Arc::clone(&running))?;
    let mut client = Client::connect(GRPC_PORT, token)?;
    let sound = sound::start(GRPC_PORT, token.to_string());
    let newest = Newest::default();
    let mut source = None;
    let (mut pixels, mut shown) = (vec![0u8; FRAME_SIZE], vec![0u8; FRAME_SIZE]);
    let mut sequence = 0u32;
    let mut published = Instant::now();
    let mut waiting = false; // A new picture that the game has not got yet.

    let result = (|| -> io::Result<()> {
        while !STOP.load(Ordering::Acquire) && !input.is_finished() {
            if !emulator.running() {
                return Err(io::Error::other("The emulator stopped. See emulator.log"));
            }
            // Android goes on running with the phone put away, but costs no pictures.
            if unsafe { WaitForSingleObject(visible.0, if source.is_some() { 0 } else { 100 }) } != 0 {
                source = None;
                continue;
            }
            if source.is_none() {
                if let Err(error) = client.call("sendKey", &key_event("WakeUp")) {
                    println!("[Virtual] Wake up: {error}");
                }
                *newest.0.lock().unwrap() = None;
                source = Some(pictures(token, &newest));
            }
            let picture = {
                let slot = newest.0.lock().unwrap();
                newest.1.wait_timeout_while(slot, Duration::from_millis(if waiting { 2 } else { 100 }), |slot| slot.is_none()).unwrap().0.take()
            };
            let changed = picture.is_some_and(|picture| unpack(&picture, &mut pixels)) && pixels != shown;
            if changed {
                std::mem::swap(&mut pixels, &mut shown);
                waiting = true;
            }
            // A still picture is repeated, so the game knows that Android is there.
            if waiting || (sequence > 0 && published.elapsed() >= Duration::from_millis(500)) {
                let next = sequence.wrapping_add(1).max(1);
                if framebuffer.publish(&shown, next) {
                    sequence = next;
                    waiting = false;
                    published = Instant::now();
                    if sequence % 1000 == 0 {
                        println!("[Virtual] {sequence} pictures shown");
                    }
                }
            }
        }
        Ok(())
    })();
    drop(source);
    drop(sound);
    framebuffer.invalidate();
    running.store(false, Ordering::Release);
    let finished = input.join().map_err(|_| io::Error::other("Input worker panicked"))?;
    result.and(finished)
}
