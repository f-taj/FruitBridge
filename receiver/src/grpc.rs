//! Just enough gRPC to talk to our own emulator on this PC: one plain HTTP/2
//! connection, one request at a time. Response headers are not decoded,
//! because a call that fails is one that ends without a message.
use std::io::{self, Read, Write};
use std::net::{Shutdown, SocketAddr, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

const DATA: u8 = 0;
const HEADERS: u8 = 1;
const RST_STREAM: u8 = 3;
const SETTINGS: u8 = 4;
const PING: u8 = 6;
const GOAWAY: u8 = 7;
const WINDOW_UPDATE: u8 = 8;
const MAX_FRAME: usize = 1 << 20;
const MAX_ANSWER: u32 = 16 << 20;
/// The emulator closes a connection that is not used for over a minute.
const IDLE: Duration = Duration::from_secs(10);

pub struct Client {
    socket: TcpStream,
    port: u16,
    token: String,
    /// When the last call was made.
    used: Instant,
    stream: u32,
    received: u32,
    method: String,
    answer: Vec<u8>,
    reason: String,
    ended: bool,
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
            port,
            token: token.into(),
            used: Instant::now(),
            stream: u32::MAX, // The first one is 1.
            received: 0,
            method: String::new(),
            answer: Vec::new(),
            reason: String::new(),
            ended: true,
        })
    }

    /// Calls one method of the emulator's controller and returns its answer.
    /// A connection that was lost is made again.
    pub fn call(&mut self, method: &str, message: &[u8]) -> io::Result<Vec<u8>> {
        if self.used.elapsed() > IDLE {
            self.reconnect()?;
        }
        let answer = match self.try_call(method, message) {
            Err(error) if error.kind() != io::ErrorKind::Other => {
                self.reconnect()?;
                self.try_call(method, message)
            }
            answer => answer,
        };
        self.used = Instant::now();
        answer
    }

    fn reconnect(&mut self) -> io::Result<()> {
        *self = Self::connect(self.port, &self.token)?;
        Ok(())
    }

    fn try_call(&mut self, method: &str, message: &[u8]) -> io::Result<Vec<u8>> {
        self.open(method, message)?;
        let answer = self.next()?;
        while !self.ended {
            self.read()?;
        }
        answer.ok_or_else(|| io::Error::other(format!("{method} failed: {}", self.reason)))
    }

    /// Starts a method. Its answers are then read with `next`.
    fn open(&mut self, method: &str, message: &[u8]) -> io::Result<()> {
        self.stream = self.stream.wrapping_add(2);
        let stream = self.stream;
        self.method = method.into();
        self.answer.clear();
        self.reason.clear();
        self.ended = false;
        let mut body = vec![0];
        body.extend((message.len() as u32).to_be_bytes());
        body.extend(message);
        let mut request = self.headers(method);
        request.extend(frame(DATA, 1, stream, &body));
        self.socket.write_all(&request)
    }

    fn headers(&self, method: &str) -> Vec<u8> {
        let mut headers = Vec::new();
        header(&mut headers, ":method", "POST");
        header(&mut headers, ":scheme", "http");
        header(&mut headers, ":path", &format!("/android.emulation.control.EmulatorController/{method}"));
        header(&mut headers, ":authority", &format!("127.0.0.1:{}", self.port));
        header(&mut headers, "te", "trailers");
        header(&mut headers, "content-type", "application/grpc");
        header(&mut headers, "authorization", &format!("Bearer {}", self.token));
        frame(HEADERS, 4, self.stream, &headers)
    }

    /// The next message of the open method. None: it has ended.
    fn next(&mut self) -> io::Result<Option<Vec<u8>>> {
        loop {
            // An uncompressed message: a zero byte, its length and its content.
            if self.answer.len() >= 5 {
                let length = u32::from_be_bytes(self.answer[1..5].try_into().unwrap()) as usize;
                if self.answer[0] != 0 || length > MAX_ANSWER as usize {
                    return Err(io::Error::other("Unexpected answer from the emulator"));
                }
                if self.answer.len() - 5 >= length {
                    let rest = self.answer.split_off(5 + length);
                    let mut message = std::mem::replace(&mut self.answer, rest);
                    message.drain(..5);
                    return Ok(Some(message));
                }
            }
            if self.ended {
                return Ok(None);
            }
            self.read()?;
        }
    }

    /// Reads one frame.
    fn read(&mut self) -> io::Result<()> {
        let stream = self.stream;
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
                self.reason = text.collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ");
            }
            GOAWAY => return Err(io::Error::new(io::ErrorKind::ConnectionAborted, "The emulator closed the connection")),
            RST_STREAM if from == stream => {
                return Err(io::Error::other(format!("{} was refused", self.method)));
            }
            DATA => {
                self.received += length as u32;
                if self.received > MAX_ANSWER / 4 {
                    let mut update = frame(WINDOW_UPDATE, 0, 0, &self.received.to_be_bytes());
                    if from == stream && flags & 1 == 0 {
                        update.extend(frame(WINDOW_UPDATE, 0, stream, &self.received.to_be_bytes()));
                    }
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
                    if self.answer.len() + length > MAX_ANSWER as usize {
                        return Err(io::Error::other("Oversized answer from the emulator"));
                    }
                    self.answer.extend(payload.get(start..end).unwrap_or(&[]));
                }
            }
            _ => {}
        }
        if from == stream && matches!(kind, DATA | HEADERS) && flags & 1 != 0 {
            self.ended = true;
        }
        Ok(())
    }
}

/// Sends one message after the other to a single method, on its own connection.
pub struct Upload {
    out: Arc<Mutex<TcpStream>>,
    stream: u32,
    /// Bytes that the emulator still takes: in all, and for this method.
    room: Arc<Mutex<[i64; 2]>>,
    reader: Option<JoinHandle<String>>,
}

impl Upload {
    pub fn start(port: u16, token: &str, method: &str) -> io::Result<Self> {
        let mut client = Client::connect(port, token)?;
        client.stream = 1;
        client.socket.write_all(&client.headers(method))?;
        client.socket.set_read_timeout(None)?;
        let mut from = client.socket.try_clone()?;
        let out = Arc::new(Mutex::new(client.socket));
        let room = Arc::new(Mutex::new([65_535i64; 2]));
        let (answers, space) = (Arc::clone(&out), Arc::clone(&room));
        // Ends with the reason why the emulator ended it, or with the connection.
        let reader = thread::spawn(move || {
            let mut reason = String::new();
            loop {
                let mut head = [0u8; 9];
                if from.read_exact(&mut head).is_err() {
                    return reason;
                }
                let length = u32::from_be_bytes([0, head[0], head[1], head[2]]) as usize;
                let mut payload = vec![0; length.min(MAX_FRAME)];
                if length > MAX_FRAME || from.read_exact(&mut payload).is_err() {
                    return reason;
                }
                let number = |at: usize| payload.get(at..at + 4).map_or(0, |b| i64::from(u32::from_be_bytes(b.try_into().unwrap())));
                let acknowledge = |payload: &[u8]| answers.lock().unwrap().write_all(&frame(head[3], 1, 0, payload)).is_ok();
                let (flags, ours) = (head[4], head[5..9] != [0; 4]);
                let fine = match head[3] {
                    SETTINGS if flags & 1 == 0 => {
                        for at in (0..length).step_by(6).filter(|&at| payload.get(at..at + 2) == Some(&[0, 4])) {
                            space.lock().unwrap()[1] += number(at + 2) - 65_535;
                        }
                        acknowledge(&[])
                    }
                    PING if flags & 1 == 0 => acknowledge(&payload),
                    WINDOW_UPDATE => {
                        space.lock().unwrap()[usize::from(ours)] += number(0);
                        true
                    }
                    HEADERS => {
                        let text = payload.iter().map(|&b| if b.is_ascii_graphic() { b as char } else { ' ' });
                        reason = text.collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ");
                        flags & 1 == 0
                    }
                    RST_STREAM | GOAWAY => false,
                    _ => true,
                };
                if !fine {
                    return reason;
                }
            }
        });
        Ok(Self { out, stream: 1, room, reader: Some(reader) })
    }

    /// False: the emulator has not taken the last ones yet, and this one is dropped.
    pub fn send(&self, message: &[u8]) -> io::Result<bool> {
        if self.reader.as_ref().is_some_and(JoinHandle::is_finished) {
            return Err(io::Error::other("The emulator ended the connection"));
        }
        let mut body = vec![0];
        body.extend((message.len() as u32).to_be_bytes());
        body.extend(message);
        {
            let mut room = self.room.lock().unwrap();
            if room.iter().any(|&room| room < body.len() as i64) {
                return Ok(false);
            }
            room.iter_mut().for_each(|room| *room -= body.len() as i64);
        }
        self.out.lock().unwrap().write_all(&frame(DATA, 0, self.stream, &body))?;
        Ok(true)
    }
}

impl Drop for Upload {
    fn drop(&mut self) {
        {
            let mut out = self.out.lock().unwrap();
            let _ = out.write_all(&frame(DATA, 1, self.stream, &[]));
            thread::sleep(Duration::from_millis(50));
            let _ = out.shutdown(Shutdown::Both);
        }
        if let Some(reason) = self.reader.take().and_then(|reader| reader.join().ok()).filter(|reason| !reason.is_empty()) {
            println!("[Upload] {reason}");
        }
    }
}

/// The open connection, and whether to go on.
type Open = Mutex<(Option<TcpStream>, bool)>;

/// Hands over every message of a streaming method while this exists. It has a
/// connection of its own and makes it again when it is lost.
pub struct Subscription {
    state: Arc<Open>,
    worker: Option<JoinHandle<()>>,
}

impl Subscription {
    pub fn start(port: u16, token: String, method: &'static str, request: Vec<u8>, mut each: impl FnMut(Vec<u8>) + Send + 'static) -> Self {
        let state = Arc::new(Mutex::new((None, true)));
        let shared = Arc::clone(&state);
        let worker = thread::spawn(move || {
            while shared.lock().unwrap().1 {
                let result = listen(port, &token, method, &request, &shared, &mut each);
                if !shared.lock().unwrap().1 {
                    break;
                }
                if let Err(error) = result {
                    println!("[{method}] {error}");
                }
                thread::park_timeout(Duration::from_millis(500));
            }
        });
        Self { state, worker: Some(worker) }
    }
}

impl Drop for Subscription {
    fn drop(&mut self) {
        let mut state = self.state.lock().unwrap();
        state.1 = false;
        if let Some(mut socket) = state.0.take() {
            // Cancelled first: an open stream keeps the emulator from ending.
            let _ = socket.write_all(&frame(RST_STREAM, 0, 1, &8u32.to_be_bytes()));
            thread::sleep(Duration::from_millis(100));
            let _ = socket.shutdown(Shutdown::Both);
        }
        drop(state);
        if let Some(worker) = self.worker.take() {
            worker.thread().unpark();
            let _ = worker.join();
        }
    }
}

fn listen(port: u16, token: &str, method: &str, request: &[u8], state: &Open, each: &mut impl FnMut(Vec<u8>)) -> io::Result<()> {
    let mut client = Client::connect(port, token)?;
    {
        let mut state = state.lock().unwrap();
        if !state.1 {
            return Ok(());
        }
        // Nothing may arrive for any time: closing the socket ends the wait.
        client.socket.set_read_timeout(None)?;
        state.0 = Some(client.socket.try_clone()?);
    }
    client.open(method, request)?;
    while let Some(message) = client.next()? {
        each(message);
    }
    Ok(())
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
        // A stream: two messages in one frame, the second one cut.
        reply.extend(frame(DATA, 0, 5, &[0, 0, 0, 0, 1, 7, 0, 0, 0, 0, 2, 8]));
        reply.extend(frame(DATA, 0, 5, &[9]));
        reply.extend(frame(HEADERS, 5, 5, &[0x88]));
        socket.write_all(&reply).unwrap();
        let _ = socket.read(&mut seen);
        std::thread::sleep(Duration::from_millis(200));
    });
    let mut client = Client::connect(port, &"t".repeat(200)).unwrap();
    assert_eq!(client.call("getStatus", &[]).unwrap(), [24, 1]);
    assert!(client.call("getStatus", &[]).is_err());
    client.open("streamAudio", &[]).unwrap();
    assert_eq!(client.next().unwrap().unwrap(), [7]);
    assert_eq!(client.next().unwrap().unwrap(), [8, 9]);
    assert_eq!(client.next().unwrap(), None);
    server.join().unwrap();
}

#[test]
fn a_lost_connection_is_made_again() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let server = std::thread::spawn(move || {
        let mut seen = vec![0; 4096];
        for round in 0..3 {
            let (mut socket, _) = listener.accept().unwrap();
            let _ = socket.read(&mut seen).unwrap();
            if round > 0 {
                let mut reply = frame(DATA, 0, 1, &[0, 0, 0, 0, 1, round]);
                reply.extend(frame(HEADERS, 5, 1, &[0x88]));
                socket.write_all(&reply).unwrap();
                std::thread::sleep(Duration::from_millis(100));
            }
        }
    });
    let mut client = Client::connect(port, "t").unwrap();
    assert_eq!(client.call("sendTouch", &[]).unwrap(), [1]); // Closed by the other side.
    client.used = Instant::now().checked_sub(IDLE * 2).unwrap();
    assert_eq!(client.call("sendTouch", &[]).unwrap(), [2]); // Not used for long.
    server.join().unwrap();
}
