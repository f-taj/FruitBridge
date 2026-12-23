use std::io::{self, Read, Write};
use std::net::TcpStream;
use std::time::{Duration, Instant};

use crate::config::PORT;

pub const ACTION_DOWN: u8 = 0;
pub const ACTION_UP: u8 = 1;
pub const ACTION_MOVE: u8 = 2;

pub struct ControlChannel {
    socket: TcpStream,
}

impl ControlChannel {
    pub fn connect() -> io::Result<Self> {
        Self::connect_port(PORT)
    }

    pub fn connect_port(port: u16) -> io::Result<Self> {
        let socket = TcpStream::connect_timeout(
            &std::net::SocketAddr::from(([127, 0, 0, 1], port)),
            Duration::from_secs(2),
        )?;

        Self::configure(socket)
    }

    pub fn connect_with_readiness_byte(port: u16) -> io::Result<Self> {
        let address = std::net::SocketAddr::from(([127, 0, 0, 1], port));
        let deadline = Instant::now() + Duration::from_secs(2);
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "Virtual scrcpy control socket did not become ready",
                ));
            }
            let attempt = TcpStream::connect_timeout(&address, remaining).and_then(|mut socket| {
                socket.set_read_timeout(Some(
                    deadline
                        .saturating_duration_since(Instant::now())
                        .max(Duration::from_millis(1)),
                ))?;
                let mut ready = [0];
                socket.read_exact(&mut ready)?;
                if ready != [0] {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "Unexpected virtual scrcpy control readiness byte",
                    ));
                }
                socket.set_read_timeout(None)?;
                Self::configure(socket)
            });
            match attempt {
                Err(error)
                    if matches!(
                        error.kind(),
                        io::ErrorKind::ConnectionRefused
                            | io::ErrorKind::ConnectionReset
                            | io::ErrorKind::ConnectionAborted
                            | io::ErrorKind::UnexpectedEof
                    ) =>
                {
                    // ADB can accept locally before the guest starts listening.
                    std::thread::sleep(
                        Duration::from_millis(25)
                            .min(deadline.saturating_duration_since(Instant::now())),
                    );
                }
                result => return result,
            }
        }
    }

    fn configure(socket: TcpStream) -> io::Result<Self> {
        socket.set_nodelay(true)?;
        socket.set_write_timeout(Some(Duration::from_secs(2)))?;
        Ok(Self { socket })
    }

    pub fn touch(&mut self, action: u8, x: i32, y: i32, width: u16, height: u16) -> io::Result<()> {
        if action > ACTION_MOVE
            || width == 0
            || height == 0
            || x < 0
            || y < 0
            || x >= i32::from(width)
            || y >= i32::from(height)
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Invalid touch event",
            ));
        }

        let mut packet = [0u8; 32];

        packet[0] = 2;
        packet[1] = action;

        packet[2..10].copy_from_slice(&(-2i64).to_be_bytes());

        packet[10..14].copy_from_slice(&x.to_be_bytes());

        packet[14..18].copy_from_slice(&y.to_be_bytes());

        packet[18..20].copy_from_slice(&width.to_be_bytes());

        packet[20..22].copy_from_slice(&height.to_be_bytes());

        let pressure: u16 = if action == ACTION_UP { 0 } else { u16::MAX };

        packet[22..24].copy_from_slice(&pressure.to_be_bytes());

        self.socket.write_all(&packet)
    }

    pub fn tap(&mut self, x: i32, y: i32, width: u16, height: u16) -> io::Result<()> {
        self.touch(ACTION_DOWN, x, y, width, height)?;

        std::thread::sleep(Duration::from_millis(50));

        self.touch(ACTION_UP, x, y, width, height)
    }

    pub fn key(&mut self, action: u8, keycode: u32) -> io::Result<()> {
        let mut packet = [0u8; 14];

        packet[0] = 0;
        packet[1] = action;

        packet[2..6].copy_from_slice(&keycode.to_be_bytes());

        self.socket.write_all(&packet)
    }

    pub fn press_key(&mut self, keycode: u32) -> io::Result<()> {
        self.key(0, keycode)?;
        self.key(1, keycode)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::{Ipv4Addr, TcpListener};

    #[test]
    fn virtual_readiness_retries_a_forward_without_a_guest_listener() {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        let peer = std::thread::spawn(move || {
            drop(listener.accept().unwrap());
            let (mut socket, _) = listener.accept().unwrap();
            socket
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            socket.write_all(&[0]).unwrap();
            let mut key = [0; 14];
            socket.read_exact(&mut key).unwrap();
            assert_eq!(u32::from_be_bytes(key[2..6].try_into().unwrap()), 3);
        });
        let mut channel = ControlChannel::connect_with_readiness_byte(port).unwrap();
        channel.key(0, 3).unwrap();
        peer.join().unwrap();
    }

    #[test]
    fn virtual_readiness_rejects_an_unexpected_byte() {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        let peer =
            std::thread::spawn(move || listener.accept().unwrap().0.write_all(&[1]).unwrap());
        let error = ControlChannel::connect_with_readiness_byte(port)
            .err()
            .expect("Unexpected readiness byte was accepted");
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        peer.join().unwrap();
    }
}
