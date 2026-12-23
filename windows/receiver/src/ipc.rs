use std::ffi::c_void;
use std::io;
use std::ptr;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use crate::control::{ACTION_DOWN, ACTION_MOVE, ACTION_UP, ControlChannel};

const PIPE_NAME: &str = r"\\.\pipe\FruitBridge_Input_v1";

const PIPE_ACCESS_INBOUND: u32 = 0x00000001;
const FILE_FLAG_FIRST_PIPE_INSTANCE: u32 = 0x00080000;
const PIPE_NOWAIT: u32 = 0x00000001;
const PIPE_REJECT_REMOTE_CLIENTS: u32 = 0x00000008;

const ERROR_PIPE_CONNECTED: u32 = 535;
const ERROR_PIPE_LISTENING: u32 = 536;
const ERROR_NO_DATA: u32 = 232;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateNamedPipeW(
        name: *const u16,
        open_mode: u32,
        pipe_mode: u32,
        max_instances: u32,
        out_buffer: u32,
        in_buffer: u32,
        timeout: u32,
        security: *const c_void,
    ) -> isize;

    fn ConnectNamedPipe(pipe: isize, overlapped: *mut c_void) -> i32;

    fn DisconnectNamedPipe(pipe: isize) -> i32;

    fn ReadFile(
        file: isize,
        buffer: *mut c_void,
        bytes: u32,
        read: *mut u32,
        overlapped: *mut c_void,
    ) -> i32;

    fn CloseHandle(handle: isize) -> i32;
    fn GetLastError() -> u32;
}

/// Where touches and keys go: a USB phone or our own emulator.
pub trait Input: Send + 'static {
    fn touch(&mut self, action: u8, x: i32, y: i32, width: u16, height: u16) -> io::Result<()>;
    /// `keycode` is an Android key code.
    fn press_key(&mut self, keycode: u32) -> io::Result<()>;
    /// A key of the PC's keyboard, as a Linux input code.
    fn key(&mut self, _code: u32, _down: bool) -> io::Result<()> {
        Ok(())
    }
}

impl Input for ControlChannel {
    fn touch(&mut self, action: u8, x: i32, y: i32, width: u16, height: u16) -> io::Result<()> {
        ControlChannel::touch(self, action, x, y, width, height)
    }

    fn press_key(&mut self, keycode: u32) -> io::Result<()> {
        ControlChannel::press_key(self, keycode)
    }
}

struct Pipe(isize);

impl Drop for Pipe {
    fn drop(&mut self) {
        unsafe {
            DisconnectNamedPipe(self.0);
            CloseHandle(self.0);
        }
    }
}

/// The size of the video being shown. Android drops touches sent for another one.
fn video_size() -> (u16, u16) {
    let size = crate::transport::VIDEO_SIZE.load(Ordering::Acquire);
    ((size >> 16) as u16, size as u16)
}

/// From the 576x1024 picture to Android's video. An upright video fills the
/// picture, a landscape one sits in the middle with bars above and below.
fn point(size: (u16, u16), x: i32, y: i32, continuing: bool) -> Option<(i32, i32)> {
    let (width, height) = (i32::from(size.0), i32::from(size.1));
    if width == 0 || height == 0 || !(0..576).contains(&x) || !(0..1024).contains(&y) {
        return None;
    }
    let shown = if width > height { (576 * height / width / 2 * 2).max(2) } else { 1024 };
    let y = y - (1024 - shown) / 2;
    if !continuing && !(0..shown).contains(&y) {
        return None;
    }
    Some((x * width / 576, y.clamp(0, shown - 1) * height / shown))
}

fn release_touch(
    control: &mut impl Input,
    active: &mut Option<(i32, i32)>,
) -> io::Result<()> {
    if let Some((x, y)) = active.take() {
        let (width, height) = video_size();
        control.touch(ACTION_UP, x, y, width, height)?;
    }

    Ok(())
}

fn release_keys(control: &mut impl Input, keys: &mut Vec<u32>) -> io::Result<()> {
    keys.drain(..).try_for_each(|code| control.key(code, false))
}

fn process_event(
    control: &mut impl Input,
    packet: &[u8; 16],
    active: &mut Option<(i32, i32)>,
    keys: &mut Vec<u32>,
) -> io::Result<()> {
    let kind = u32::from_le_bytes(packet[0..4].try_into().unwrap());

    let x = i32::from_le_bytes(packet[4..8].try_into().unwrap());

    let y = i32::from_le_bytes(packet[8..12].try_into().unwrap());

    let (width, height) = video_size();
    match kind {
        1 => {
            if let Some((x, y)) = point((width, height), x, y, false) {
                release_touch(control, active)?;
                control.touch(ACTION_DOWN, x, y, width, height)?;
                *active = Some((x, y));
            }
        }

        2 if active.is_some() => {
            if let Some((x, y)) = point((width, height), x, y, true) {
                control.touch(ACTION_MOVE, x, y, width, height)?;
                *active = Some((x, y));
            }
        }

        3 if active.is_some() => {
            if let Some((x, y)) = point((width, height), x, y, true) {
                control.touch(ACTION_UP, x, y, width, height)?;
                *active = None;
            }
        }

        4 => {
            release_touch(control, active)?;
            control.press_key(4)?;
        }

        5 => {
            release_touch(control, active)?;
            control.press_key(3)?;
        }

        6 => {
            release_touch(control, active)?;
        }

        7 => control.press_key(24)?,
        8 => control.press_key(25)?,
        9 => control.press_key(88)?, // Previous track
        10 => control.press_key(85)?, // Play or pause
        11 => control.press_key(87)?, // Next track
        12 if (1..128).contains(&x) && !keys.contains(&(x as u32)) => {
            keys.push(x as u32);
            control.key(x as u32, true)?;
        }
        13 => {
            if let Some(at) = keys.iter().position(|&code| code as i32 == x) {
                control.key(keys.swap_remove(at), false)?;
            }
        }

        _ => {}
    }

    Ok(())
}

pub fn start(
    control: impl Input,
    running: Arc<AtomicBool>,
) -> io::Result<JoinHandle<io::Result<()>>> {
    start_listener(control, running, PIPE_NAME)
}

fn start_listener(
    mut control: impl Input,
    running: Arc<AtomicBool>,
    pipe_name: &str,
) -> io::Result<JoinHandle<io::Result<()>>> {
    let name: Vec<u16> = pipe_name.encode_utf16().chain(Some(0)).collect();

    let handle = unsafe {
        CreateNamedPipeW(
            name.as_ptr(),
            PIPE_ACCESS_INBOUND | FILE_FLAG_FIRST_PIPE_INSTANCE,
            PIPE_NOWAIT | PIPE_REJECT_REMOTE_CLIENTS,
            1,
            4096,
            4096,
            0,
            ptr::null(),
        )
    };

    if handle == -1 {
        return Err(io::Error::last_os_error());
    }

    let pipe = Pipe(handle);

    eprintln!("[IPC] Listening on {pipe_name}");

    Ok(thread::spawn(move || {
        let handle = pipe.0;
        let mut connected = false;
        let mut active = None;
        let mut keys = Vec::new();
        let mut packet = [0u8; 16];
        let mut filled = 0usize;

        let result = (|| -> io::Result<()> {
            while running.load(Ordering::Acquire) {
                if !connected {
                    let ok = unsafe { ConnectNamedPipe(handle, ptr::null_mut()) };

                    let error = if ok == 0 {
                        unsafe { GetLastError() }
                    } else {
                        0
                    };

                    match error {
                        0 | ERROR_PIPE_CONNECTED => {
                            connected = true;
                            filled = 0;
                            eprintln!("[IPC] Client connected");
                        }

                        ERROR_PIPE_LISTENING => {
                            thread::sleep(Duration::from_millis(5));
                            continue;
                        }

                        ERROR_NO_DATA => {
                            unsafe {
                                DisconnectNamedPipe(handle);
                            }
                            continue;
                        }

                        _ => {
                            return Err(io::Error::from_raw_os_error(error as i32));
                        }
                    }
                }

                let mut count = 0u32;

                let ok = unsafe {
                    ReadFile(
                        handle,
                        packet[filled..].as_mut_ptr().cast(),
                        (16 - filled) as u32,
                        &mut count,
                        ptr::null_mut(),
                    )
                };

                if ok != 0 && count > 0 {
                    filled += count as usize;

                    if filled == 16 {
                        process_event(&mut control, &packet, &mut active, &mut keys)?;

                        filled = 0;
                    }

                    continue;
                }

                let error = if ok == 0 {
                    unsafe { GetLastError() }
                } else {
                    ERROR_NO_DATA
                };

                if error == ERROR_NO_DATA {
                    thread::sleep(Duration::from_millis(2));
                    continue;
                }

                release_touch(&mut control, &mut active)?;
                release_keys(&mut control, &mut keys)?;

                unsafe {
                    DisconnectNamedPipe(handle);
                }

                connected = false;
                filled = 0;

                eprintln!("[IPC] Client disconnected");
            }

            Ok(())
        })();

        let _ = release_touch(&mut control, &mut active);
        let _ = release_keys(&mut control, &mut keys);

        drop(pipe);

        eprintln!("[IPC] Worker stopped");

        result
    }))
}

#[test]
fn touches_follow_the_picture() {
    assert_eq!(point((464, 1024), 288, 512, false), Some((232, 512)));
    assert_eq!(point((464, 1024), 575, 1023, false), Some((463, 1023)));
    // Landscape: 576x260 in the middle, from row 382.
    assert_eq!(point((1024, 464), 288, 512, false), Some((512, 232)));
    assert_eq!(point((1024, 464), 288, 381, false), None);
    assert_eq!(point((1024, 464), 288, 381, true), Some((512, 0)));
    assert_eq!(point((1024, 464), 0, 900, true), Some((0, 462)));
    assert_eq!(point((0, 0), 5, 5, false), None);
}

#[test]
fn keys_are_released_when_the_game_goes_away() {
    struct Log(Vec<(u32, bool)>);
    impl Input for Log {
        fn touch(&mut self, _: u8, _: i32, _: i32, _: u16, _: u16) -> io::Result<()> {
            Ok(())
        }
        fn press_key(&mut self, _: u32) -> io::Result<()> {
            Ok(())
        }
        fn key(&mut self, code: u32, down: bool) -> io::Result<()> {
            self.0.push((code, down));
            Ok(())
        }
    }
    let (mut log, mut keys) = (Log(Vec::new()), Vec::new());
    for (kind, code) in [(12u32, 17i32), (12, 17), (12, 30), (13, 17), (13, 99), (12, 500)] {
        let mut packet = [0; 16];
        packet[..4].copy_from_slice(&kind.to_le_bytes());
        packet[4..8].copy_from_slice(&code.to_le_bytes());
        process_event(&mut log, &packet, &mut None, &mut keys).unwrap();
    }
    release_keys(&mut log, &mut keys).unwrap();
    assert_eq!(log.0, [(17, true), (30, true), (17, false), (30, false)]);
}
