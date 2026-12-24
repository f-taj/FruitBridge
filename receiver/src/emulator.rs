//! Virtual Android: our own Android Emulator, started for the game and powered
//! off after it. Everything goes through the emulator's authenticated local
//! port. ADB is not used, because a second ADB server could take the phone
//! that the user has connected with USB.
use std::fs;
use std::io;
use std::net::{Ipv4Addr, TcpStream};
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use crate::grpc::{self, Client, Subscription};
use crate::input::{Android, Button, Input, Touch};
use crate::os::{self, Family, Game};
use crate::pad::Pad;
use crate::pictures::{self, HEIGHT, Newest, WIDTH};
use crate::{pause, sound, stopping};

const NAME: &str = "FruitBridge";
const PORT: u16 = 5584;
const GRPC_PORT: u16 = 8566;
const IMAGE: &str = "system-images/android-36/google_apis_playstore/x86_64/";

fn picture_request() -> Vec<u8> {
    let mut format = Vec::new();
    grpc::number(&mut format, 1, 1); // RGBA.
    grpc::number(&mut format, 3, WIDTH as u64);
    grpc::number(&mut format, 4, HEIGHT as u64);
    format
}

/// The emulator sends a picture whenever Android draws one, and none while
/// nothing changes. It can also write to a shared file, but 37.3.10 for Windows
/// then keeps handing over the first picture.
fn pictures(token: &str, newest: &Newest) -> Subscription {
    let newest = newest.clone();
    Subscription::start(GRPC_PORT, token.into(), "streamScreenshot", picture_request(), move |picture| {
        newest.put(picture);
    })
}

fn key_event(key: &str) -> Vec<u8> {
    let mut event = Vec::new();
    grpc::number(&mut event, 2, 2); // Down and up.
    grpc::bytes(&mut event, 4, key.as_bytes());
    event
}

/// Touches and keys, on a connection of their own.
struct Control(Client, Pad);

impl Control {
    /// One lost touch is no reason to power Android off.
    fn send(&mut self, method: &str, message: &[u8]) -> io::Result<()> {
        if let Err(error) = self.0.call(method, message) {
            println!("[Input] {error}");
        }
        Ok(())
    }
}

impl Android for Control {
    fn size(&self) -> (i32, i32) {
        (WIDTH as i32, HEIGHT as i32)
    }

    fn touch(&mut self, touch: Touch, x: i32, y: i32) -> io::Result<()> {
        let mut finger = Vec::new();
        grpc::number(&mut finger, 1, x as u64);
        grpc::number(&mut finger, 2, y as u64);
        grpc::number(&mut finger, 4, if touch == Touch::Up { 0 } else { 1024 });
        let mut event = Vec::new();
        grpc::bytes(&mut event, 1, &finger);
        self.send("sendTouch", &event)
    }

    /// On Android's own keyboard, so Android shows its volume bar and picks the
    /// right volume, also during calls.
    fn press(&mut self, button: Button) -> io::Result<()> {
        self.send("sendKey", &key_event(match button {
            Button::Home => "GoHome",
            Button::Back => "GoBack",
            Button::VolumeUp => "AudioVolumeUp",
            Button::VolumeDown => "AudioVolumeDown",
            Button::PlayPause => "MediaPlayPause",
            Button::Next => "MediaTrackNext",
            Button::Previous => "MediaTrackPrevious",
        }))
    }

    fn key(&mut self, code: u32, down: bool) -> io::Result<()> {
        let mut event = Vec::new();
        grpc::number(&mut event, 1, 1); // Linux input codes.
        grpc::number(&mut event, 2, u64::from(!down));
        grpc::number(&mut event, 3, code.into());
        self.send("sendKey", &event)
    }

    fn pad(&mut self, change: Option<(usize, i32)>) {
        self.1.change(change);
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

struct Emulator(Family);

impl Emulator {
    fn start(sdk: &Path, home: &Path) -> io::Result<Self> {
        prepare(home)?;
        // The log of the last run is kept, in case it ended badly.
        let _ = fs::rename(home.join("emulator.log"), home.join("emulator.previous.log"));
        let log = fs::File::create(home.join("emulator.log"))?;
        let mut command = Command::new(sdk.join(os::EMULATOR));
        command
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
            // The emulator starts an ADB server of its own.
            .envs(os::PRIVATE_ADB)
            .stdin(Stdio::null())
            .stdout(log.try_clone()?)
            .stderr(log);
        // Whatever happens to this program, the emulator never outlives it.
        Family::start(&mut command).map(Self)
    }

    fn running(&mut self) -> bool {
        matches!(self.0.child.try_wait(), Ok(None))
    }

    /// The access token that our own emulator writes when its port is ready.
    fn token(&self) -> Option<String> {
        for entry in fs::read_dir(os::running_emulators()?).ok()?.flatten() {
            let name = entry.file_name().into_string().unwrap_or_default();
            let Some(pid) = name.strip_prefix("pid_").and_then(|n| n.strip_suffix(".ini")?.parse().ok()) else {
                continue;
            };
            if !self.0.has(pid) {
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
        while !stopping() {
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
        let _ = self.0.child.kill();
        let _ = self.0.child.wait();
    }
}

fn free(port: u16) -> bool {
    TcpStream::connect_timeout(&(Ipv4Addr::LOCALHOST, port).into(), Duration::from_millis(200)).is_err()
}

/// Runs Virtual Android until the game ends or the user picks another mode.
pub fn run(game: &Game, sdk: &Path, home: &Path) -> io::Result<()> {
    for file in [os::EMULATOR.to_string(), format!("{IMAGE}system.img")] {
        fs::metadata(sdk.join(file))?;
    }
    let _only = os::Only::wait()?;
    if ![PORT, PORT + 1, GRPC_PORT].into_iter().all(free) {
        return Err(io::Error::other("Another emulator is using our ports"));
    }
    println!("[Virtual] Starting Android...");
    let mut emulator = Emulator::start(sdk, home)?;
    let result = emulator.boot().and_then(|token| token.map_or(Ok(()), |token| stream(game, &mut emulator, sdk, &token)));
    if let Err(error) = &result {
        println!("[Virtual] Error: {error}");
    }
    emulator.stop();
    result
}

fn stream(game: &Game, emulator: &mut Emulator, sdk: &Path, token: &str) -> io::Result<()> {
    let mut screen = pictures::screen(game)?;
    // The one the emulator starts: two versions of ADB end each other's server.
    let adb = sdk.join(format!("platform-tools/adb{}", std::env::consts::EXE_SUFFIX));
    let input = Input::start(game, Control(Client::connect(GRPC_PORT, token)?, Pad::new(adb)))?;
    let _sound = sound::start(GRPC_PORT, token.into());
    let mut client = Client::connect(GRPC_PORT, token)?;
    let newest = Newest::default();
    let mut source = None;
    pictures::show(game, &mut screen, &newest, |message| grpc::find_bytes(message, 4), |visible| {
        if !emulator.running() {
            return Err(io::Error::other("The emulator stopped. See emulator.log"));
        }
        // Android goes on running with the phone put away, but costs no pictures.
        if !visible {
            source = None;
            newest.clear();
        } else if source.is_none() {
            if let Err(error) = client.call("sendKey", &key_event("WakeUp")) {
                println!("[Virtual] Wake up: {error}");
            }
            source = Some(pictures(token, &newest));
        }
        Ok(input.working())
    })
}
