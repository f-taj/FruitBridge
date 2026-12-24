//! What the mod and this program must agree on. The mod for PengVIn uses this
//! same file, so each side leaves a part of it unused.
#![allow(dead_code)]

/// Android's upright screen as the game receives it.
pub const WIDTH: usize = 576;
pub const HEIGHT: usize = 1024;
/// RGBA, the order that both the emulator and the games' mods use.
pub const SIZE: usize = WIDTH * HEIGHT * 4;

/// The emulator's camera picture is 4:3, but on an upright screen Android only
/// shows its left 3:4 part. That part is all we fill.
pub const SHOWN: (u32, u32) = (360, 480);

/// The part of the game's picture that the front camera films. The mod draws
/// Android at the right edge meanwhile; this stays clear of it. `wide`: Android
/// is in landscape. The back camera shares the whole picture.
pub fn crop(width: u32, height: u32, wide: bool) -> [u32; 4] {
    let shape = if wide { (SHOWN.1, SHOWN.0) } else { SHOWN };
    let android = height * 84 / 100 * WIDTH as u32 / HEIGHT as u32;
    let free = width.saturating_sub(android + height * 2 / 100).max(64);
    let across = free.min(height * shape.0 / shape.1);
    let down = (across * shape.1 / shape.0).min(height);
    [((width - across.min(width)) / 2).min(free - across), (height - down) / 2, across, down]
}

/// Pictures in a file that two programs share. The writer never waits: it fills
/// the place that the reader is not told about yet.
#[cfg(unix)]
pub mod slots {
    use std::fs::{File, OpenOptions};
    use std::io;
    use std::os::fd::AsRawFd;
    use std::os::unix::fs::OpenOptionsExt;
    use std::path::Path;
    use std::sync::atomic::{AtomicU32, Ordering, fence};

    unsafe extern "C" {
        fn mmap(address: *mut u8, length: usize, protection: i32, flags: i32, file: i32, offset: i64) -> *mut u8;
        fn munmap(address: *mut u8, length: usize) -> i32;
    }

    const HEAD: usize = 64;

    pub struct Slots {
        view: *mut u8,
        size: usize,
        _file: File,
    }

    // Everything in it is reached through atomics or belongs to the one writer.
    unsafe impl Send for Slots {}
    unsafe impl Sync for Slots {}

    impl Slots {
        /// `new`: makes the file, empty and only for this user.
        pub fn open(path: &Path, size: usize, new: bool) -> io::Result<Self> {
            let file = OpenOptions::new().read(true).write(true).create(new).truncate(new).mode(0o600).open(path)?;
            let length = HEAD + 2 * size;
            if new {
                file.set_len(length as u64)?;
            } else if file.metadata()?.len() != length as u64 {
                return Err(io::Error::other("The mod and the receiver are of different versions"));
            }
            let view = unsafe { mmap(std::ptr::null_mut(), length, 3, 1, file.as_raw_fd(), 0) };
            if view as isize == -1 { Err(io::Error::last_os_error()) } else { Ok(Self { view, size, _file: file }) }
        }

        fn word(&self, at: usize) -> &AtomicU32 {
            unsafe { &*self.view.cast::<AtomicU32>().add(at) }
        }

        /// The mod says whether the phone is out and shows Android.
        pub fn show(&self, on: bool) {
            self.word(2).store(on.into(), Ordering::Release);
        }

        pub fn shown(&self) -> bool {
            self.word(2).load(Ordering::Acquire) != 0
        }

        /// Android's quarter turns. At 1 and 3 the picture lies on its side.
        pub fn turn(&self, turn: u8) {
            self.word(3).store(turn.into(), Ordering::Release);
        }

        pub fn turned(&self) -> u8 {
            self.word(3).load(Ordering::Acquire) as u8 & 3
        }

        /// Android is heard on the PC: told again and again meanwhile.
        pub fn sing(&self) {
            self.word(4).fetch_add(1, Ordering::Relaxed);
        }

        /// Changes while Android is heard.
        pub fn sung(&self) -> u32 {
            self.word(4).load(Ordering::Relaxed)
        }

        /// Only one thread of one program may do this.
        pub fn publish(&self, picture: &[u8]) {
            assert_eq!(picture.len(), self.size);
            let next = self.word(1).load(Ordering::Relaxed).wrapping_add(1).max(1);
            self.word(0).store(next, Ordering::Relaxed);
            fence(Ordering::Release);
            let to = HEAD + (next as usize & 1) * self.size;
            unsafe { self.view.add(to).copy_from_nonoverlapping(picture.as_ptr(), self.size) };
            self.word(1).store(next, Ordering::Release);
        }

        /// Copies the newest picture if it is not the one numbered `last`.
        pub fn newer(&self, last: &mut u32, to: &mut [u8]) -> bool {
            assert_eq!(to.len(), self.size);
            let number = self.word(1).load(Ordering::Acquire);
            if number == *last || number == 0 {
                return false;
            }
            let from = HEAD + (number as usize & 1) * self.size;
            unsafe { to.as_mut_ptr().copy_from_nonoverlapping(self.view.add(from), self.size) };
            fence(Ordering::Acquire);
            // The writer has come round to this place meanwhile: the next look gets it.
            if self.word(0).load(Ordering::Relaxed).wrapping_sub(number) > 1 {
                return false;
            }
            *last = number;
            true
        }
    }

    impl Drop for Slots {
        fn drop(&mut self) {
            unsafe { munmap(self.view, HEAD + 2 * self.size) };
        }
    }

    #[test]
    fn a_reader_gets_whole_and_newest_pictures() {
        let path = std::env::temp_dir().join(format!("fruitbridge-slots-{}", std::process::id()));
        let writer = Slots::open(&path, 1 << 20, true).unwrap();
        let reader = Slots::open(&path, 1 << 20, false).unwrap();
        assert!(Slots::open(&path, 1 << 19, false).is_err());
        let (mut last, mut to) = (0, vec![0; 1 << 20]);
        assert!(!reader.newer(&mut last, &mut to) && !reader.shown());
        writer.show(true);
        assert!(reader.shown());
        let writing = std::thread::spawn(move || {
            for n in 1..=400u32 {
                writer.publish(&vec![n as u8; 1 << 20]);
            }
        });
        let mut seen = 0;
        while last != 400 {
            if reader.newer(&mut last, &mut to) {
                assert!(to.iter().all(|&b| b == last as u8));
                seen += 1;
            }
        }
        assert!(seen > 0 && !reader.newer(&mut last, &mut to));
        writing.join().unwrap();
        let _ = std::fs::remove_file(path);
    }
}

#[test]
fn the_picture_stays_clear_of_android() {
    for (width, height) in [(1920, 1080), (2560, 1440), (1920, 1200), (3440, 1440), (1280, 800), (1024, 768), (640, 480)] {
        let android = height * 84 / 100 * 576 / 1024;
        let [x, y, w, h] = crop(width, height, true);
        assert!(x + w + android <= width && y + h <= height && (w as f32 * 0.75 / h as f32 - 1.0).abs() < 0.02, "{width}x{height}: {x} {y} {w} {h}");
        let [x, y, w, h] = crop(width, height, false);
        assert!(x + w + android <= width && y + h <= height, "{width}x{height}: {x} {y} {w} {h}");
        assert!((w as f32 / h as f32 - 0.75).abs() < 0.02, "{width}x{height}: {w}x{h}");
    }
    assert_eq!(crop(2560, 1440, false), [740, 0, 1080, 1440]); // The middle, when there is room.
}
