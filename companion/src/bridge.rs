//! Loopback diagnostic receiver. No UI actions or Discord requests.
use std::{io::{self, Read, Write}, net::{TcpListener, TcpStream}, time::{Duration, Instant}, thread};
use crate::bridge_protocol::{self,ADDRESS,PATH,MAX_BODY,Frame,Receiver};
const MAX_HEADER:usize=4096;

fn headers(raw: &[u8], key: &str) -> Result<usize, &'static str> {
    let text=std::str::from_utf8(raw).map_err(|_|"invalid HTTP header encoding")?;
    let mut lines=text.split("\r\n");
    if lines.next()!=Some(format!("POST {PATH} HTTP/1.1").as_str()){
        return Err("unsupported HTTP method, path or version");
    }
    let(mut len,mut auth,mut host,mut kind)=(None,None,None,None);
    for line in lines{
        let(name,value)=line.split_once(':').ok_or("malformed HTTP header")?;
        let value=value.trim();
        if name.eq_ignore_ascii_case("content-length"){
            if len.is_some()||value.is_empty()||!value.bytes().all(|b|b.is_ascii_digit()){
                return Err("invalid or duplicate content length");
            }
            len=Some(value.parse::<usize>().map_err(|_|"invalid content length")?);
        }else if name.eq_ignore_ascii_case("authorization"){
            if auth.replace(value).is_some(){return Err("duplicate authorization header");}
        }else if name.eq_ignore_ascii_case("host"){
            if host.replace(value).is_some(){return Err("duplicate host header");}
        }else if name.eq_ignore_ascii_case("content-type"){
            if kind.replace(value).is_some(){return Err("duplicate content type");}
        }else if ["transfer-encoding","expect","origin"].iter().any(|n|name.eq_ignore_ascii_case(n)){
            return Err("unsupported HTTP header");
        }
    }
    if host!=Some(ADDRESS){return Err("unexpected HTTP host");}
    if kind!=Some("text/plain"){return Err("unexpected content type");}
    let token=auth.and_then(|s|s.strip_prefix("Bearer ")).ok_or("missing or invalid authorization header")?;
    if token!=key{return Err("pairing key mismatch");}
    len.filter(|n|(1..=MAX_BODY).contains(n)).ok_or("missing or out-of-range content length")
}

fn read_request(stream: &mut TcpStream, key: &str, deadline: Instant) -> Result<Frame,&'static str> {
    let mut data = Vec::new();
    let mut chunk = [0u8; 512];
    let mut parsed = None;
    loop {
        if let Some((start,len)) = parsed {
            if data.len() >= start+len {
                if data.len() != start+len { return Err("unexpected bytes after body"); }
                return Frame::parse(&data[start..]).ok_or("invalid v3 frame schema");
            }
        }
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() { return Err("request deadline"); }
        stream.set_read_timeout(Some(remaining.min(Duration::from_millis(500)))).map_err(|_|"read timeout setup failed")?;
        let count = stream.read(&mut chunk).map_err(|_|"read failed or timed out")?;
        if count == 0 { return Err(if data.is_empty(){"empty TCP connection"}else{"truncated HTTP request"}); }
        data.extend_from_slice(&chunk[..count]);
        if data.len() > MAX_HEADER+MAX_BODY { return Err("request too large"); }
        if parsed.is_none() {
            if let Some(end) = data.windows(4).position(|w| w == b"\r\n\r\n") {
                if end+4 > MAX_HEADER { return Err("header too large"); }
                let len=headers(&data[..end],key)?;
                parsed = Some((end+4,len));
            } else if data.len() >= MAX_HEADER { return Err("header too large"); }
        }
    }
}

pub fn run()->Result<(),Box<dyn std::error::Error>>{
    if std::env::args().skip(1).ne(["--bridge"]){return Err("--bridge is a standalone mode".into());}
    serve(false, ||false, |_|true)
}

fn session_deadline(unlimited:bool,now:Instant)->Option<Instant>{
    (!unlimited).then(||now+Duration::from_secs(1800))
}
fn request_deadline(session:Option<Instant>,now:Instant)->Instant{
    let request=now+Duration::from_secs(2);
    session.map_or(request,|d|d.min(request))
}
pub fn serve(unlimited:bool,mut stopped:impl FnMut()->bool, mut received:impl FnMut(Frame)->bool)->Result<(),Box<dyn std::error::Error>>{
    let key=std::env::var("SNOWBALL_BRIDGE_KEY").map_err(|_|"set SNOWBALL_BRIDGE_KEY first")?;
    if !bridge_protocol::valid_key(&key){return Err("bridge key must be 32 hexadecimal characters".into());}
    let listener=TcpListener::bind(ADDRESS)?;
    listener.set_nonblocking(true)?;
    let deadline=session_deadline(unlimited,Instant::now());
    let mut receiver=Receiver::default();
    let mut last_receipt:Option<Instant>=None;
    let mut idle_reported=false;
    let mut rejected=0u64;
    println!("Bridge v3 listening on {ADDRESS}; {}. No UI actions.",if unlimited{"no fixed session duration"}else{"30-minute maximum session"});
    while deadline.is_none_or(|d|Instant::now()<d)&&!stopped(){
        if !idle_reported&&last_receipt.is_some_and(|t|t.elapsed()>Duration::from_secs(60)){
            println!("No snapshot for 60s; last observation may be stale. No heartbeat guarantee.");
            idle_reported=true;
        }
        match listener.accept(){
            Ok((mut stream,peer))=>{
                if !peer.ip().is_loopback(){continue;}
                if stream.set_write_timeout(Some(Duration::from_millis(500))).is_err(){continue;}
                let limit=request_deadline(deadline,Instant::now());
                match read_request(&mut stream,&key,limit){
                    Ok(f) if receiver.accept(&f)=>{
                        let response=bridge_protocol::ack(f.seq);
                        let reply=format!("HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{response}",response.len());
                        last_receipt=Some(Instant::now());idle_reported=false;
                        println!("#{} {} | {} | {} / {}",f.seq,f.kind.wire(),f.snapshot.status.wire(),f.command.wire(),f.result.wire());
                        if f.kind!=bridge_protocol::Kind::End{
                            if let Some((b,c,m))=f.snapshot.inventory{println!("inventory: {b}/{c} | coins: {m}");}
                            else{println!("inventory: unavailable");}
                            if let Some((cooldown,batch))=f.snapshot.timing{println!("collect cooldown: {cooldown}s | refill threshold: {batch}");}
                            let [a,r,c,d]=f.snapshot.counters;
                            println!("accepted: {a} | rejected: {r} | cooldowns: {c} | duplicates: {d}");
                        }
                        if stream.write_all(reply.as_bytes()).is_err(){
                            return Err("snapshot accepted locally but acknowledgement failed; restart session".into());
                        }
                        if !received(f){return Err("diagnostic consumer stopped or queue full".into());}
                        if receiver.ended(){println!("Bridge ended by plugin. Rejected requests: {rejected}");return Ok(());}
                    }
                    refused=>{
                        rejected=rejected.saturating_add(1);
                        let reason=match refused{Ok(_)=>"invalid sequence or session ended",Err(reason)=>reason};
                        if rejected<=5||rejected%20==0{println!("Rejected bridge request #{rejected}: {reason}");}
                        let _=stream.write_all(b"HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
                    }
                }
            }
            Err(e) if e.kind()==io::ErrorKind::WouldBlock=>thread::sleep(Duration::from_millis(50)),
            Err(e)=>return Err(e.into()),
        }
    }
    println!("Bridge session {}. Rejected requests: {rejected}",if unlimited{"stopped"}else{"stopped or expired"});
    Ok(())
}
#[cfg(test)]
mod tests{
    use super::*;
    const KEY:&str="0123456789abcdef0123456789abcdef";
    fn request(extra:&str)->String{
        format!("POST {PATH} HTTP/1.1\r\nHost: {ADDRESS}\r\nContent-Type: text/plain\r\nAuthorization: Bearer {KEY}\r\nContent-Length: 30{extra}")
    }
    #[test]fn continuous_receiver_keeps_per_request_deadline(){
        let t=Instant::now();
        assert_eq!(session_deadline(true,t),None);
        assert_eq!(session_deadline(false,t),Some(t+Duration::from_secs(1800)));
        assert_eq!(request_deadline(None,t),t+Duration::from_secs(2));
        assert_eq!(request_deadline(Some(t+Duration::from_secs(1)),t),t+Duration::from_secs(1));
    }
    #[test]fn auth_and_headers(){
        assert_eq!(headers(request("").as_bytes(),KEY),Ok(30));
        for extra in ["\r\nContent-Length: 30","\r\nTransfer-Encoding: chunked","\r\nOrigin: https://example.com","\r\nExpect: 100-continue","\r\nHost: 127.0.0.1:48761"]{assert!(headers(request(extra).as_bytes(),KEY).is_err());}
        assert_eq!(headers(request("").as_bytes(),"wrong"),Err("pairing key mismatch"));
        assert!(headers(request("").replace("30","9999").as_bytes(),KEY).is_err());
        assert!(headers(request("").replace(PATH,"/v1/snapshot").as_bytes(),KEY).is_err());
        assert!(headers(request("").replace("Bearer ","").as_bytes(),KEY).is_err());
    }
    // Real loopback sockets, synthetic observations only. No UI or Discord.
    #[test]fn rejects_truncated_and_malformed_body(){
        let body="v3,1,start,missing,-,-,-,0,0,0,0,none,none,-,-";
        for (len,payload) in [(body.len()+1,body.to_owned()),(body.len(),body.replacen("v3","v2",1))]{
            let listener=TcpListener::bind("127.0.0.1:0").unwrap();
            let addr=listener.local_addr().unwrap();
            let client=thread::spawn(move||{
                let mut s=TcpStream::connect(addr).unwrap();
                let req=request("").replace("Content-Length: 30",&format!("Content-Length: {len}"));
                // Send the whole small fixture together and close the write side.
                s.write_all(format!("{req}\r\n\r\n{payload}").as_bytes()).unwrap();
                s.shutdown(std::net::Shutdown::Write).unwrap();
            });
            let (mut stream,_)=listener.accept().unwrap();
            let result=read_request(&mut stream,KEY,Instant::now()+Duration::from_secs(2));
            assert!(result.is_err());
            client.join().unwrap();
        }
    }
    #[test]fn actual_loopback_request(){
        let listener=TcpListener::bind("127.0.0.1:0").unwrap();
        let addr=listener.local_addr().unwrap();
        let body="v3,1,start,missing,-,-,-,0,0,0,0,none,none,-,-";
        let client=thread::spawn(move||{
            let mut s=TcpStream::connect(addr).unwrap();
            let req=request("").replace("Content-Length: 30",&format!("Content-Length: {}",body.len()));
            s.write_all(format!("{req}\r\n\r\n{body}").as_bytes()).unwrap();
        });
        let (mut stream,_)=listener.accept().unwrap();
        let frame=read_request(&mut stream,KEY,Instant::now()+Duration::from_secs(2)).unwrap();
        assert_eq!(frame.seq,1);client.join().unwrap();
    }
}
