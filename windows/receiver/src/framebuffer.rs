use std::ffi::c_void;
use std::io;
use std::ptr;

pub const WIDTH: usize = 576;
pub const HEIGHT: usize = 1024;
const HEADER: usize = 64;
pub const FRAME_SIZE: usize = WIDTH * HEIGHT * 4;
const MAP_SIZE: usize = HEADER + 1024 * 2048 * 4;
const MAGIC: u32 = 0x5650_4846;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateFileMappingW(
        file: isize,
        attributes: *const c_void,
        protect: u32,
        size_high: u32,
        size_low: u32,
        name: *const u16,
    ) -> isize;

    fn MapViewOfFile(
        mapping: isize,
        access: u32,
        offset_high: u32,
        offset_low: u32,
        bytes: usize,
    ) -> *mut c_void;

    fn UnmapViewOfFile(address: *const c_void) -> i32;

    fn CreateEventW(attributes: *const c_void, manual: i32, initial: i32, name: *const u16) -> isize;
    fn SetEvent(handle: isize) -> i32;
    fn CreateMutexW(attributes: *const c_void, initial_owner: i32, name: *const u16) -> isize;

    fn WaitForSingleObject(handle: isize, ms: u32) -> u32;
    fn ReleaseMutex(handle: isize) -> i32;
    fn CloseHandle(handle: isize) -> i32;
    fn GetLastError() -> u32;
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

pub struct Framebuffer {
    mapping: isize,
    mutex: isize,
    ready: isize,
    shared: *mut u8,
}

impl Framebuffer {
    pub fn new() -> io::Result<Self> {
        let suffix = if cfg!(test) {
            format!("_test_{}", std::process::id())
        } else {
            String::new()
        };
        let name = wide(&format!("Local\\FruitBridge_FB_v2{suffix}"));
        let mutex_name = wide(&format!("Local\\FruitBridge_FB_Mutex{suffix}"));
        Self::open_named(&name, &mutex_name)
    }

    fn open_named(name: &[u16], mutex_name: &[u16]) -> io::Result<Self> {
        unsafe {
            let mapping =
                CreateFileMappingW(-1, ptr::null(), 0x04, 0, MAP_SIZE as u32, name.as_ptr());

            if mapping == 0 {
                return Err(io::Error::last_os_error());
            }

            if GetLastError() == 183 {
                CloseHandle(mapping);
                return Err(io::Error::new(
                    io::ErrorKind::AlreadyExists,
                    "Framebuffer already exists",
                ));
            }

            let shared = MapViewOfFile(mapping, 0x0002, 0, 0, MAP_SIZE) as *mut u8;

            if shared.is_null() {
                let error = io::Error::last_os_error();
                CloseHandle(mapping);
                return Err(error);
            }

            let mutex = CreateMutexW(ptr::null(), 0, mutex_name.as_ptr());

            if mutex == 0 {
                let error = io::Error::last_os_error();
                UnmapViewOfFile(shared.cast());
                CloseHandle(mapping);
                return Err(error);
            }

            // Wakes the reader at once. Without it, it falls back to polling.
            let ready = if cfg!(test) {
                0
            } else {
                CreateEventW(ptr::null(), 0, 0, wide("Local\\FruitBridge_FB_Ready").as_ptr())
            };

            Ok(Self {
                mapping,
                mutex,
                ready,
                shared,
            })
        }
    }

    pub fn invalidate(&self) {
        unsafe {
            if matches!(WaitForSingleObject(self.mutex, 20), 0 | 0x80) {
                ptr::write_bytes(self.shared, 0, HEADER);
                ReleaseMutex(self.mutex);
            }
        }
    }

    pub fn publish(&self, pixels: &[u8], sequence: u32) -> bool {
        if pixels.len() != FRAME_SIZE {
            return false;
        }

        unsafe {
            let result = WaitForSingleObject(self.mutex, 5);

            if result != 0 && result != 0x80 {
                return false;
            }

            let header = self.shared.cast::<u32>();

            ptr::copy_nonoverlapping(pixels.as_ptr(), self.shared.add(HEADER), FRAME_SIZE);

            ptr::write(header, MAGIC);
            ptr::write(header.add(1), WIDTH as u32);
            ptr::write(header.add(2), HEIGHT as u32);
            ptr::write(header.add(3), sequence);

            ReleaseMutex(self.mutex);
            if self.ready != 0 {
                SetEvent(self.ready);
            }
        }

        true
    }
}

impl Drop for Framebuffer {
    fn drop(&mut self) {
        unsafe {
            UnmapViewOfFile(self.shared.cast());
            if self.ready != 0 {
                CloseHandle(self.ready);
            }
            CloseHandle(self.mutex);
            CloseHandle(self.mapping);
        }
    }
}

#[test]
fn reconnect_invalidates_old_pixels_and_rejects_duplicate_writer() {
    let frame = Framebuffer::new().unwrap();
    assert!(Framebuffer::new().is_err());
    let pixels = vec![42; FRAME_SIZE];
    let header = frame.shared.cast::<u32>();
    assert!(frame.publish(&pixels, 1));
    assert_eq!(unsafe { *header }, MAGIC);
    frame.invalidate();
    assert_eq!(unsafe { *header }, 0);
    assert!(!frame.publish(&pixels[1..], 2));
    assert!(frame.publish(&pixels, 3));
    assert_eq!(unsafe { *header.add(3) }, 3);
    drop(frame);
    assert!(Framebuffer::new().is_ok());
}
