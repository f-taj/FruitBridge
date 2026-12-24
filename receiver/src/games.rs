//! Whether some games draw with Vulkan. Google's list makes them do it, through
//! ANGLE. Unless the emulator starts for it (see `Emulator::start`) that can block all
//! of Android's graphics: Minecraft did when it was opened again, and then no other
//! app drew anything either. So they use Android's own OpenGL, unless the player
//! wants to try. Other apps choose themselves.
use std::path::PathBuf;
use std::thread;

use crate::notes::shell;

/// `config_angleAllowList` of Google's Android 16 for the emulator.
const LISTED: [&str; 13] = [
    "com.dreamgames.royalmatch",
    "com.dts.freefiremax",
    "com.dxx.firenow",
    "com.gramgames.mergedragons",
    "com.ludo.king",
    "com.mojang.minecraftpe",
    "com.my.defense",
    "com.nintendo.zaka",
    "com.os.airforce",
    "com.playrix.fishdomdd.gplay",
    "io.teslatech.callbreak",
    "jp.konami.prospia",
    "net.peakgames.toonblast",
];

/// For the next time that a game is opened. Goes on by itself: Android answers slowly
/// while it starts.
pub fn set(adb: PathBuf, vulkan: bool) {
    thread::spawn(move || {
        let done = shell(&adb, &line(vulkan)).output().is_ok_and(|out| out.status.success());
        println!("[Virtual] Games use {}{}", if vulkan { "Vulkan" } else { "OpenGL" }, if done { "" } else { ": not set" });
    });
}

fn line(vulkan: bool) -> String {
    const NAMES: &str = "angle_gl_driver_selection_pkgs";
    const VALUES: &str = "angle_gl_driver_selection_values";
    if vulkan {
        return format!("settings delete global {NAMES}; settings delete global {VALUES}");
    }
    // The values first: names without them mean nothing.
    format!("settings put global {VALUES} {}; settings put global {NAMES} {}", ["native"; LISTED.len()].join(","), LISTED.join(","))
}

#[test]
fn every_listed_game_gets_a_value() {
    let words: Vec<String> = line(false).split([' ', ';']).map(str::to_string).collect();
    let lists: Vec<usize> = words.iter().filter(|word| word.contains(',')).map(|word| word.split(',').count()).collect();
    assert_eq!(lists, [LISTED.len(); 2]);
    assert!(!line(true).contains("put"));
}
