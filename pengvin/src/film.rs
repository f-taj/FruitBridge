//! The game's picture for Android's cameras. PengVIn hands it over after the
//! frame is on its way: nothing here waits for the graphics card.
use std::time::{Duration, Instant};

use pengvin_mod::Host;

use crate::meeting::{SHOWN, crop, slots::Slots};

const INTERVAL: Duration = Duration::from_millis(33);
/// How long to wait for a picture that was asked for.
const ABANDON: Duration = Duration::from_secs(1);

#[derive(Default)]
pub struct Film {
    /// The one picture that is asked for.
    asked: Option<(u32, Instant)>,
    last: Option<Instant>,
    number: u32,
    small: Vec<u8>,
}

struct Taken<'a> {
    number: u32,
    wanted: u32,
    small: &'a mut Vec<u8>,
    good: bool,
}

unsafe extern "C" fn take(
    user: usize, number: u32, width: u32, height: u32, _: bool, _: *const [u32; 4], rgba: *const u8, length: usize,
) {
    let taken = unsafe { &mut *(user as *mut Taken) };
    taken.number = number;
    // Other mods share the capture: only what was asked for is ours.
    if number == taken.wanted && !rgba.is_null() {
        let from = unsafe { std::slice::from_raw_parts(rgba, length) };
        taken.good = shrink(from, width as usize, height as usize, taken.small);
    }
}

/// To the size of the camera's picture. Four samples for each point keep edges calm.
fn shrink(from: &[u8], width: usize, height: usize, to: &mut Vec<u8>) -> bool {
    let (w, h) = (SHOWN.0 as usize, SHOWN.1 as usize);
    if width < 2 || height < 2 || from.len() < width * height * 4 {
        return false;
    }
    to.resize(w * h * 4, 255);
    let columns: Vec<[usize; 2]> = (0..w).map(|x| [1, 3].map(|part| (4 * x + part) * width / (4 * w) * 4)).collect();
    for (y, line) in to.chunks_exact_mut(w * 4).enumerate() {
        let rows = [1, 3].map(|part| (4 * y + part) * height / (4 * h) * width * 4);
        for (point, column) in line.chunks_exact_mut(4).zip(&columns) {
            for c in 0..3 {
                let sum: u32 = rows.iter().flat_map(|row| column.iter().map(move |x| row + x + c)).map(|at| u32::from(from[at])).sum();
                point[c] = (sum / 4) as u8;
            }
        }
    }
    true
}

impl Film {
    pub fn tick(&mut self, host: Host, lens: u8, camera: &Slots) {
        if lens == 0 {
            self.asked = None;
            return;
        }
        let gpu = host.gpu_ext();
        if let Some((wanted, since)) = self.asked {
            let mut taken = Taken { number: 0, wanted, small: &mut self.small, good: false };
            let any = unsafe { gpu.card_grab_take_cropped_raw(take, &raw mut taken as usize) };
            let (number, good) = (taken.number, taken.good);
            if any && good {
                camera.publish(&self.small);
            }
            if (any && number == wanted) || since.elapsed() > ABANDON {
                self.asked = None;
            }
        }
        if self.asked.is_none() && self.last.is_none_or(|last| last.elapsed() >= INTERVAL) {
            // Far from the numbers of other mods, which usually count from 1.
            self.number = if self.number == 0 { 0x4000_0000 | std::process::id() << 8 } else { self.number.wrapping_add(1).max(1) };
            // The first one only tells how large the game's picture is.
            let part = gpu.card_grab_last_extent().map(|(width, height)| crop(width, height));
            gpu.card_grab_request_cropped(self.number, part);
            let now = Instant::now();
            (self.asked, self.last) = (Some((self.number, now)), Some(now));
        }
    }

    pub fn close(&mut self, _: Host) {
        self.asked = None;
    }
}

#[test]
fn a_picture_is_made_smaller() {
    let (w, h) = (1080, 1440);
    let from: Vec<u8> = (0..w * h).flat_map(|i| if i % w < w / 2 { [200, 0, 0, 255] } else { [0, 0, 100, 255] }).collect();
    let mut to = Vec::new();
    assert!(shrink(&from, w, h, &mut to) && to.len() == 360 * 480 * 4);
    assert_eq!((&to[..4], &to[359 * 4..360 * 4]), (&[200, 0, 0, 255][..], &[0, 0, 100, 255][..]));
    assert!(!shrink(&from[..8], w, h, &mut to));
}
