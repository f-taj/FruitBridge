use std::io::{self, Read, Write};
use std::net::TcpStream;
use std::process::ChildStdin;
use std::sync::atomic::{AtomicU32, Ordering};
use std::thread::{self, JoinHandle};

use crate::config::PORT;

pub fn connect_video() -> io::Result<TcpStream> {
    let socket = TcpStream::connect(("127.0.0.1", PORT))?;

    socket.set_nodelay(true)?;

    println!("[Transport] Video socket connected");

    Ok(socket)
}

/// Width in the high half, height in the low one.
pub static VIDEO_SIZE: AtomicU32 = AtomicU32::new(0);

/// Reads the picture size from an H.264 sequence parameter set (after its start
/// code). It changes when the phone turns.
fn sps_size(nal: &[u8]) -> Option<(u32, u32)> {
    let mut bytes = Vec::with_capacity(nal.len());
    for &byte in nal.get(1..)? {
        // Drop the byte that keeps start codes out of the payload.
        if byte != 3 || !bytes.ends_with(&[0, 0]) {
            bytes.push(byte);
        }
    }
    let mut at = 0;
    let mut bit = || -> Option<u32> {
        let value = bytes.get(at / 8)? >> (7 - at % 8) & 1;
        at += 1;
        Some(value.into())
    };
    let mut profile = 0;
    for i in 0..24 {
        let value = bit()?;
        if i < 8 {
            profile = profile << 1 | value;
        }
    }
    // Exp-Golomb, unsigned.
    fn ue(bit: &mut impl FnMut() -> Option<u32>) -> Option<u32> {
        let mut zeros = 0;
        while bit()? == 0 {
            zeros += 1;
            if zeros > 31 {
                return None;
            }
        }
        (0..zeros).try_fold(1u32, |value, _| Some(value << 1 | bit()?))?.checked_sub(1)
    }
    ue(&mut bit)?;
    let mut chroma = 1;
    if matches!(profile, 100 | 110 | 122 | 244 | 44 | 83 | 86 | 118 | 128) {
        chroma = ue(&mut bit)?;
        if chroma == 3 {
            bit()?;
        }
        ue(&mut bit)?;
        ue(&mut bit)?;
        bit()?;
        if bit()? == 1 {
            return None; // Scaling lists: phones do not send them.
        }
    }
    ue(&mut bit)?;
    match ue(&mut bit)? {
        0 => {
            ue(&mut bit)?;
        }
        1 => return None,
        _ => {}
    }
    ue(&mut bit)?;
    bit()?;
    let width = (ue(&mut bit)? + 1) * 16;
    let units = ue(&mut bit)? + 1;
    let frames_only = bit()?;
    if frames_only == 0 {
        bit()?;
    }
    let height = units * 16 * (2 - frames_only);
    bit()?;
    let (mut across, mut down) = (0, 0);
    if bit()? == 1 {
        across = ue(&mut bit)? + ue(&mut bit)?;
        down = ue(&mut bit)? + ue(&mut bit)?;
    }
    let step = if chroma == 0 { 1 } else { 2 };
    let width = width.checked_sub(across * step)?;
    let height = height.checked_sub(down * step * (2 - frames_only))?;
    (width > 0 && height > 0 && width < 65536 && height < 65536).then_some((width, height))
}

/// An H.264 access unit delimiter. FFmpeg otherwise holds each picture until the
/// next one starts, which costs a whole frame of delay.
const PICTURE_END: [u8; 6] = [0, 0, 0, 1, 9, 0xf0];
const MAX_PACKET: usize = 8 << 20;

/// Reads scrcpy packets (flags and time, size, H.264 bytes) and marks where each
/// picture ends. Returns the number of H.264 bytes at the end of the stream.
fn forward(mut socket: impl Read, mut decoder: impl Write) -> io::Result<u64> {
    let mut packet = Vec::new();
    let mut transferred = 0u64;
    let mut header = [0u8; 12];
    let mut carried = 0;
    loop {
        match socket.read_exact(&mut header[carried..]) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::UnexpectedEof => return Ok(transferred),
            Err(error) => return Err(error),
        }
        carried = 0;
        let mut start = [0u8; 4];
        socket.read_exact(&mut start)?;
        // The top bit is set for codec settings, and in newer servers for a size
        // notice that has no payload. H.264 bytes begin with a start code.
        let special = header[0] & 0x80 != 0;
        if special && start != [0, 0, 0, 1] {
            header[..4].copy_from_slice(&start);
            carried = 4;
            continue;
        }
        let size = u32::from_be_bytes(header[8..].try_into().unwrap()) as usize;
        if !(4..=MAX_PACKET).contains(&size) {
            return Err(io::Error::other("Unexpected video packet"));
        }
        packet.resize(size, 0);
        packet[..4].copy_from_slice(&start);
        socket.read_exact(&mut packet[4..])?;
        if packet[4] & 31 == 7 {
            let end = packet[4..].windows(3).position(|w| w == [0, 0, 1]).map_or(size, |n| n + 4);
            if let Some((width, height)) = sps_size(&packet[4..end]) {
                VIDEO_SIZE.store(width << 16 | height, Ordering::Release);
                println!("[Video] {width}x{height}");
            }
        }
        // Settings (SPS, type 7) belong to the picture that follows them.
        if packet[4] & 31 != 7 || !special {
            packet.extend_from_slice(&PICTURE_END);
        }
        decoder.write_all(&packet)?;
        transferred += size as u64;
    }
}

pub fn forward_video(socket: TcpStream, decoder: ChildStdin) -> JoinHandle<io::Result<u64>> {
    thread::spawn(move || {
        let result = forward(socket, decoder);
        if let Err(error) = &result {
            eprintln!("[Transport] {error}");
        }
        result
    })
}

#[test]
fn pictures_are_marked_and_notices_skipped() {
    let packet = |flags: u8, body: &[u8]| {
        let mut bytes = vec![flags, 0, 0, 0, 0, 0, 0, 1];
        bytes.extend((body.len() as u32).to_be_bytes());
        bytes.extend(body);
        bytes
    };
    let (settings, picture) = ([0, 0, 0, 1, 0x67, 5], [0, 0, 0, 1, 0x65, 7, 8]);
    let mut stream = vec![0x80, 0, 0, 0, 0, 0, 1, 0xd0, 0, 0, 4, 0]; // A size notice.
    stream.extend(packet(0x80, &settings));
    stream.extend(packet(0x40, &picture));
    stream.extend(packet(0, &picture));
    let mut out = Vec::new();
    assert_eq!(forward(&stream[..], &mut out).unwrap(), 20);
    let marked = [&picture[..], &PICTURE_END].concat();
    assert_eq!(out, [&settings[..], &marked, &marked].concat());
    assert!(forward(&packet(0, &[0; 2])[..], Vec::new()).is_err());
}

#[test]
fn sizes_come_from_the_stream() {
    // Written by x264 for these sizes.
    for (nal, size) in [
        (&[103, 66, 192, 31, 217, 1, 208, 32, 108, 4, 64, 0, 0, 3, 0, 64, 0, 0, 12, 131, 198, 12, 146][..], (464, 1024)),
        (&[103, 100, 0, 31, 172, 217, 64, 64, 14, 236, 4, 64, 0, 0, 3, 0, 64, 0, 0, 12, 131, 198, 12, 101, 128][..], (1024, 464)),
        (&[103, 77, 64, 31, 236, 160, 72, 4, 13, 128, 136, 0, 0, 3, 0, 8, 0, 0, 3, 1, 144, 120, 193, 140, 176][..], (576, 1024)),
        (&[103, 100, 0, 31, 172, 217, 65, 208, 32, 122, 240, 17, 0, 0, 3, 0, 1, 0, 0, 3, 0, 50, 15, 24, 49, 150][..], (462, 1024)),
    ] {
        assert_eq!(sps_size(nal), Some(size));
    }
    assert_eq!(sps_size(&[0x67, 66]), None);
}
