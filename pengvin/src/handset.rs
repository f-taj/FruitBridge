// SPDX-License-Identifier: GPL-3.0-or-later
// Turns the 3D phone sideways in the character's hand.
//
// Adapted from Pocket-iOS by FaZeBuns (https://github.com/FaZeBuns,
// revision 1da299c, src/victory-mods/phone_bridge.rs, GPL-3.0-or-later), itself a
// change to LarpCity (larpcity/larp, GPL-3.0-or-later). The hooked function, the
// rotation and its offsets come from there. Changed for FruitBridge in 2026-12:
// the phone is found through the game's own reference instead of a pool search,
// it turns both ways, and hooking goes through PengVIn.
use pengvin_mod::Host;
use pengvin_mod::detours::{DetourDesc, HOOK_OK};
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};

// Game build 1.0.2.1. Any other build keeps the floating window.
const TIMESTAMP: u32 = 0x6AF7_83D4;
/// Computes where an attached object goes: `(out matrix, entity, flag) -> bool`.
const ATTACHED: usize = 0x04FA_A1E0;
const ATTACHED_START: [u8; 19] = [
    0x56, 0x57, 0x53, 0x48, 0x81, 0xEC, 0x10, 0x01, 0x00, 0x00,
    0xC5, 0x78, 0x29, 0xA4, 0x24, 0x00, 0x01, 0x00, 0x00,
];
/// Finds the entity behind a script reference. Address documented by VISE (MIT).
const LOOKUP: usize = 0x0043_72D0;
const LOOKUP_START: [u8; 13] = [0x41, 0x57, 0x41, 0x56, 0x41, 0x54, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x38];

type Attached = unsafe extern "win64" fn(*mut f32, usize, u8) -> u8;
static ORIGINAL: AtomicUsize = AtomicUsize::new(0);
/// The phone in the player's hand. Only compared, never read through.
static PHONE: AtomicUsize = AtomicUsize::new(0);
/// Progress from -1 to 1, as bits: 1 is a quarter turn to the left.
static TURN: AtomicU32 = AtomicU32::new(0);
static TURNED: AtomicUsize = AtomicUsize::new(0);

pub fn install(host: Host) -> Result<u64, String> {
    if host.title_timestamp() != TIMESTAMP {
        return Err("unknown game build".into());
    }
    let mut start = [0; LOOKUP_START.len()];
    if !host.memory().read(host.title_base() + LOOKUP, &mut start) || start != LOOKUP_START {
        return Err("entity lookup differs".into());
    }
    let desc = DetourDesc {
        size: size_of::<DetourDesc>() as u32,
        flags: 0,
        target: host.title_base() + ATTACHED,
        expected: ATTACHED_START.as_ptr(),
        expected_len: ATTACHED_START.len(),
        detour: attached as *const () as usize,
        out_original: ORIGINAL.as_ptr(),
    };
    let api = host.raw().detours;
    let mut handle = 0;
    match unsafe { (api.install)(api.ctx, &raw const desc, &raw mut handle) } {
        HOOK_OK => Ok(handle),
        status => Err(format!("hook refused ({status})")),
    }
}
pub fn remove(host: Host, handle: u64) {
    PHONE.store(0, Ordering::Release);
    let api = host.raw().detours;
    unsafe { (api.remove)(api.ctx, handle) };
}

/// Remember the phone from its 16-byte script reference, or forget it.
pub fn track(host: Host, reference: Option<[u64; 2]>) -> bool {
    #[repr(align(16))]
    struct Reference([u64; 2]);
    let phone = reference.and_then(|reference| {
        let reference = Reference(reference);
        unsafe { host.memory().call_win64(host.title_base() + LOOKUP, &[reference.0.as_ptr() as u64]) }.ok()
    }).unwrap_or(0) as usize;
    PHONE.store(phone, Ordering::Release);
    phone != 0
}
pub fn tracked() -> bool { PHONE.load(Ordering::Acquire) != 0 }
pub fn set_turn(turn: f32) { TURN.store(turn.clamp(-1.0, 1.0).to_bits(), Ordering::Release) }
/// The 16 bytes of the script's reference, in hexadecimal as they lie in memory.
pub fn reference(hex: &str) -> Option<[u64; 2]> {
    if hex.len() != 32 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let half = |part: &str| u64::from_str_radix(part, 16).ok().map(u64::swap_bytes);
    Some([half(&hex[..16])?, half(&hex[16..])?])
}
/// How many times the phone was drawn turned.
pub fn turned() -> usize { TURNED.load(Ordering::Relaxed) }

/// Rotate rows 0 (right) and 2 (up) about row 1, the way the screen faces. The
/// fourth value of each row stays: the last one holds packed sector coordinates.
fn rotate(m: &mut [f32; 16], turn: f32) {
    let t = turn.abs();
    let ease = t * t * (3.0 - 2.0 * t);
    let (sin, cos) = (std::f32::consts::FRAC_PI_2 * ease * turn.signum()).sin_cos();
    let row = |i: usize| [m[i * 4], m[i * 4 + 1], m[i * 4 + 2]];
    let (right, normal, up) = (row(0), row(1), row(2));
    if ![right, normal, up, row(3)].iter().flatten().all(|v| v.is_finite()) {
        return;
    }
    for i in 0..3 {
        m[i] = cos * right[i] + sin * up[i];
        m[8 + i] = cos * up[i] - sin * right[i];
        // Centre the wide screen and bring it in front of the thumb.
        m[12 + i] += ease * (-0.028 * right[i] - 0.068 * normal[i] + 0.014 * up[i]);
    }
}

unsafe extern "win64" fn attached(out: *mut f32, entity: usize, flag: u8) -> u8 {
    let original = ORIGINAL.load(Ordering::Acquire);
    if original == 0 {
        return 0;
    }
    let original: Attached = unsafe { std::mem::transmute(original) };
    let ok = unsafe { original(out, entity, flag) };
    if ok == 0 || out.is_null() || entity == 0 || entity != PHONE.load(Ordering::Acquire) {
        return ok;
    }
    let turn = f32::from_bits(TURN.load(Ordering::Acquire));
    if turn.abs() > 0.0005 {
        rotate(unsafe { &mut *out.cast::<[f32; 16]>() }, turn);
        TURNED.fetch_add(1, Ordering::Relaxed);
    }
    ok
}

#[cfg(test)]
mod tests {
    use super::*;

    const UPRIGHT: [f32; 16] = [1., 0., 0., 7., 0., 1., 0., 8., 0., 0., 1., 9., 10., 20., 30., 5.];
    #[test]
    fn a_quarter_turn_keeps_the_screen_facing_the_same_way() {
        for (turn, side) in [(1.0, 1.0), (-1.0, -1.0)] {
            let mut m = UPRIGHT;
            rotate(&mut m, turn);
            let near = |at: usize, want: [f32; 3]| (0..3).all(|i| (m[at + i] - want[i]).abs() < 1e-5);
            assert!(near(0, [0., 0., side]) && near(4, [0., 1., 0.]) && near(8, [-side, 0., 0.]));
            assert!(near(12, [9.972, 19.932, 30.014]));
            assert_eq!([m[3], m[7], m[11], m[15]], [7., 8., 9., 5.]);
        }
    }
    #[test]
    fn a_reference_is_read_in_memory_order() {
        let hex = "0102030405060708090A0B0C0D0E0F10";
        assert_eq!(reference(hex), Some([0x0807_0605_0403_0201, 0x100F_0E0D_0C0B_0A09]));
        assert_eq!((reference(""), reference(&"+1".repeat(16))), (None, None));
    }
    #[test]
    fn upright_and_broken_matrices_are_left_alone() {
        let mut m = UPRIGHT;
        rotate(&mut m, 0.0);
        assert_eq!(m, UPRIGHT);
        m[5] = f32::NAN;
        let before = m;
        rotate(&mut m, 1.0);
        assert!(m.iter().zip(before).all(|(a, b)| a.to_bits() == b.to_bits()));
    }
}
