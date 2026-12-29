//! A phone on the same Wi-Fi, through Android's own Wireless debugging (Android 11
//! and newer). ADB finds it, keeps its key and encrypts the connection. The player
//! pairs it once with the code that the phone shows.
use std::io;
use std::net::TcpStream;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crate::input::{Android, Button, Message, Touch};
use crate::usb::Tool;
use crate::{os, pause, stopping};

/// One line for each paired phone: ADB's name for it. The player can add a phone's
/// address too, "192.168.1.20:5555", for a network where phones cannot be found.
const KNOWN: &str = "wireless";
const CONNECT: &str = "_adb-tls-connect._tcp";
const PAIRING: &str = "_adb-tls-pairing._tcp";

/// What the mod shows while the player pairs a phone.
#[derive(Clone, Copy)]
pub enum Step {
    Working = 1,
    Paired,
    Refused,
    NotFound,
}

/// A phone that ADB has found on the network: its name and its address.
fn services(list: &str, kind: &str) -> Vec<(String, String)> {
    let mut found = Vec::new();
    for line in list.lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        let Some(at) = words.iter().position(|word| word.trim_end_matches('.') == kind) else { continue };
        if let Some(address) = words[at + 1..].iter().find(|word| word.parse::<std::net::SocketAddr>().is_ok()) {
            found.push((words[..at].join(" "), address.to_string()));
        }
    }
    found
}

/// ADB's connections: the name of each, and whether it can be used.
fn devices(list: &str) -> Vec<(&str, &str)> {
    list.lines().filter_map(|line| line.rsplit_once('\t')).map(|(name, state)| (name.trim(), state.trim())).collect()
}

/// The name in ADB's answer "Successfully paired to 192.168.1.20:40000 [guid=adb-1234-abcd]".
fn paired(answer: &str) -> Option<&str> {
    let (_, rest) = answer.split_once("Successfully paired")?;
    Some(rest.split_once("[guid=").and_then(|(_, name)| name.split(']').next()).unwrap_or(""))
}

fn answers(address: &str) -> bool {
    address.parse().is_ok_and(|address| TcpStream::connect_timeout(&address, Duration::from_secs(2)).is_ok())
}

/// Whether ADB's name for a phone on the network is this remembered one. ADB can add its
/// kind, and a number if the network still knows it from before: "adb-1234-abcd (2)._adb-tls-connect._tcp".
fn is(name: &str, known: &str) -> bool {
    let plain = |name: &str| {
        let name = name.split(&format!(".{CONNECT}")).next().unwrap_or(name).trim();
        let number = name.strip_suffix(')').and_then(|name| name.rsplit_once(" (")).filter(|(_, number)| number.parse::<u32>().is_ok());
        number.map_or(name, |(name, _)| name).to_string()
    };
    !known.is_empty() && plain(name) == plain(known)
}

fn known() -> Vec<String> {
    let text = os::home().ok().and_then(|home| std::fs::read_to_string(home.join(KNOWN)).ok()).unwrap_or_default();
    text.lines().map(|line| line.trim().to_string()).filter(|line| !line.is_empty() && !line.starts_with('#')).collect()
}

fn keep(name: &str) -> io::Result<()> {
    let mut all = known();
    if name.is_empty() || all.iter().any(|other| other == name) {
        return Ok(());
    }
    all.push(name.into());
    std::fs::write(os::home()?.join(KNOWN), all.join("\n") + "\n")
}

/// Looks for a paired phone on the network, and pairs one.
#[derive(Default)]
pub struct Finder {
    /// The addresses that this program has connected to: they are the player's phone.
    ours: Vec<String>,
    /// Phones paired since the start, for when they could not be written down.
    paired: Vec<String>,
    tried: Option<Instant>,
}

impl Finder {
    /// A phone that is connected without a cable. None yet: tries to connect one.
    pub fn find(&mut self, adb: &Tool) -> Option<String> {
        if let Some(name) = self.connected(adb, true) {
            return Some(name);
        }
        // ADB connects by itself to a paired phone that it sees. Not always, so help it.
        if self.tried.is_some_and(|at| at.elapsed() < Duration::from_secs(6)) {
            return None;
        }
        self.tried = Some(Instant::now());
        let known = self.known();
        if known.is_empty() {
            return None;
        }
        let seen = adb.ask_for(&["mdns", "services"], Duration::from_secs(5)).unwrap_or_default();
        let seen = services(&seen, CONNECT).into_iter().filter(|(name, _)| known.iter().any(|known| is(name, known))).map(|(_, address)| address);
        for address in seen.chain(known.iter().filter(|line| line.parse::<std::net::SocketAddr>().is_ok()).cloned()) {
            if stopping() {
                break;
            }
            // It says "connected" or "failed", and ends well either way.
            if adb.ask_for(&["connect", &address], Duration::from_secs(5)).is_ok_and(|answer| answer.contains("connected to")) {
                self.ours.push(address);
                // It says so before the two know each other.
                for _ in 0..8 {
                    if let Some(name) = self.connected(adb, false) {
                        return Some(name);
                    }
                    pause(Duration::from_millis(250));
                }
            }
        }
        None
    }

    /// One that can be used now. What is left over from before the phone went away
    /// would stop a new connection: `clean` removes it.
    fn connected(&self, adb: &Tool, clean: bool) -> Option<String> {
        let list = adb.ask_for(&["devices"], Duration::from_secs(5)).ok()?;
        let known = self.known();
        for (name, state) in devices(&list) {
            // Emulators and other things on the network are not the player's phone, nor
            // is a phone that somebody uses with the same ADB for something else.
            if !(name.contains(CONNECT) && known.iter().any(|known| is(name, known))) && !self.ours.iter().any(|ours| ours == name) {
                continue;
            }
            if state == "device" {
                return Some(name.into());
            }
            if clean && state == "offline" {
                let _ = adb.ask_for(&["disconnect", name], Duration::from_secs(3));
            }
        }
        None
    }

    fn known(&self) -> Vec<String> {
        known().into_iter().chain(self.paired.iter().cloned()).collect()
    }

    /// Pairs the phone that shows this code now.
    pub fn pair(&mut self, adb: &Tool, code: &str) -> Step {
        let end = Instant::now() + Duration::from_secs(12);
        while !stopping() && Instant::now() < end {
            let list = adb.ask_for(&["mdns", "services"], Duration::from_secs(5)).unwrap_or_default();
            let found = services(&list, PAIRING);
            // A phone with a VPN or two networks is found at each of its addresses, and ADB
            // says the same for a dead one as for a wrong code: only those that answer count.
            let mut answered = false;
            for (shown, address) in found.iter().filter(|(_, address)| answers(address)) {
                answered = true;
                let answer = adb.ask_for(&["pair", address, code], Duration::from_secs(10)).unwrap_or_default();
                if let Some(name) = paired(&answer) {
                    // An ADB that does not say it: phones use the same name for both.
                    let name = if name.is_empty() { shown } else { name };
                    self.paired.push(name.into());
                    if let Err(error) = keep(name) {
                        println!("[Wi-Fi] The phone is not remembered: {error}");
                    }
                    self.tried = None;
                    println!("[Wi-Fi] Paired");
                    return Step::Paired;
                }
            }
            if answered {
                println!("[Wi-Fi] The phone did not accept the code");
                return Step::Refused;
            }
            pause(Duration::from_millis(500));
        }
        println!("[Wi-Fi] No phone shows a pairing code");
        Step::NotFound
    }
}

/// Takes the code from the mod while no phone is connected.
pub struct Codes(pub mpsc::Sender<String>);

impl Android for Codes {
    fn size(&self) -> (i32, i32) {
        (0, 0)
    }
    fn touch(&mut self, _: Touch, _: i32, _: i32) -> io::Result<()> {
        Ok(())
    }
    fn press(&mut self, _: Button) -> io::Result<()> {
        Ok(())
    }
    fn message(&mut self, message: Message) {
        if let Message::Pair(code) = message
            && code.len() == 6
            && code.bytes().all(|digit| digit.is_ascii_digit())
        {
            let _ = self.0.send(code);
        }
    }
}

/// Notices a phone that left the network. Its connection can stay open for many
/// minutes, with a picture that stands still.
pub struct Pulse {
    pub lost: Arc<AtomicBool>,
    stop: Arc<Mutex<bool>>,
    worker: Option<JoinHandle<()>>,
}

impl Pulse {
    pub fn start(adb: Tool) -> Self {
        let (lost, stop) = (Arc::new(AtomicBool::new(false)), Arc::new(Mutex::new(false)));
        let (gone, over) = (Arc::clone(&lost), Arc::clone(&stop));
        let worker = thread::spawn(move || {
            let mut missed = 0;
            let ended = || *over.lock().unwrap();
            while !ended() && missed < 2 {
                thread::park_timeout(Duration::from_secs(3));
                if ended() {
                    break;
                }
                let alive = adb.ask_until(&["shell", "-T", "true"], Duration::from_secs(4), ended).is_ok();
                missed = if alive { 0 } else { missed + 1 };
            }
            if missed >= 2 && !ended() {
                gone.store(true, Ordering::Release);
                // Ends all that still waits for the phone.
                adb.drop_connection();
            }
        });
        Self { lost, stop, worker: Some(worker) }
    }
}

impl Drop for Pulse {
    fn drop(&mut self) {
        *self.stop.lock().unwrap() = true;
        if let Some(worker) = self.worker.take() {
            worker.thread().unpark();
            let _ = worker.join();
        }
    }
}

#[test]
fn adbs_lists_are_read() {
    let list = "List of discovered mdns services\nadb-R5CT-ab12cd\t_adb-tls-connect._tcp\t192.168.1.20:37099\nadb-R5CT-ab12cd (2)\t_adb-tls-pairing._tcp.\t192.168.1.20:41000\nadb-x\t_adb._tcp\t10.0.0.2:5555\nadb-y\t_adb-tls-connect._tcp\n";
    assert_eq!(services(list, CONNECT), [("adb-R5CT-ab12cd".into(), "192.168.1.20:37099".into())]);
    assert_eq!(services(list, PAIRING), [("adb-R5CT-ab12cd (2)".into(), "192.168.1.20:41000".into())]);
    let list = "List of devices attached\nadb-R5CT-ab12cd (2)._adb-tls-connect._tcp\tdevice\nemulator-5554\toffline\n\n";
    assert_eq!(devices(list), [("adb-R5CT-ab12cd (2)._adb-tls-connect._tcp", "device"), ("emulator-5554", "offline")]);
}

#[test]
fn only_remembered_phones_count() {
    let known = "adb-R5CT-ab12cd";
    for name in ["adb-R5CT-ab12cd", "adb-R5CT-ab12cd (2)", "adb-R5CT-ab12cd._adb-tls-connect._tcp", "adb-R5CT-ab12cd (12)._adb-tls-connect._tcp."] {
        assert!(is(name, known), "{name}");
    }
    for name in ["adb-R5CT-ab12ce._adb-tls-connect._tcp", "adb-R5CT-ab12cd (x)", "adb-R5CT", ""] {
        assert!(!is(name, known), "{name}");
    }
    assert!(!is("", ""));
}

#[test]
fn a_paired_phone_gives_its_name() {
    assert_eq!(paired("Enter pairing code: Successfully paired to 192.168.1.20:41000 [guid=adb-R5CT-ab12cd]"), Some("adb-R5CT-ab12cd"));
    assert_eq!(paired("Failed: Wrong password or connection was dropped."), None);
}

#[test]
fn a_dead_address_is_not_a_phone() {
    let phone = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = phone.local_addr().unwrap().to_string();
    assert!(answers(&address));
    assert!(!answers("127.0.0.1:1") && !answers("nonsense"));
}
