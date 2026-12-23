use std::io::{self, Read, Write};
use std::net::TcpStream;
use std::process::ChildStdin;
use std::thread::{self, JoinHandle};

use crate::config::PORT;

pub fn connect_video() -> io::Result<TcpStream> {
    let socket = TcpStream::connect(("127.0.0.1", PORT))?;

    socket.set_nodelay(true)?;

    println!("[Transport] Video socket connected");

    Ok(socket)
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
