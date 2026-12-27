//! Virtual Android: our own Android Emulator, started for the game and powered
//! off after it. Almost everything goes through the emulator's authenticated
//! local port. Only the controller and the notifications need ADB, on a server
//! apart, because a second one could take the phone connected with USB.
use std::fs;
use std::io;
use std::net::{Ipv4Addr, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use crate::camera::Cameras;
use crate::games;
use crate::grpc::{self, Client, Subscription};
use crate::inner::Inner;
use crate::input::{Android, Answer, Button, Input, Message, Touch};
use crate::mic::Mic;
use crate::turn::{Turn, Watch};
use crate::notes::{self, Desk, Notes};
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
struct Control {
    client: Client,
    pad: Pad,
    mic: Option<Arc<Mic>>,
    turn: Arc<Turn>,
    token: String,
    adb: PathBuf,
    desk: Arc<Desk>,
    /// Counts the calls, so that only the newest is ended.
    calls: Arc<AtomicU32>,
    /// Who called last.
    caller: String,
}

/// The most that fits in one message to the emulator.
const COPIED: usize = 16_000;

/// Android's name for a sender: a real network allows 11 plain characters.
fn sender(name: &str) -> String {
    let name: String = name.chars().filter(|c| c.is_ascii_alphanumeric() || *c == ' ').take(11).collect();
    if name.trim().is_empty() { "Unknown".into() } else { name.trim().into() }
}

/// Calls need a number. These are reserved for fiction, always the same for a name.
fn number(name: &str) -> String {
    if name.len() >= 3 && name.bytes().all(|byte| byte.is_ascii_digit()) {
        return name.into();
    }
    format!("55501{:02}", name.bytes().fold(7u32, |sum, byte| sum.wrapping_mul(31).wrapping_add(byte.into())) % 100)
}

fn phone(operation: u64, number: &str) -> Vec<u8> {
    let mut call = Vec::new();
    grpc::number(&mut call, 1, operation);
    grpc::bytes(&mut call, 2, number.as_bytes());
    call
}
const CALL: u64 = 0;
const HANG_UP: u64 = 4;

impl Control {
    /// One lost touch is no reason to power Android off.
    fn send(&mut self, method: &str, message: &[u8]) -> io::Result<()> {
        if let Err(error) = self.client.call(method, message) {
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
        self.pad.change(change);
    }

    /// Only now, so that nothing copied on the PC reaches Android unasked.
    fn paste(&mut self) {
        let Some(copied) = os::copied().filter(|text| !text.is_empty() && text.len() <= COPIED) else { return };
        let there = self.client.call("getClipboard", &[]).ok();
        if there.as_deref().and_then(|there| grpc::find_bytes(there, 1)) == Some(copied.as_bytes()) {
            return;
        }
        let mut clip = Vec::new();
        grpc::bytes(&mut clip, 1, copied.as_bytes());
        let _ = self.send("setClipboard", &clip);
        thread::sleep(Duration::from_millis(150)); // Android takes it a little later.
    }

    fn microphone(&mut self) {
        if let Some(mic) = &self.mic {
            mic.toggle(self.adb.clone());
        }
    }

    fn turn(&mut self, side: Option<bool>) {
        match side {
            Some(side) => self.turn.hold(side),
            None => self.turn.flip(),
        }
    }

    fn answer(&mut self, answer: Answer) {
        self.desk.answer(answer);
    }

    fn message(&mut self, message: Message) {
        let _ = match message {
            Message::Text { from, text } => {
                let mut sms = Vec::new();
                grpc::bytes(&mut sms, 1, sender(&from).as_bytes());
                grpc::bytes(&mut sms, 2, text.as_bytes());
                self.send("sendSms", &sms)
            }
            Message::HangUp => {
                self.calls.fetch_add(1, Ordering::Relaxed);
                let end = phone(HANG_UP, &self.caller);
                self.send("sendPhone", &end)
            }
            Message::Call { from } => {
                let number = number(&from);
                self.caller = number.clone();
                let this = self.calls.fetch_add(1, Ordering::Relaxed) + 1;
                let (calls, adb, token) = (Arc::clone(&self.calls), self.adb.clone(), self.token.clone());
                let result = self.send("sendPhone", &phone(CALL, &number));
                // Without a network nobody else ends a call that is not answered.
                thread::spawn(move || {
                    thread::sleep(Duration::from_secs(30));
                    let state = notes::shell(&adb, "dumpsys telephony.registry").output();
                    let ringing = state.is_ok_and(|state| String::from_utf8_lossy(&state.stdout).contains("mCallState=1"));
                    if ringing && calls.load(Ordering::Relaxed) == this {
                        let _ = Client::connect(GRPC_PORT, &token).and_then(|mut client| client.call("sendPhone", &phone(HANG_UP, &number)));
                    }
                });
                result
            }
            Message::Pair(_) => Ok(()),
        };
    }
}

/// Writes the settings of our Android. Its data stays in this folder.
/// `hw.keyboard` lets Home, Back, volume and playback keys through. Android still
/// shows its own keyboard for typing. The emulator never opens the PC's microphone or
/// its output: see `mic` and `sound`.
fn prepare(home: &Path) -> io::Result<()> {
    let devices = home.join("avd");
    let data = devices.join(format!("{NAME}.avd"));
    fs::create_dir_all(&data)?;
    let config = data.join("config.ini");
    // An Android that moved here from an older version keeps the size of its disk.
    let before = fs::read_to_string(&config).unwrap_or_default();
    let disk = before.lines().find_map(|line| line.strip_prefix("disk.dataPartition.size=")).unwrap_or("16G").trim();
    let text = format!(
        "AvdId={NAME}\navd.ini.displayname={NAME}\navd.ini.encoding=UTF-8\nPlayStore.enabled=true\n\
         abi.type=x86_64\nhw.cpu.arch=x86_64\nhw.cpu.ncore=4\nhw.ramSize=3072\nvm.heapSize=256\n\
         image.sysdir.1={IMAGE}\ntag.id=google_apis_playstore\ntag.display=Google Play\ntarget=android-36\n\
         hw.lcd.width={WIDTH}\nhw.lcd.height={HEIGHT}\nhw.lcd.density=240\ndisk.dataPartition.size={disk}\n\
         hw.gpu.enabled=yes\nhw.gpu.mode=host\nhw.keyboard=yes\nhw.audioInput=yes\nhw.audioOutput=yes\nhw.camera.back=none\nhw.camera.front=none\n\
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

/// The emulator, and the ADB server that it reports to. Ours starts first and ends
/// last: one that a client starts would end with that client.
struct Emulator(Family, #[allow(dead_code)] Option<Family>, PathBuf);

/// The one of the emulator's own tools: two versions end each other's server.
fn adb(sdk: &Path) -> PathBuf {
    sdk.join(format!("platform-tools/adb{}", std::env::consts::EXE_SUFFIX))
}

/// The emulator's Vulkan without a graphics card. Its Linux version has two:
/// Minecraft did not stay open with the second one.
fn software(sdk: &Path) -> PathBuf {
    let [mesa, other] = ["lvp_icd.json", "vk_swiftshader_icd.json"].map(|name| sdk.join("emulator/lib64/vulkan").join(name));
    if mesa.exists() { mesa } else { other }
}

impl Emulator {
    fn start(sdk: &Path, home: &Path, cameras: Option<&Cameras>, mic: Option<&Mic>, vulkan: bool) -> io::Result<Self> {
        prepare(home)?;
        let mut server = Command::new(adb(sdk));
        server.args(["nodaemon", "server"]).envs(os::PRIVATE_ADB);
        server.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        // Android works without it, only the controller and the notifications do not.
        // One that is there already will do.
        let server = free(os::PRIVATE_ADB[0].1.parse().unwrap_or(0))
            .then(|| Family::start(&mut server).inspect_err(|error| println!("[Virtual] ADB: {error}")).ok()).flatten();
        // The log of the last run is kept, in case it ended badly.
        let _ = fs::rename(home.join("emulator.log"), home.join("emulator.previous.log"));
        let path = home.join("emulator.log");
        let log = fs::File::create(&path)?;
        let mut command = Command::new(sdk.join(os::EMULATOR));
        os::unwanted().iter().for_each(|name| _ = command.env_remove(name));
        command
            .args(["-avd", NAME, "-port", &PORT.to_string(), "-no-window", "-no-metrics"])
            .args(["-no-snapshot", "-no-boot-anim", "-gpu", "host", "-accel", "on"])
            .args(["-netdelay", "none", "-netspeed", "full"])
            .args(["-grpc", &GRPC_PORT.to_string(), "-grpc-use-token"])
            // Emulator 37.3.10 can lose the order of Android's Vulkan commands: Chrome
            // stood still with some pages. But without this, games on Vulkan do.
            .args(if vulkan { &[][..] } else { &["-feature", "-VulkanQueueSubmitWithCommands"] })
            .args(cameras.map(Cameras::arguments).into_iter().flatten())
            .args(if mic.is_some() { None } else { Some("-no-audio") })
            .envs(mic.map(Mic::settings).into_iter().flatten())
            .env("ANDROID_HOME", sdk)
            .env("ANDROID_SDK_ROOT", sdk)
            .env("ANDROID_USER_HOME", home)
            .env("ANDROID_EMULATOR_HOME", home)
            .env("ANDROID_AVD_HOME", home.join("avd"))
            .envs(os::PRIVATE_ADB)
            .envs(os::graphics())
            // Without any Vulkan, apps that ask for it hang. The emulator brings one that
            // needs no graphics card, for a PC whose driver has none.
            .env("VK_ADD_DRIVER_FILES", software(sdk))
            .stdin(Stdio::null())
            .stdout(log.try_clone()?)
            .stderr(log);
        // Whatever happens to this program, the emulator never outlives it.
        Family::start(&mut command).map(|emulator| Self(emulator, server, path))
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
            // Without graphics it stays there, but does nothing and cannot be powered off.
            if fs::read_to_string(&self.2).is_ok_and(|log| log.contains("Could not start renderer")) {
                let _ = self.0.child.kill();
                let _ = self.0.child.wait();
                return Err(io::Error::other("The emulator has no graphics. See emulator.log"));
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
/// `vulkan`: some games may draw with it, see `games`.
pub fn run(game: &Game, sdk: &Path, home: &Path, vulkan: bool) -> io::Result<()> {
    for file in [os::EMULATOR.to_string(), format!("{IMAGE}system.img")] {
        fs::metadata(sdk.join(file))?;
    }
    let _only = os::Only::wait()?;
    if ![PORT, PORT + 1, GRPC_PORT].into_iter().all(free) {
        return Err(io::Error::other("Another emulator is using our ports"));
    }
    println!("[Virtual] Starting Android...");
    // They must outlive the emulator that reads them.
    let cameras = Cameras::new(game.window());
    let mic = Mic::new().map(Arc::new);
    let mut emulator = Emulator::start(sdk, home, cameras.as_ref(), mic.as_deref(), vulkan)?;
    let result = emulator.boot().and_then(|token| token.map_or(Ok(()), |token| {
        games::set(adb(sdk), vulkan);
        stream(game, &mut emulator, sdk, &token, cameras.as_ref(), mic.clone())
    }));
    if let Err(error) = &result {
        println!("[Virtual] Error: {error}");
    }
    if let Some(mic) = &mic {
        mic.close();
    }
    emulator.stop();
    result
}

fn stream(game: &Game, emulator: &mut Emulator, sdk: &Path, token: &str, cameras: Option<&Cameras>, mic: Option<Arc<Mic>>) -> io::Result<()> {
    let mut screen = pictures::screen(game)?;
    let adb = adb(sdk);
    let turn = Turn::new(adb.clone());
    let desk = Desk::new(notes::now(), {
        let adb = adb.clone();
        move |line| notes::shell(&adb, line)
    });
    let input = Input::start(game, Control {
        turn: Arc::clone(&turn),
        client: Client::connect(GRPC_PORT, token)?,
        pad: Pad::new({
            let adb = adb.clone();
            move |line| notes::shell(&adb, line)
        }),
        mic: mic.clone(),
        token: token.into(),
        adb: adb.clone(),
        desk: Arc::clone(&desk),
        calls: Arc::default(),
        caller: String::new(),
    })?;
    let _calls = mic.as_ref().map(|mic| mic.calls(adb.clone()));
    let _notes = game.teller().map(|tell| Notes::start(desk, tell));
    // What is copied in Android can be pasted on the PC, while Android is seen. It
    // starts with nothing copied, so nothing old comes.
    let looked = Arc::new(AtomicBool::new(false));
    let out = Arc::clone(&looked);
    let _clips = Subscription::start(GRPC_PORT, token.into(), "streamClipboard", Vec::new(), move |clip| {
        let text = grpc::find_bytes(&clip, 1).and_then(|text| std::str::from_utf8(text).ok()).unwrap_or("");
        if out.load(Ordering::Relaxed) && !text.is_empty() && os::copied().as_deref() != Some(text) {
            os::copy(text);
        }
    });
    let _sound = sound::start(GRPC_PORT, token.into());
    let _inner = Inner::start(adb, mic.clone());
    let mut client = Client::connect(GRPC_PORT, token)?;
    let newest = Newest::default();
    let (mut source, mut watch) = (None, None);
    // The mod turns the game's camera and shows when the microphone is on. It is
    // told again and again, so that nothing stays on after this program.
    let tell = game.teller();
    let (mut told, mut at) = ([0; 2], Instant::now());
    // When the back camera was last in use.
    let mut shared = None::<Instant>;
    pictures::show(game, &mut screen, &newest, |message| grpc::find_bytes(message, 4), |visible| {
        looked.store(visible, Ordering::Relaxed);
        if !emulator.running() {
            return Err(io::Error::other("The emulator stopped. See emulator.log"));
        }
        let now = [cameras.and_then(|cameras| cameras.show(visible)).map_or(0, |lens| lens as u8 + 1), mic.as_ref().map_or(0, |mic| mic.state())];
        if now != told || (now != [0; 2] && at.elapsed() >= Duration::from_millis(500)) {
            (told, at) = (now, Instant::now());
            if let Some(tell) = &tell {
                tell(&format!("\u{1}{}{}", now[0], now[1]));
            }
        }
        // Apps close and open a camera again while they turn: wait a moment.
        if now[0] == 1 {
            if shared.replace(Instant::now()).is_none() {
                turn.camera(true);
            }
        } else if shared.is_some_and(|last| last.elapsed() > Duration::from_millis(2400)) {
            shared = None;
            turn.camera(false);
        }
        // Until now Android only got silence, whatever the emulator recorded.
        if mic.as_ref().is_some_and(|mic| mic.proved()) {
            let mut allow = Vec::new();
            grpc::number(&mut allow, 1, 1);
            if let Err(error) = client.call("setMicrophoneState", &allow) {
                println!("[Microphone] {error}");
            }
        }
        // Android goes on running with the phone put away, but costs no pictures.
        if !visible {
            (source, watch) = (None, None);
            newest.clear();
        } else if source.is_none() {
            if let Err(error) = client.call("sendKey", &key_event("WakeUp")) {
                println!("[Virtual] Wake up: {error}");
            }
            source = Some(pictures(token, &newest));
            watch = Some(Watch::start(&turn));
        }
        game.turn(turn.now());
        Ok(input.working())
    })
}

#[test]
fn callers_have_a_name_and_a_number() {
    assert_eq!(sender("Manny O'Neill (work)"), "Manny ONeil");
    assert_eq!(sender("ñ"), "Unknown");
    assert_eq!(number("5550123"), "5550123");
    assert_eq!(number("Manny"), number("Manny"));
    assert!(number("Manny").starts_with("55501") && number("Manny").len() == 7);
}
