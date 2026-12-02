//! Bounded loopback diagnostic receiver. No UI actions or Discord requests.
use std::{io::{self, Read, Write}, net::{TcpListener, TcpStream}, time::{Duration, Instant}, thread};
use crate::bridge_protocol::{self,ADDRESS,PATH,MAX_BODY,Frame,Receiver};
const MAX_HEADER:usize=4096;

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
        } else if name.eq_ignore_ascii_case("authorization") {
            if auth.replace(value).is_some() { return None; }
        } else if name.eq_ignore_ascii_case("host") {
            if host.replace(value).is_some() { return None; }
        } else if name.eq_ignore_ascii_case("content-type") {
            if kind.replace(value).is_some() { return None; }
        } else if ["transfer-encoding","expect","origin"].iter().any(|n|name.eq_ignore_ascii_case(n)) {
            return None;
        }
    }
    if auth.and_then(|s|s.strip_prefix("Bearer ")) != Some(key) || host != Some(ADDRESS) || kind != Some("text/plain") { return None; }
    len.filter(|n| (1..=MAX_BODY).contains(n))
}

fn read_request(stream: &mut TcpStream, key: &str, deadline: Instant) -> io::Result<Option<Frame>> {
    let mut data = Vec::new();
    let mut chunk = [0u8; 512];
    let mut parsed = None;
    loop {
        if let Some((start,len)) = parsed {
            if data.len() >= start+len {
                if data.len() != start+len { return Ok(None); }
                return Ok(Frame::parse(&data[start..]));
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

pub fn run()->Result<(),Box<dyn std::error::Error>>{
    if std::env::args().skip(1).ne(["--bridge"]){return Err("--bridge is a standalone mode".into());}
    let key=std::env::var("SNOWBALL_BRIDGE_KEY").map_err(|_|"set SNOWBALL_BRIDGE_KEY first")?;
    if !bridge_protocol::valid_key(&key){return Err("bridge key must be 32 hexadecimal characters".into());}
    let listener=TcpListener::bind(ADDRESS)?;
    listener.set_nonblocking(true)?;
    let deadline=Instant::now()+Duration::from_secs(1800);
    let mut receiver=Receiver::default();
    let mut last_receipt:Option<Instant>=None;
    let mut idle_reported=false;
    let mut rejected=0u64;
    println!("Bridge v2 listening on {ADDRESS}; 30-minute maximum session. No UI actions.");
    while Instant::now()<deadline{
        if !idle_reported&&last_receipt.is_some_and(|t|t.elapsed()>Duration::from_secs(60)){
            println!("No snapshot for 60s; last observation may be stale. No heartbeat guarantee.");
            idle_reported=true;
        }
        match listener.accept(){
            Ok((mut stream,peer))=>{
                if !peer.ip().is_loopback(){continue;}
                if stream.set_write_timeout(Some(Duration::from_millis(500))).is_err(){continue;}
                let limit=deadline.min(Instant::now()+Duration::from_secs(2));
                match read_request(&mut stream,&key,limit){
                    Ok(Some(f)) if receiver.accept(&f)=>{
                        let response=bridge_protocol::ack(f.seq);
                        let reply=format!("HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{response}",response.len());
                        last_receipt=Some(Instant::now());idle_reported=false;
                        println!("#{} {} | {} | {} / {}",f.seq,f.kind.wire(),f.snapshot.status.wire(),f.command.wire(),f.result.wire());
                        if let Some((b,c,m))=f.snapshot.inventory{println!("inventory: {b}/{c} | coins: {m}");}
                        else{println!("inventory: unavailable");}
                        let [a,r,c,d]=f.snapshot.counters;
                        println!("accepted: {a} | rejected: {r} | cooldowns: {c} | duplicates: {d}");
                        if stream.write_all(reply.as_bytes()).is_err(){
                            return Err("snapshot accepted locally but acknowledgement failed; restart session".into());
                        }
                        if receiver.ended(){println!("Bridge ended by plugin. Rejected requests: {rejected}");return Ok(());}
                    }
                    _=>{
                        rejected=rejected.saturating_add(1);
                        if rejected<=5||rejected%20==0{println!("Rejected bridge request #{rejected}: authentication, HTTP, schema or sequence invalid");}
                        let _=stream.write_all(b"HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
                    }
                }
            }
            Err(e) if e.kind()==io::ErrorKind::WouldBlock=>thread::sleep(Duration::from_millis(50)),
            Err(e)=>return Err(e.into()),
        }
    }
    println!("Bridge session expired. Rejected requests: {rejected}");
    Ok(())
}
#[cfg(test)]
mod tests{
    use super::*;
    const KEY:&str="0123456789abcdef0123456789abcdef";
    fn request(extra:&str)->String{
        format!("POST {PATH} HTTP/1.1\r\nHost: {ADDRESS}\r\nContent-Type: text/plain\r\nAuthorization: Bearer {KEY}\r\nContent-Length: 30{extra}")
    }
    #[test]fn auth_and_headers(){
        assert_eq!(headers(request("").as_bytes(),KEY),Some(30));
        for extra in ["\r\nContent-Length: 30","\r\nTransfer-Encoding: chunked","\r\nOrigin: https://example.com","\r\nExpect: 100-continue","\r\nHost: 127.0.0.1:48761"]{assert!(headers(request(extra).as_bytes(),KEY).is_none());}
        assert!(headers(request("").as_bytes(),"wrong").is_none());
        assert!(headers(request("").replace("30","9999").as_bytes(),KEY).is_none());
        assert!(headers(request("").replace(PATH,"/v1/snapshot").as_bytes(),KEY).is_none());
        assert!(headers(request("").replace("Bearer ","").as_bytes(),KEY).is_none());
    }
    #[test]fn actual_loopback_request(){
        let listener=TcpListener::bind("127.0.0.1:0").unwrap();
        let addr=listener.local_addr().unwrap();
        let body="v2,1,start,missing,-,-,-,0,0,0,0,none,none";
        let client=thread::spawn(move||{
            let mut s=TcpStream::connect(addr).unwrap();
            let req=request("").replace("Content-Length: 30",&format!("Content-Length: {}",body.len()));
            s.write_all(format!("{req}\r\n\r\n{body}").as_bytes()).unwrap();
        });
        let (mut stream,_)=listener.accept().unwrap();
        let frame=read_request(&mut stream,KEY,Instant::now()+Duration::from_secs(2)).unwrap().unwrap();
        assert_eq!(frame.seq,1);client.join().unwrap();
    }
}
