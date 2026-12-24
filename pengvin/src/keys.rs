//! From the game's Windows key numbers to Linux input codes, for Android.

pub fn code(vk: u8) -> Option<u16> {
    const LETTERS: [u16; 26] = [30, 48, 46, 32, 18, 33, 34, 35, 23, 36, 37, 38, 50, 49, 24, 25, 16, 19, 31, 20, 22, 47, 17, 45, 21, 44];
    const NUMPAD: [u16; 10] = [82, 79, 80, 81, 75, 76, 77, 71, 72, 73];
    Some(match vk {
        b'A'..=b'Z' => LETTERS[usize::from(vk - b'A')],
        b'0' => 11,
        b'1'..=b'9' => u16::from(vk - b'1') + 2,
        0x60..=0x69 => NUMPAD[usize::from(vk - 0x60)],
        0x70..=0x79 => u16::from(vk - 0x70) + 59, // F1 to F10.
        0x7A => 87,
        0x7B => 88,
        0x08 => 14,        // Backspace.
        0x09 => 15,        // Tab.
        0x0D => 28,        // Enter.
        0x14 => 58,        // Caps Lock.
        0x1B => 1,         // Escape.
        0x20 => 57,        // Space.
        0x21 => 104,       // Page Up.
        0x22 => 109,       // Page Down.
        0x23 => 107,       // End.
        0x24 => 102,       // Home.
        0x25 => 105,       // Left.
        0x26 => 103,       // Up.
        0x27 => 106,       // Right.
        0x28 => 108,       // Down.
        0x2D => 110,       // Insert.
        0x2E => 111,       // Delete.
        0x6A => 55,
        0x6B => 78,
        0x6D => 74,
        0x6E => 83,
        0x6F => 98,
        0x10 | 0xA0 => 42, // Shift.
        0xA1 => 54,
        0x11 | 0xA2 => 29, // Control.
        0xA3 => 97,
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
        _ => return None, // Alt and the desktop's own keys stay with the desktop.
    })
}

#[test]
fn every_key_is_another_code() {
    // Shift and Control have a number for either side and one for both.
    let mut codes: Vec<_> = (0..=255).filter(|vk| !matches!(vk, 0x10 | 0x11)).filter_map(code).collect();
    let count = codes.len();
    codes.sort_unstable();
    codes.dedup();
    assert_eq!(codes.len(), count);
    assert!(codes.iter().all(|&code| code > 0 && code < 128));
}
