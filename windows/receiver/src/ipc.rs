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

struct Pipe(isize);

impl Drop for Pipe {
    fn drop(&mut self) {
        unsafe {
            DisconnectNamedPipe(self.0);
            CloseHandle(self.0);
        }
    }
}

#[derive(Clone, Copy)]
enum Viewport {
    Physical,
    Virtual,
}

impl Viewport {
    fn size(self) -> (u16, u16) {
        match self {
            Self::Physical => (464, 1024),
            Self::Virtual => (512, 1024),
        }
    }

    fn point(self, x: i32, y: i32, continuing: bool) -> Option<(i32, i32)> {
        if !(0..464).contains(&x) || !(0..1024).contains(&y) {
            return None;
        }
        match self {
            Self::Physical => Some((x, y)),
            Self::Virtual if continuing || (48..976).contains(&y) => {
                Some((x * 512 / 464, (y - 48).clamp(0, 927) * 1024 / 928))
            }
            Self::Virtual => None,
        }
    }
}

fn release_touch(
    control: &mut ControlChannel,
    active: &mut Option<(i32, i32)>,
    viewport: Viewport,
) -> io::Result<()> {
    if let Some((x, y)) = active.take() {
        let (width, height) = viewport.size();
        control.touch(ACTION_UP, x, y, width, height)?;
    }

    Ok(())
}

fn process_event(
    control: &mut ControlChannel,
    packet: &[u8; 16],
    active: &mut Option<(i32, i32)>,
    viewport: Viewport,
) -> io::Result<()> {
    let kind = u32::from_le_bytes(packet[0..4].try_into().unwrap());

    let x = i32::from_le_bytes(packet[4..8].try_into().unwrap());

    let y = i32::from_le_bytes(packet[8..12].try_into().unwrap());

    let (width, height) = viewport.size();
    match kind {
        1 => {
            if let Some((x, y)) = viewport.point(x, y, false) {
                release_touch(control, active, viewport)?;
                control.touch(ACTION_DOWN, x, y, width, height)?;
                *active = Some((x, y));
            }
        }

        2 if active.is_some() => {
            if let Some((x, y)) = viewport.point(x, y, true) {
                control.touch(ACTION_MOVE, x, y, width, height)?;
                *active = Some((x, y));
            }
        }

        3 if active.is_some() => {
            if let Some((x, y)) = viewport.point(x, y, true) {
                control.touch(ACTION_UP, x, y, width, height)?;
                *active = None;
            }
        }

        4 => {
            release_touch(control, active, viewport)?;
            control.press_key(4)?;
        }

        5 => {
            release_touch(control, active, viewport)?;
            control.press_key(3)?;
        }

        6 => {
            release_touch(control, active, viewport)?;
        }

        7 => control.press_key(24)?,
        8 => control.press_key(25)?,

        _ => {}
    }

    Ok(())
}

pub fn start(
    control: ControlChannel,
    running: Arc<AtomicBool>,
) -> io::Result<JoinHandle<io::Result<()>>> {
    start_listener(control, running, PIPE_NAME, Viewport::Physical)
}

pub fn start_virtual(
    control: ControlChannel,
    running: Arc<AtomicBool>,
    game_pid: u32,
) -> io::Result<JoinHandle<io::Result<()>>> {
    let name = format!(r"\\.\pipe\FruitBridge_Virtual_Input_v1_{game_pid}");
    start_listener(control, running, &name, Viewport::Virtual)
}

fn start_listener(
    mut control: ControlChannel,
    running: Arc<AtomicBool>,
    pipe_name: &str,
    viewport: Viewport,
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
                        process_event(&mut control, &packet, &mut active, viewport)?;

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

                release_touch(&mut control, &mut active, viewport)?;

                unsafe {
                    DisconnectNamedPipe(handle);
                }

                connected = false;
                filled = 0;

                eprintln!("[IPC] Client disconnected");
            }

            Ok(())
        })();

        let _ = release_touch(&mut control, &mut active, viewport);

        drop(pipe);

        eprintln!("[IPC] Worker stopped");

        result
    }))
}

#[test]
fn virtual_touch_geometry_tracks_letterboxed_frame() {
    let view = Viewport::Virtual;
    assert_eq!(view.point(232, 512, false), Some((256, 512)));
    assert_eq!(view.point(0, 47, false), None);
    assert_eq!(view.point(0, 976, false), None);
    assert_eq!(view.point(0, 47, true), Some((0, 0)));
    assert_eq!(view.point(463, 1000, true), Some((510, 1022)));
    assert_eq!(
        Viewport::Physical.point(463, 1023, false),
        Some((463, 1023))
    );
}
