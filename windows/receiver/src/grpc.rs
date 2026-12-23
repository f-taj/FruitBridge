//! Just enough gRPC to talk to our own emulator on this PC: one plain HTTP/2
//! connection, one small request at a time. Response headers are not decoded,
//! because a call that fails is one that ends without a message.
use std::io::{self, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

const DATA: u8 = 0;
const HEADERS: u8 = 1;
const RST_STREAM: u8 = 3;
const SETTINGS: u8 = 4;
const PING: u8 = 6;
const GOAWAY: u8 = 7;
const WINDOW_UPDATE: u8 = 8;
const MAX_FRAME: usize = 1 << 20;
const MAX_ANSWER: u32 = 16 << 20;

pub struct Client {
    socket: TcpStream,
    authority: String,
    token: String,
    stream: u32,
    received: u32,
}

fn frame(kind: u8, flags: u8, stream: u32, payload: &[u8]) -> Vec<u8> {
    let mut out = (payload.len() as u32).to_be_bytes()[1..].to_vec();
    out.extend([kind, flags]);
    out.extend(stream.to_be_bytes());
    out.extend(payload);
    out
}

/// A header sent as plain text, without compression.
fn header(out: &mut Vec<u8>, name: &str, value: &str) {
    out.push(0);
    for text in [name, value] {
        let mut length = text.len();
        if length < 127 {
            out.push(length as u8);
        } else {
            out.push(127);
            length -= 127;
            while length >= 128 {
                out.push(length as u8 | 128);
                length >>= 7;
            }
            out.push(length as u8);
        }
        out.extend(text.as_bytes());
    }
}

impl Client {
    pub fn connect(port: u16, token: &str) -> io::Result<Self> {
        let address = SocketAddr::from(([127, 0, 0, 1], port));
        let mut socket = TcpStream::connect_timeout(&address, Duration::from_secs(2))?;
        socket.set_nodelay(true)?;
        socket.set_read_timeout(Some(Duration::from_secs(5)))?;
        socket.set_write_timeout(Some(Duration::from_secs(5)))?;
        let mut hello = b"PRI * HTTP/2.0\r\n\r\nSM\r\n\r\n".to_vec();
        // Room for a whole picture in one go: call limit, frame size, connection limit.
        let mut settings = vec![0, 4];
        settings.extend(MAX_ANSWER.to_be_bytes());
        settings.extend([0, 5]);
        settings.extend((MAX_FRAME as u32).to_be_bytes());
        hello.extend(frame(SETTINGS, 0, 0, &settings));
        hello.extend(frame(WINDOW_UPDATE, 0, 0, &MAX_ANSWER.to_be_bytes()));
        socket.write_all(&hello)?;
        Ok(Self {
            socket,
            authority: address.to_string(),
            token: format!("Bearer {token}"),
            stream: 1,
            received: 0,
        })
    }

    /// Calls one method of the emulator's controller and returns its answer.
    pub fn call(&mut self, method: &str, message: &[u8]) -> io::Result<Vec<u8>> {
        let stream = self.stream;
        self.stream += 2;
        let mut headers = Vec::new();
        header(&mut headers, ":method", "POST");
        header(&mut headers, ":scheme", "http");
        header(&mut headers, ":path", &format!("/android.emulation.control.EmulatorController/{method}"));
        header(&mut headers, ":authority", &self.authority);
        header(&mut headers, "te", "trailers");
        header(&mut headers, "content-type", "application/grpc");
        header(&mut headers, "authorization", &self.token);
        let mut body = vec![0];
        body.extend((message.len() as u32).to_be_bytes());
        body.extend(message);
        let mut request = frame(HEADERS, 4, stream, &headers);
        request.extend(frame(DATA, 1, stream, &body));
        self.socket.write_all(&request)?;

        let mut answer = Vec::new();
        let mut reason = String::new();
        loop {
            let mut head = [0u8; 9];
            self.socket.read_exact(&mut head)?;
            let length = u32::from_be_bytes([0, head[0], head[1], head[2]]) as usize;
            let (kind, flags) = (head[3], head[4]);
            let from = u32::from_be_bytes(head[5..9].try_into().unwrap()) & 0x7FFF_FFFF;
            if length > MAX_FRAME {
                return Err(io::Error::other("Oversized answer from the emulator"));
            }
            let mut payload = vec![0; length];
            self.socket.read_exact(&mut payload)?;
            match kind {
                SETTINGS if flags & 1 == 0 => self.socket.write_all(&frame(SETTINGS, 1, 0, &[]))?,
                PING if flags & 1 == 0 => self.socket.write_all(&frame(PING, 1, 0, &payload))?,
                // Usually readable, and only used in the log.
                HEADERS if from == stream => {
                    let text = payload.iter().map(|&b| if b.is_ascii_graphic() { b as char } else { ' ' });
                    reason = text.collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ");
                }
                GOAWAY => return Err(io::Error::other("The emulator closed the connection")),
                RST_STREAM if from == stream => {
                    return Err(io::Error::other(format!("{method} was refused")));
                }
                DATA => {
                    self.received += length as u32;
                    if self.received > MAX_ANSWER / 4 {
                        let update = frame(WINDOW_UPDATE, 0, 0, &self.received.to_be_bytes());
                        self.socket.write_all(&update)?;
                        self.received = 0;
                    }
                    if from == stream {
                        let (start, end) = if flags & 8 != 0 {
                            let padding = usize::from(*payload.first().unwrap_or(&0));
                            (1, length.saturating_sub(padding))
                        } else {
                            (0, length)
                        };
                        if answer.len() + length > MAX_ANSWER as usize {
                            return Err(io::Error::other("Oversized answer from the emulator"));
                        }
                        answer.extend(payload.get(start..end).unwrap_or(&[]));
                    }
                }
                _ => {}
            }
            if from == stream && matches!(kind, DATA | HEADERS) && flags & 1 != 0 {
                break;
            }
        }
        // One uncompressed message: a zero byte, its length and its content.
        if answer.len() < 5
            || answer[0] != 0
            || u32::from_be_bytes(answer[1..5].try_into().unwrap()) as usize != answer.len() - 5
        {
            return Err(io::Error::other(format!("{method} failed: {reason}")));
        }
        Ok(answer.split_off(5))
    }
}

fn varint(out: &mut Vec<u8>, mut value: u64) {
    while value >= 128 {
        out.push(value as u8 | 128);
        value >>= 7;
    }
    out.push(value as u8);
}

/// Adds a protobuf number.
pub fn number(out: &mut Vec<u8>, field: u8, value: u64) {
    out.push(field << 3);
    varint(out, value);
}

/// Adds protobuf text or a nested message.
pub fn bytes(out: &mut Vec<u8>, field: u8, value: &[u8]) {
    out.push(field << 3 | 2);
    varint(out, value.len() as u64);
    out.extend(value);
}

/// Looks for a field at the top level of a protobuf message.
fn find(message: &[u8], field: u64) -> Option<(u64, &[u8])> {
    fn read(message: &[u8], at: &mut usize) -> Option<u64> {
        let mut value = 0;
        for shift in (0..64).step_by(7) {
            let byte = *message.get(*at)?;
            *at += 1;
            value |= u64::from(byte & 127) << shift;
            if byte < 128 {
                return Some(value);
            }
        }
        None
    }
    let mut at = 0;
    while at < message.len() {
        let key = read(message, &mut at)?;
        let (value, content): (u64, &[u8]) = match key & 7 {
            0 => (read(message, &mut at)?, &[]),
            kind => {
                let length = match kind {
                    1 => 8,
                    2 => usize::try_from(read(message, &mut at)?).ok()?,
                    5 => 4,
                    _ => return None,
                };
                let start = at;
                at = at.checked_add(length)?;
                (0, message.get(start..at)?)
            }
        };
        if key >> 3 == field {
            return Some((value, content));
        }
    }
    None
}

pub fn find_number(message: &[u8], field: u64) -> Option<u64> {
    find(message, field).map(|(value, _)| value)
}

pub fn find_bytes(message: &[u8], field: u64) -> Option<&[u8]> {
    find(message, field).map(|(_, content)| content)
}

#[test]
fn messages_round_trip() {
    let mut message = Vec::new();
    bytes(&mut message, 1, &[7; 300]);
    number(&mut message, 3, 1);
    number(&mut message, 6, 70_000);
    assert_eq!(find_number(&message, 3), Some(1));
    assert_eq!(find_number(&message, 6), Some(70_000));
    assert_eq!(find_bytes(&message, 1), Some(&[7; 300][..]));
    assert_eq!(find_number(&message, 2), None);
    assert_eq!(find_bytes(&[10, 9, 1], 1), None);
    assert_eq!(find_number(&[8, 255], 1), None);
}

#[test]
fn calls_survive_other_frames_and_report_failures() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let server = std::thread::spawn(move || {
        let (mut socket, _) = listener.accept().unwrap();
        let mut seen = vec![0; 4096];
        let _ = socket.read(&mut seen).unwrap();
        let mut reply = frame(SETTINGS, 0, 0, &[]);
        reply.extend(frame(PING, 0, 0, &[1; 8]));
        reply.extend(frame(HEADERS, 4, 1, &[0x88]));
        reply.extend(frame(DATA, 0, 1, &[0, 0, 0]));
        reply.extend(frame(DATA, 0, 1, &[0, 2, 24, 1]));
        reply.extend(frame(HEADERS, 5, 1, &[0x88]));
        reply.extend(frame(HEADERS, 5, 3, &[0x88])); // Ends without a message.
        socket.write_all(&reply).unwrap();
        let _ = socket.read(&mut seen);
        std::thread::sleep(Duration::from_millis(200));
    });
    let mut client = Client::connect(port, &"t".repeat(200)).unwrap();
    assert_eq!(client.call("getStatus", &[]).unwrap(), [24, 1]);
    assert!(client.call("getStatus", &[]).is_err());
    server.join().unwrap();
}
