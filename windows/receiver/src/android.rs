use std::io;
use std::os::windows::process::CommandExt;
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use crate::config::*;

pub struct AndroidSession {
    serial: String,
    server: Option<Child>,
    forward_active: bool,
}

pub struct Playback {
    child: Option<Child>,
    retry: Instant,
}

impl Playback {
    pub fn new() -> Self {
        Self {
            child: None,
            retry: Instant::now(),
        }
    }

    pub fn poll(&mut self, android: &AndroidSession) {
        if Instant::now() < self.retry {
            return;
        }
        self.retry = Instant::now() + Duration::from_secs(3);
        if let Some(child) = self.child.as_mut() {
            if matches!(child.try_wait(), Ok(Some(_))) {
                self.child = None;
            } else {
                return;
            }
        }

        match android.start_playback() {
            Ok(child) => self.child = Some(child),
            Err(error) => {
                eprintln!("[Audio] Playback unavailable: {error}");
                self.retry = Instant::now() + Duration::from_secs(15);
            }
        }
    }
}

impl Drop for Playback {
    fn drop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

fn adb() -> Command {
    let mut command = Command::new(ADB_PATH);
    command.creation_flags(0x08000000); // CREATE_NO_WINDOW
    command
}

fn checked(command: &mut Command) -> io::Result<String> {
    let output = command.output()?;

    if !output.status.success() {
        return Err(io::Error::other(
            String::from_utf8_lossy(&output.stderr).trim().to_string(),
        ));
    }

    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

impl AndroidSession {
    fn select_serial(usb_only: bool) -> io::Result<String> {
        println!("[ADB] Detecting Android devices...");
        if usb_only {
            // ADB's USB transport selector excludes emulator and TCP/IP sessions.
            let serial = checked(adb().args(["-d", "get-serialno"]))?;
            if serial.is_empty() || serial == "unknown" {
                return Err(io::Error::other("Waiting for one authorized USB device."));
            }
            return Ok(serial);
        }
        let devices = checked(adb().arg("devices"))?;

        let authorized: Vec<String> = devices
            .lines()
            .filter_map(|line| {
                let mut fields = line.split_whitespace();
                let serial = fields.next()?;
                let state = fields.next()?;

                if state == "device" {
                    Some(serial.to_string())
                } else {
                    None
                }
            })
            .collect();

        if authorized.is_empty() {
            return Err(io::Error::other(
                "No authorized Android device found. Check USB debugging.",
            ));
        }

        if authorized.len() != 1 {
            return Err(io::Error::other(
                "Multiple Android devices found. Connect only one.",
            ));
        }

        Ok(authorized.into_iter().next().unwrap())
    }

    pub fn start(usb_only: bool) -> io::Result<Self> {
        let serial = Self::select_serial(usb_only)?;

        let mut session = Self {
            serial,
            server: None,
            forward_active: false,
        };

        let model = checked(
            session
                .command()
                .args(["shell", "getprop", "ro.product.model"]),
        )?;

        println!("[ADB] Device: {}", model);

        let port = format!("tcp:{}", PORT);
        let socket = format!("localabstract:scrcpy_{}", SCID);

        let forwards = checked(adb().args(["forward", "--list"]))?;

        for line in forwards.lines() {
            let fields: Vec<&str> = line.split_whitespace().collect();

            if fields.len() == 3 && fields[1] == port.as_str() {
                if fields[0] != session.serial.as_str() || fields[2] != socket.as_str() {
                    return Err(io::Error::other(
                        "FruitBridge port is occupied by another tunnel.",
                    ));
                }

                checked(session.command().args(["forward", "--remove", &port]))?;
            }
        }

        println!("[ADB] Uploading scrcpy server...");

        checked(session.command().args(["push", SERVER_PATH, REMOTE_SERVER]))?;

        println!("[ADB] Configuring USB tunnel...");

        checked(
            session
                .command()
                .args(["forward", "--no-rebind", &port, &socket]),
        )?;

        session.forward_active = true;

        let launch = format!(
            "CLASSPATH={} app_process / com.genymobile.scrcpy.Server {} scid={} tunnel_forward=true video=true audio=false control=true clipboard_autosync=false video_codec=h264 max_size={} max_fps={} video_bit_rate={} send_device_meta=false send_dummy_byte=false send_stream_meta=false send_frame_meta=true cleanup=false log_level=debug",
            REMOTE_SERVER, SCRCPY_VERSION, SCID, MAX_SIZE, MAX_FPS, BITRATE,
        );

        println!("[ADB] Starting scrcpy server...");

        session.server = Some(
            session
                .command()
                .args(["shell", &launch])
                .stdin(Stdio::null())
                .stdout(Stdio::inherit())
                .stderr(Stdio::inherit())
                .spawn()?,
        );

        thread::sleep(Duration::from_secs(2));

        if let Some(server) = session.server.as_mut() {
            if let Some(status) = server.try_wait()? {
                return Err(io::Error::other(format!(
                    "Scrcpy server exited: {}",
                    status
                )));
            }
        }

        println!("[ADB] Server started");

        Ok(session)
    }

    fn command(&self) -> Command {
        let mut command = adb();
        command.args(["-s", &self.serial]);
        command
    }

    fn start_playback(&self) -> io::Result<Child> {
        // The separately provisioned scrcpy client uses the same authorized USB serial.
        // Playback capture leaves device speakers and existing video/control intact.
        Command::new("tools/scrcpy/scrcpy.exe")
            .creation_flags(0x08000000) // CREATE_NO_WINDOW
            .env("ADB", std::path::absolute(ADB_PATH)?)
            .env("SCRCPY_SERVER_PATH", std::path::absolute(SERVER_PATH)?)
            .args([
                "-s",
                &self.serial,
                "--no-window",
                "--audio-dup",
                "--require-audio",
                "--force-adb-forward",
                "--port=27380:27385",
                "--verbosity=error",
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
    }
}

impl Drop for AndroidSession {
    fn drop(&mut self) {
        println!("[ADB] Closing Android session...");

        if let Some(mut server) = self.server.take() {
            let _ = server.kill();
            let _ = server.wait();
        }

        if self.forward_active {
            let port = format!("tcp:{}", PORT);

            let _ = self.command().args(["forward", "--remove", &port]).output();

            self.forward_active = false;
        }

        println!("[ADB] Session closed");
    }
}
