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

pub fn forward_video(
    mut socket: TcpStream,
    mut decoder: ChildStdin,
) -> JoinHandle<io::Result<u64>> {
    thread::spawn(move || {
        let mut buffer = [0u8; 65536];
        let mut transferred = 0u64;

        loop {
            let count = socket.read(&mut buffer)?;

            if count == 0 {
                break;
            }

            decoder.write_all(&buffer[..count])?;

            transferred += count as u64;
        }

        Ok(transferred)
    })
}
