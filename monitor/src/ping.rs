//! Asks a service from outside whether it answers.

use std::{
    io::{Read, Write},
    net::{SocketAddr, TcpStream},
    time::{Duration, Instant},
};

use serde::Deserialize;

use crate::error::{MonitorError, Result};

const TIMEOUT: Duration = Duration::from_secs(1);
const STATUS_PACKET: u8 = 0;
const STATUS_INTENT: u8 = 1;
/// The proxy answers a ping of any version.
const ANY_VERSION: u8 = 0;
const MAX_ANSWER_BYTES: usize = 256 * 1024;
const VARINT_BITS: u32 = 7;
const VARINT_MAX_BYTES: u32 = 5;
const VARINT_MORE: u8 = 0x80;

#[derive(Deserialize)]
struct Answer {
    players: Players,
}

#[derive(Deserialize)]
struct Players {
    online: u32,
}

pub struct ProxyAnswer {
    pub players: u32,
    pub millis: f64,
}

pub fn accepts_connections(address: SocketAddr) -> bool {
    TcpStream::connect_timeout(&address, TIMEOUT).is_ok()
}

/// Does what the server list of the game does.
pub fn ask_proxy(address: SocketAddr) -> Result<ProxyAnswer> {
    let started = Instant::now();
    let mut stream = TcpStream::connect_timeout(&address, TIMEOUT)?;
    stream.set_read_timeout(Some(TIMEOUT))?;
    stream.set_write_timeout(Some(TIMEOUT))?;
    stream.write_all(&request(address))?;

    let length = read_varint(&mut stream)?;
    if length > MAX_ANSWER_BYTES {
        return Err(MonitorError::Unreadable("answer of the proxy"));
    }
    let mut packet = vec![0; length];
    stream.read_exact(&mut packet)?;
    let mut rest = packet.as_slice();
    let kind = read_varint(&mut rest)?;
    let text_length = read_varint(&mut rest)?;
    if kind != usize::from(STATUS_PACKET) || text_length != rest.len() {
        return Err(MonitorError::Unreadable("answer of the proxy"));
    }
    let answer: Answer = serde_json::from_slice(rest)?;
    Ok(ProxyAnswer {
        players: answer.players.online,
        millis: started.elapsed().as_secs_f64() * 1000.0,
    })
}

fn request(address: SocketAddr) -> Vec<u8> {
    let host = address.ip().to_string();
    let mut handshake = vec![STATUS_PACKET, ANY_VERSION, host.len() as u8];
    handshake.extend_from_slice(host.as_bytes());
    handshake.extend_from_slice(&address.port().to_be_bytes());
    handshake.push(STATUS_INTENT);
    let mut bytes = vec![handshake.len() as u8];
    bytes.append(&mut handshake);
    bytes.extend_from_slice(&[1, STATUS_PACKET]);
    bytes
}

fn read_varint(source: &mut impl Read) -> Result<usize> {
    let mut value = 0;
    for index in 0..VARINT_MAX_BYTES {
        let mut byte = [0];
        source.read_exact(&mut byte)?;
        value |= usize::from(byte[0] & !VARINT_MORE) << (index * VARINT_BITS);
        if byte[0] & VARINT_MORE == 0 {
            return Ok(value);
        }
    }
    Err(MonitorError::Unreadable("answer of the proxy"))
}
