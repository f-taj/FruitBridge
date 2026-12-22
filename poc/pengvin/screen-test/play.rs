//! The large Android window: while it is open, the keyboard, mouse and controller
//! belong to Android. This file only translates input; the bridge owns the mode.
use pengvin_mod::input::*;
use std::time::{Duration, Instant};

/// Packets on the virtual provider's gesture link, next to the touch actions.
pub const KEY: u16 = 7;
pub const PAD: u16 = 8;
pub const MODE: u16 = 9;
/// Hold both sticks this long to leave with a controller. Long enough that a
/// game using the same buttons does not close the window.
pub const LEAVE_AFTER: Duration = Duration::from_secs(4);
const STICKS: u32 = PAD_LEFT_THUMB | PAD_RIGHT_THUMB;

/// Windows virtual key to Linux input code.
pub fn key_code(vk: u8) -> Option<u16> {
    const LETTERS: [u16; 26] = [30, 48, 46, 32, 18, 33, 34, 35, 23, 36, 37, 38, 50, 49, 24, 25, 16, 19, 31, 20, 22, 47, 17, 45, 21, 44];
    const NUMPAD: [u16; 10] = [82, 79, 80, 81, 75, 76, 77, 71, 72, 73];
    Some(match vk {
        b'A'..=b'Z' => LETTERS[usize::from(vk - b'A')],
        b'0' => 11,
        b'1'..=b'9' => u16::from(vk - b'1') + 2,
        0x60..=0x69 => NUMPAD[usize::from(vk - 0x60)],
        0x70..=0x79 => u16::from(vk - 0x70) + 59, // F1 to F10
        0x7A => 87,
        0x7B => 88,
        0x08 => 14,  // Backspace
        0x09 => 15,  // Tab
        0x0D => 28,  // Enter
        0x14 => 58,  // Caps Lock
        0x1B => 1,   // Escape
        0x20 => 57,  // Space
        0x21 => 104, // Page Up
        0x22 => 109, // Page Down
        0x23 => 107, // End
        0x24 => 102, // Home
        0x25 => 105, // Left
        0x26 => 103, // Up
        0x27 => 106, // Right
        0x28 => 108, // Down
        0x2D => 110, // Insert
        0x2E => 111, // Delete
        0x6A => 55,
        0x6B => 78,
        0x6D => 74,
        0x6E => 83,
        0x6F => 98,
        0x10 | 0xA0 => 42, // Shift
        0xA1 => 54,
        0x11 | 0xA2 => 29, // Control
        0xA3 => 97,
        0x12 | 0xA4 => 56, // Alt
        0xA5 => 100,
        0xBA => 39,
        0xBB => 13,
        0xBC => 51,
        0xBD => 12,
        0xBE => 52,
        0xBF => 53,
        0xC0 => 41,
        0xDB => 26,
        0xDC => 43,
        0xDD => 27,
        0xDE => 40,
        0xE2 => 86,
        _ => return None,
    })
}

/// Buttons, the four stick axes and both triggers, as sent to the provider.
pub type PadState = [u16; 7];

pub fn pad_state(pad: &Pad) -> PadState {
    let stick = |v: f32| (v.clamp(-1.0, 1.0) * 32767.0) as i16 as u16;
    let trigger = |v: f32| (v.clamp(0.0, 1.0) * 255.0) as u16;
    [
        (pad.buttons & PAD_ALL_BUTTONS) as u16,
        // Android counts downwards; the host counts upwards.
        stick(pad.left_x), stick(-pad.left_y), stick(pad.right_x), stick(-pad.right_y),
        trigger(pad.left_trigger), trigger(pad.right_trigger),
    ]
}

/// One controller's way into Android.
#[derive(Default)]
pub struct Pads {
    slot: Option<u32>,
    sent: PadState,
    sent_at: Option<Instant>,
    sticks_since: Option<Instant>,
    /// Sticks still held after leaving: keep them away from the game.
    pub draining: bool,
}

impl Pads {
    pub fn new(draining: bool) -> Self {
        Self { draining, ..Self::default() }
    }
    /// Follow the controller in use, and report whether to leave the window.
    pub fn leaving(&mut self, slot: u32, buttons: u32, now: Instant) -> bool {
        if self.slot != Some(slot) {
            return false;
        }
        if buttons & STICKS != STICKS {
            self.sticks_since = None;
            return false;
        }
        now.duration_since(*self.sticks_since.get_or_insert(now)) >= LEAVE_AFTER
    }
    /// The changed fields to send now, if this controller has news.
    pub fn news(&mut self, slot: u32, state: PadState, now: Instant) -> Option<Vec<[u16; 3]>> {
        if self.slot != Some(slot) {
            // Another controller takes over once it is used and this one rests.
            let near = |v: u16| (v as i16).unsigned_abs() < 8000;
            let rests = |s: &PadState| s[0] == 0 && s[1..5].iter().all(|&v| near(v)) && s[5..].iter().all(|&v| v < 40);
            if self.slot.is_some() && (rests(&state) || !rests(&self.sent)) {
                return None;
            }
            self.slot = Some(slot);
            self.sent_at = None;
        }
        let first = self.sent_at.is_none();
        let recent = self.sent_at.is_some_and(|at| now.duration_since(at) < Duration::from_millis(8));
        if !first && (state == self.sent || (recent && state[0] == self.sent[0])) {
            return None;
        }
        Some((0..7).filter(|&i| first || state[i] != self.sent[i]).map(|i| [PAD, i as u16, state[i]]).collect())
    }
    pub fn delivered(&mut self, state: PadState, now: Instant) {
        self.sent = state;
        self.sent_at = Some(now);
    }
    pub fn follows(&self, slot: u32) -> bool {
        self.slot == Some(slot)
    }
    pub fn holds_sticks(buttons: u32) -> bool {
        buttons & STICKS != 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_map_to_distinct_codes() {
        for (vk, code) in [(b'W', 17), (b'A', 30), (b'S', 31), (b'D', 32), (b'M', 50), (b'Z', 44), (b'1', 2), (b'0', 11), (0x7B, 88)] {
            assert_eq!(key_code(vk), Some(code));
        }
        let mut codes: Vec<_> = (0..=255).filter(|vk| !(0x10..=0x12).contains(vk)).filter_map(key_code).collect();
        let count = codes.len();
        codes.sort_unstable();
        codes.dedup();
        assert_eq!(codes.len(), count);
        assert!(codes.iter().all(|&c| c > 0 && c < 128));
    }
    #[test]
    fn leaving_needs_both_sticks_for_four_seconds() {
        let (mut pads, t) = (Pads::default(), Instant::now());
        let at = |ms| t + Duration::from_millis(ms);
        assert!(pads.news(0, PadState::default(), t).is_some());
        assert!(!pads.leaving(0, STICKS, at(0)));
        assert!(!pads.leaving(0, STICKS, at(3900)));
        assert!(!pads.leaving(0, PAD_LEFT_THUMB, at(3950)));
        assert!(!pads.leaving(0, STICKS, at(4000)));
        assert!(!pads.leaving(0, STICKS, at(7990)));
        assert!(pads.leaving(0, STICKS | PAD_A, at(8000)));
    }
    #[test]
    fn a_pad_sends_changes_and_ends_on_the_last_value() {
        let (mut pads, t) = (Pads::default(), Instant::now());
        let at = |ms| t + Duration::from_millis(ms);
        let state = |x: f32, buttons| pad_state(&Pad { left_x: x, left_y: 1.0, buttons, ..Default::default() });
        assert_eq!(state(1.0, PAD_A), [4, 32767, 32769, 0, 0, 0, 0]);
        assert_eq!(pads.news(0, state(0.0, 0), t).unwrap().len(), 7);
        pads.delivered(state(0.0, 0), t);
        assert!(pads.news(0, state(0.5, 0), at(3)).is_none());
        assert_eq!(pads.news(0, state(0.5, 0), at(9)), Some(vec![[PAD, 1, 16383]]));
        // Undelivered news is offered again; buttons never wait.
        assert!(pads.news(0, state(0.5, 0), at(10)).is_some());
        assert_eq!(pads.news(0, state(0.0, PAD_A), at(3)), Some(vec![[PAD, 0, 4]]));
        // An idle second controller does not interfere.
        assert!(pads.news(1, PadState::default(), at(50)).is_none());
    }
}
