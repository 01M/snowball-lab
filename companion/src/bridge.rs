//! Bounded, one-shot loopback diagnostic receiver. No UI actions or Discord requests.
use std::{io::{self, Read, Write}, net::{TcpListener, TcpStream}, time::{Duration, Instant}, thread};
const ADDRESS: &str = "127.0.0.1:48761";
const PATH: &str = "/v1/snapshot";
const MAX_HEADER: usize = 4096;
const MAX_BODY: usize = 256;

#[derive(Debug, PartialEq, Eq)]
struct Snapshot {
    status: String,
    inventory: Option<(u32,u32,u32)>, // balls, capacity, coins
    counters: [u32;4], // accepted, rejected, cooldowns, duplicates
}

fn valid_key(key: &str) -> bool {
    key.len() == 32 && key.bytes().all(|b| b.is_ascii_hexdigit())
}

fn parse_snapshot(body: &[u8]) -> Option<Snapshot> {
    let text = std::str::from_utf8(body).ok()?;
    let fields: Vec<_> = text.split(',').collect();
    if fields.len() != 9 || fields[0] != "v1" { return None; }
    fn number(s: &str) -> Option<u32> {
        if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) { return None; }
        s.parse().ok()
    }
    let status = fields[1];
    let inventory = match status {
        "observed" => {
            let (balls,capacity,coins) = (number(fields[2])?,number(fields[3])?,number(fields[4])?);
            if capacity == 0 || balls > capacity { return None; }
            Some((balls,capacity,coins))
        }
        "missing" | "stale" if fields[2..5] == ["-","-","-"] => None,
        _ => return None,
    };
    Some(Snapshot { status: status.to_owned(), inventory,
        counters: [number(fields[5])?,number(fields[6])?,number(fields[7])?,number(fields[8])?] })
}

fn headers(raw: &[u8], key: &str) -> Option<usize> {
    let text = std::str::from_utf8(raw).ok()?;
    let mut lines = text.split("\r\n");
    if lines.next()? != format!("POST {PATH} HTTP/1.1") { return None; }
    let mut len = None;
    let mut auth = None;
    let mut host = None;
    let mut kind = None;
    for line in lines {
        let (name,value) = line.split_once(':')?;
        let value = value.trim();
        if name.eq_ignore_ascii_case("content-length") {
            if len.is_some() || !value.bytes().all(|b| b.is_ascii_digit()) { return None; }
            len = value.parse::<usize>().ok();
            if len.is_none() { return None; }
        } else if name.eq_ignore_ascii_case("x-snowball-bridge-key") {
            if auth.replace(value).is_some() { return None; }
        } else if name.eq_ignore_ascii_case("host") {
            if host.replace(value).is_some() { return None; }
        } else if name.eq_ignore_ascii_case("content-type") {
            if kind.replace(value).is_some() { return None; }
        } else if ["transfer-encoding","expect","origin"].iter().any(|n|name.eq_ignore_ascii_case(n)) {
            return None;
        }
    }
    if auth != Some(key) || host != Some(ADDRESS) || kind != Some("text/plain") { return None; }
    len.filter(|n| (1..=MAX_BODY).contains(n))
}

fn read_request(stream: &mut TcpStream, key: &str, deadline: Instant) -> io::Result<Option<Snapshot>> {
    let mut data = Vec::new();
    let mut chunk = [0u8; 512];
    let mut parsed = None;
    loop {
        if let Some((start,len)) = parsed {
            if data.len() >= start+len {
                if data.len() != start+len { return Ok(None); }
                return Ok(parse_snapshot(&data[start..]));
            }
        }
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() { return Ok(None); }
        stream.set_read_timeout(Some(remaining.min(Duration::from_millis(500))))?;
        let count = stream.read(&mut chunk)?;
        if count == 0 { return Ok(None); }
        data.extend_from_slice(&chunk[..count]);
        if data.len() > MAX_HEADER+MAX_BODY { return Ok(None); }
        if parsed.is_none() {
            if let Some(end) = data.windows(4).position(|w| w == b"\r\n\r\n") {
                if end+4 > MAX_HEADER { return Ok(None); }
                let Some(len) = headers(&data[..end],key) else { return Ok(None); };
                parsed = Some((end+4,len));
            } else if data.len() >= MAX_HEADER { return Ok(None); }
        }
    }
}

pub fn run() -> Result<(),Box<dyn std::error::Error>> {
    if std::env::args().skip(1).ne(["--bridge"]) { return Err("--bridge is a standalone mode".into()); }
    let key = std::env::var("SNOWBALL_BRIDGE_KEY").map_err(|_|"set SNOWBALL_BRIDGE_KEY first")?;
    if !valid_key(&key) { return Err("bridge key must be 32 hexadecimal characters".into()); }
    let listener = TcpListener::bind(ADDRESS)?;
    listener.set_nonblocking(true)?;
    let deadline = Instant::now()+Duration::from_secs(120);
    println!("Bridge listening on {ADDRESS}; waiting for one authenticated snapshot (120s). No UI actions.");
    while Instant::now()<deadline {
        match listener.accept() {
            Ok((mut stream,peer)) => {
                if !peer.ip().is_loopback() { continue; }
                stream.set_write_timeout(Some(Duration::from_millis(500)))?;
                let limit = deadline.min(Instant::now()+Duration::from_secs(2));
                match read_request(&mut stream,&key,limit) {
                    Ok(Some(s)) => {
                        stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: 2\r\nConnection: close\r\n\r\nOK")?;
                        println!("Tracker snapshot received: {}",s.status);
                        if let Some((balls,capacity,coins)) = s.inventory {
                            println!("inventory: {balls}/{capacity} | coins: {coins}");
                        } else { println!("inventory: unavailable"); }
                        let [accepted,rejected,cooldowns,duplicates]=s.counters;
                        println!("accepted: {accepted} | rejected: {rejected} | cooldowns: {cooldowns} | duplicates: {duplicates}");
                        println!("Bridge finished; snapshot is diagnostic only.");
                        return Ok(());
                    }
                    _ => {
                        let _ = stream.write_all(b"HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
                    }
                }
            }
            Err(e) if e.kind()==io::ErrorKind::WouldBlock => thread::sleep(Duration::from_millis(50)),
            Err(e) => return Err(e.into()),
        }
    }
    Err("no authenticated snapshot received before timeout".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    const KEY: &str="0123456789abcdef0123456789abcdef";
    fn request(extra:&str)->String {
        format!("POST {PATH} HTTP/1.1\r\nHost: {ADDRESS}\r\nContent-Type: text/plain\r\nX-Snowball-Bridge-Key: {KEY}\r\nContent-Length: 30{extra}")
    }
    #[test] fn valid_snapshot() {
        let s=parse_snapshot(b"v1,observed,4,20,152,1,2,3,4").unwrap();
        assert_eq!(s.inventory,Some((4,20,152)));
        assert_eq!(s.counters,[1,2,3,4]);
    }
    #[test] fn missing_or_stale_never_has_inventory() {
        for status in ["missing","stale"] {
            assert!(parse_snapshot(format!("v1,{status},-,-,-,0,0,0,0").as_bytes()).is_some());
            assert!(parse_snapshot(format!("v1,{status},1,2,3,0,0,0,0").as_bytes()).is_none());
        }
    }
    #[test] fn invalid_schema_rejected() {
        for body in ["v2,observed,4,20,152,1,2,3,4","v1,observed,21,20,0,0,0,0,0","v1,observed,0,0,0,0,0,0,0","v1,observed,1,2,3,4,5,6,7,8","v1,observed,1,2,3,4,5,6,-7"] {
            assert!(parse_snapshot(body.as_bytes()).is_none());
        }
    }
    #[test] fn authentication_and_headers() {
        assert_eq!(headers(request("").as_bytes(),KEY),Some(30));
        assert_eq!(headers(request("").as_bytes(),"wrong"),None);
        assert!(headers(request("\r\nContent-Length: 30").as_bytes(),KEY).is_none());
        assert!(headers(request("\r\nTransfer-Encoding: chunked").as_bytes(),KEY).is_none());
        assert!(headers(request("\r\nOrigin: https://example.com").as_bytes(),KEY).is_none());
        assert!(headers(request("").replace("30","9999").as_bytes(),KEY).is_none());
    }
    #[test] fn key_format() {
        assert!(valid_key(KEY));
        assert!(!valid_key("secret"));
        assert!(!valid_key("gggggggggggggggggggggggggggggggg"));
    }
}
