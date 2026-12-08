//! Loopback diagnostic receiver. No UI actions or Discord requests.
use std::{io::{self, Read, Write}, net::{TcpListener, TcpStream}, time::{Duration, Instant}, thread};
use crate::bridge_protocol::{self,ADDRESS,PATH,MAX_BODY,Frame,Receiver};
const MAX_HEADER:usize=4096;
const OBSERVATION_CAPACITY:usize=32;
type Observation=(Frame,Instant);

#[derive(Default)]
struct QueueState{
    frames:std::collections::VecDeque<Observation>,
    closed:bool,
    fault:Option<&'static str>,
}

// One producer, one consumer. Capacity is reserved under the lock before
// ACK. In the unlimited observation path a failed ACK write does not revoke
// an already authenticated frame; the identical retransmission is re-ACKed
// by the same receiver without publishing or logging the frame twice.
// The bounded path retains the original strict ACK failure semantics.
#[derive(Default)]
pub struct ObservationQueue{
    state:std::sync::Mutex<QueueState>,
    changed:std::sync::Condvar,
}
impl ObservationQueue{
    pub fn publish(&self,frame:Frame,ack:impl FnOnce()->io::Result<()>)->Result<(),&'static str>{
        self.publish_inner(frame,ack,false)
    }
    #[cfg(any(windows,test))]
    pub fn publish_recoverable(&self,frame:Frame,ack:impl FnOnce()->io::Result<()>)->Result<(),&'static str>{
        self.publish_inner(frame,ack,true)
    }
    fn publish_inner(&self,frame:Frame,ack:impl FnOnce()->io::Result<()>,recoverable:bool)->Result<(),&'static str>{
        let mut state=self.state.lock().map_err(|_|"diagnostic queue lock poisoned")?;
        if state.closed||state.fault.is_some(){return Err("diagnostic queue closed or failed");}
        if state.frames.len()>=OBSERVATION_CAPACITY{
            state.fault=Some("diagnostic consumer queue full; no acknowledgement");
            self.changed.notify_all();
            return Err("diagnostic consumer queue full; no acknowledgement");
        }
        let received_at=Instant::now();
        if ack().is_err(){
            if !recoverable{
                state.fault=Some("snapshot acknowledgement failed; restart session");
                self.changed.notify_all();
                return Err("snapshot acknowledgement failed; restart session");
            }
            println!("Bridge ACK interrupted; authenticated observation retained.");
        }
        state.frames.push_back((frame,received_at));
        self.changed.notify_all();
        Ok(())
    }
    pub fn finish(&self,failed:bool){
        if let Ok(mut state)=self.state.lock(){
            state.closed=true;
            if failed&&state.fault.is_none(){state.fault=Some("diagnostic receiver failed");}
        }
        self.changed.notify_all();
    }
    fn take(state:&mut QueueState)->Result<Option<Observation>,&'static str>{
        if let Some(reason)=state.fault{return Err(reason);}
        if let Some(frame)=state.frames.pop_front(){return Ok(Some(frame));}
        if state.closed{return Err("diagnostic receiver disconnected");}
        Ok(None)
    }
    pub fn poll(&self)->Result<Option<Observation>,&'static str>{
        let mut state=self.state.lock().map_err(|_|"diagnostic queue lock poisoned")?;
        Self::take(&mut state)
    }
    pub fn recv_timeout(&self,timeout:Duration)->Result<Observation,&'static str>{
        let started=Instant::now();
        let mut state=self.state.lock().map_err(|_|"diagnostic queue lock poisoned")?;
        loop{
            if let Some(frame)=Self::take(&mut state)?{return Ok(frame);}
            let remaining=timeout.saturating_sub(started.elapsed());
            if remaining.is_zero(){return Err("diagnostic observation wait timed out");}
            let (next,_)=self.changed.wait_timeout(state,remaining)
                .map_err(|_|"diagnostic queue lock poisoned")?;
            state=next;
        }
    }
}

// Passive observation is independent of the input loop. A quiet receiver
// is not a disconnect; keep consuming until the transport actually ends.
#[cfg(any(windows,test))]
pub fn drain_passive(mut receive:impl FnMut()->Result<Observation,&'static str>){
    loop{
        match receive(){
            Ok(_)|Err("diagnostic observation wait timed out")=>{},
            Err(_)=>break,
        }
    }
}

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
        if remaining.is_zero() { return Err("TCP request deadline exceeded"); }
        stream.set_read_timeout(Some(remaining.min(Duration::from_millis(500)))).map_err(|_|"read timeout setup failed")?;
        let count = match stream.read(&mut chunk) {
            Ok(n)=>n,
            Err(e) if matches!(e.kind(),io::ErrorKind::TimedOut|io::ErrorKind::WouldBlock|io::ErrorKind::Interrupted)=>continue,
            Err(_)=>return Err("TCP read failed"),
        };
        if Instant::now()>=deadline{return Err("TCP request deadline exceeded");}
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
    serve_authenticated(false,true,||false,|_,stream,reply|stream.write_all(reply)
        .map_err(|_|"snapshot acknowledgement failed; restart session"))
}

fn session_deadline(unlimited:bool,now:Instant)->Option<Instant>{
    (!unlimited).then(||now+Duration::from_secs(1800))
}
fn request_deadline(session:Option<Instant>,now:Instant)->Instant{
    let request=now+Duration::from_secs(2);
    session.map_or(request,|d|d.min(request))
}
pub fn serve(unlimited:bool,stopped:impl FnMut()->bool,
    deliver:impl FnMut(Frame,&mut TcpStream,&[u8])->Result<(),&'static str>)
    ->Result<(),Box<dyn std::error::Error>>{
    serve_authenticated(unlimited,false,stopped,deliver)
}
fn serve_authenticated(unlimited:bool,passive_reset:bool,stopped:impl FnMut()->bool,
    deliver:impl FnMut(Frame,&mut TcpStream,&[u8])->Result<(),&'static str>)
    ->Result<(),Box<dyn std::error::Error>>{
    let key=std::env::var("SNOWBALL_BRIDGE_KEY").map_err(|_|"set SNOWBALL_BRIDGE_KEY first")?;
    if !bridge_protocol::valid_key(&key){return Err("bridge key must be 32 hexadecimal characters".into());}
    serve_listener(TcpListener::bind(ADDRESS)?,&key,unlimited,passive_reset,stopped,deliver)
}
// Only standalone receive-only diagnostics and the receive-only fallback
// may request a new baseline. Receivers capable of input must remain strict.
#[cfg(windows)]
pub fn serve_passive(stopped:impl FnMut()->bool,
    deliver:impl FnMut(Frame,&mut TcpStream,&[u8])->Result<(),&'static str>)
    ->Result<(),Box<dyn std::error::Error>>{
    serve_authenticated(true,true,stopped,deliver)
}
fn acknowledgement(seq:u64)->String{
    let response=bridge_protocol::ack(seq);
    format!("HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{response}",response.len())
}
// Lifetime of authenticated observation evidence is not the lifetime of a
// TCP listening socket. Rebinding the socket must not reset sequence or ACK
// deduplication. Delivery/queue faults remain separate, terminal errors.
#[derive(Default)]
struct ListenerSession{
    receiver:Receiver,
    last_committed:Option<Frame>,
    last_receipt:Option<Instant>,
    idle_reported:bool,
    rejected:u64,
}
enum ListenerExit{Finished,Transport(io::Error)}
fn serve_listener(listener:TcpListener,key:&str,unlimited:bool,passive_reset:bool,stopped:impl FnMut()->bool,
    deliver:impl FnMut(Frame,&mut TcpStream,&[u8])->Result<(),&'static str>)
    ->Result<(),Box<dyn std::error::Error>>{
    serve_listener_with(listener,key,unlimited,passive_reset,stopped,deliver,
        |address|TcpListener::bind(address),|listener|listener.accept())
}
fn serve_listener_with(mut listener:TcpListener,key:&str,unlimited:bool,passive_reset:bool,mut stopped:impl FnMut()->bool,
    mut deliver:impl FnMut(Frame,&mut TcpStream,&[u8])->Result<(),&'static str>,
    mut bind:impl FnMut(std::net::SocketAddr)->io::Result<TcpListener>,
    mut accept:impl FnMut(&TcpListener)->io::Result<(TcpStream,std::net::SocketAddr)>)
    ->Result<(),Box<dyn std::error::Error>>{
    let address=listener.local_addr()?;
    let deadline=session_deadline(unlimited,Instant::now());
    let mut session=ListenerSession::default();
    println!("Bridge v3 listening on {ADDRESS}; {}. No UI actions.",if unlimited{"no fixed session duration"}else{"30-minute maximum session"});
    loop{
        let exit=match listener.set_nonblocking(true){
            Ok(())=>receive_segment(&mut session,key,unlimited,passive_reset,deadline,
                &mut stopped,&mut deliver,||accept(&listener))?,
            Err(e)=>ListenerExit::Transport(e),
        };
        match exit{
            ListenerExit::Finished=>return Ok(()),
            ListenerExit::Transport(e) if !unlimited=>return Err(e.into()),
            ListenerExit::Transport(e)=>{
                // Never declare a new stream or clear the consumer queue.
                // Keep the receiver's exact last committed frame across
                // the replacement socket, including any interrupted ACK.
                println!("Bridge listener unavailable: {e}; retaining observation history.");
                drop(listener);
                let mut failed=0u32;
                loop{
                    if stopped(){return Ok(());}
                    match bind(address){
                        Ok(rebound)=>{listener=rebound;break;},
                        Err(e)=>{
                            failed=failed.saturating_add(1);
                            if failed==1||failed%20==0{println!("Bridge listener rebind unavailable: {e}");}
                            thread::sleep(Duration::from_millis(250));
                        }
                    }
                }
                println!("Bridge listener rebound: same observation history retained.");
            },
        }
    }
}
fn receive_segment(session:&mut ListenerSession,key:&str,unlimited:bool,passive_reset:bool,deadline:Option<Instant>,
    stopped:&mut impl FnMut()->bool,deliver:&mut impl FnMut(Frame,&mut TcpStream,&[u8])->Result<(),&'static str>,
    mut accept:impl FnMut()->io::Result<(TcpStream,std::net::SocketAddr)>)
    ->Result<ListenerExit,Box<dyn std::error::Error>>{
    let ListenerSession{receiver,last_committed,last_receipt,idle_reported,rejected}=session;
    while deadline.is_none_or(|d|Instant::now()<d)&&!stopped(){
        if !*idle_reported&&last_receipt.is_some_and(|t|t.elapsed()>Duration::from_secs(60)){
            println!("No snapshot for 60s; last observation may be stale. No heartbeat guarantee.");
            *idle_reported=true;
        }
        match accept(){
            Ok((mut stream,peer))=>{
                if !peer.ip().is_loopback(){continue;}
                if stream.set_write_timeout(Some(Duration::from_millis(500))).is_err(){continue;}
                let limit=request_deadline(deadline,Instant::now());
                match read_request(&mut stream,key,limit){
                    // Only the exact latest committed frame on this live
                    // authenticated stream may be acknowledged a second time.
                    // An older frame or a same-sequence mutation is rejected.
                    Ok(f) if unlimited&&*last_committed==Some(f)=>{
                        *last_receipt=Some(Instant::now());*idle_reported=false;
                        if stream.write_all(acknowledgement(f.seq).as_bytes()).is_err(){
                            println!("Bridge retransmission ACK interrupted.");
                        }
                    }
                    // Only an authenticated, valid noninitial frame sent
                    // to a completely fresh passive receiver may request reset.
                    // Do not publish, acknowledge or log it as an observation.
                    Ok(f) if passive_reset&&last_committed.is_none()&&f.seq>1=>{
                        let body=bridge_protocol::PASSIVE_RESET;
                        let reply=format!("HTTP/1.1 409 Conflict\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len());
                        let _=stream.write_all(reply.as_bytes());
                    }
                    Ok(f) if receiver.accept(&f)=>{
                        let reply=acknowledgement(f.seq);
                        *last_receipt=Some(Instant::now());*idle_reported=false;
                        println!("#{} {} | {} | {} / {}",f.seq,f.kind.wire(),f.snapshot.status.wire(),f.command.wire(),f.result.wire());
                        if f.kind!=bridge_protocol::Kind::End{
                            if let Some((b,c,m))=f.snapshot.inventory{println!("inventory: {b}/{c} | coins: {m}");}
                            else{println!("inventory: unavailable");}
                            if let Some((cooldown,batch))=f.snapshot.timing{println!("collect cooldown: {cooldown}s | refill threshold: {batch}");}
                            let [a,r,c,d]=f.snapshot.counters;
                            println!("accepted: {a} | rejected: {r} | cooldowns: {c} | duplicates: {d}");
                        }
                        deliver(f,&mut stream,reply.as_bytes())?;
                        *last_committed=Some(f);
                        if receiver.ended(){println!("Bridge ended by plugin. Rejected requests: {rejected}");return Ok(ListenerExit::Finished);}
                    }
                    refused=>{
                        *rejected=rejected.saturating_add(1);
                        let reason=match refused{Ok(_)=>"invalid sequence or session ended",Err(reason)=>reason};
                        if *rejected<=5||*rejected%20==0{println!("Rejected bridge request #{rejected}: {reason}");}
                        let reply=match reason{
                            "TCP request deadline exceeded"=>b"HTTP/1.1 408 Request Timeout\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".as_slice(),
                            _=>b"HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".as_slice(),
                        };
                        let _=stream.write_all(reply);
                    }
                }
            }
            Err(e) if e.kind()==io::ErrorKind::WouldBlock=>thread::sleep(Duration::from_millis(50)),
            Err(e) if e.kind()==io::ErrorKind::Interrupted=>continue,
            Err(e)=>return Ok(ListenerExit::Transport(e)),
        }
    }
    println!("Bridge session {}. Rejected requests: {rejected}",if unlimited{"stopped"}else{"stopped or expired"});
    Ok(ListenerExit::Finished)
}
#[cfg(test)]
mod tests{
    use super::*;
    const KEY:&str="0123456789abcdef0123456789abcdef";
    fn request(extra:&str)->String{
        format!("POST {PATH} HTTP/1.1\r\nHost: {ADDRESS}\r\nContent-Type: text/plain\r\nAuthorization: Bearer {KEY}\r\nContent-Length: 30{extra}")
    }
    fn fixture_frame()->Frame{
        Frame::parse(b"v3,1,start,missing,-,-,-,0,0,0,0,none,none,-,-").unwrap()
    }
    #[test]fn passive_drain_survives_idle_periods_and_preserves_receiver_order(){
        let q=ObservationQueue::default();
        for seq in 1..=4{
            let mut f=fixture_frame();f.seq=seq;
            q.publish(f,||Ok(())).unwrap();
        }
        q.finish(false);
        let mut calls=0;
        let mut seen=Vec::new();
        drain_passive(||{
            calls+=1;
            if matches!(calls,1|3|5){return Err("diagnostic observation wait timed out");}
            let observation=q.recv_timeout(Duration::ZERO)?;
            seen.push(observation.0.seq);
            Ok(observation)
        });
        assert_eq!(seen,vec![1,2,3,4]);
        assert_eq!(calls,8);
    }
    #[test]fn observation_queue_reserves_capacity_before_ack(){
        let q=ObservationQueue::default();
        for seq in 1..=OBSERVATION_CAPACITY{
            let mut f=fixture_frame();f.seq=seq as u64;
            q.publish(f,||Ok(())).unwrap();
        }
        let mut called=false;
        assert!(q.publish(fixture_frame(),||{called=true;Ok(())}).is_err());
        assert!(!called);
        assert!(q.poll().is_err());
        assert!(q.publish(fixture_frame(),||panic!("faulted queue must not ack")).is_err());
    }
    #[test]fn observation_queue_ack_failure_invalidates_pending_frames(){
        let q=ObservationQueue::default();
        q.publish(fixture_frame(),||Ok(())).unwrap();
        assert!(q.publish(fixture_frame(),||Err(io::Error::other("fixture failure"))).is_err());
        assert!(q.poll().is_err());
        assert_eq!(q.state.lock().unwrap().frames.len(),1);
    }
    #[test]fn unlimited_ack_loss_replays_only_identical_latest_frame_once(){
        use crate::bridge_protocol::{Kind,Snapshot,Command,ResultCode};
        let listener=TcpListener::bind("127.0.0.1:0").unwrap();
        let addr=listener.local_addr().unwrap();
        let q=std::sync::Arc::new(ObservationQueue::default());
        let producer=q.clone();
        let worker=thread::spawn(move||{
            serve_listener(listener,KEY,true,false,||false,|f,stream,reply|
                producer.publish_recoverable(f,||{
                    if f.seq==1{Err(io::Error::other("fixture lost ACK"))}
                    else{stream.write_all(reply)}
                })).unwrap();
        });
        let send=|frame:Frame|{
            let body=frame.encode();
            let req=request("").replace("Content-Length: 30",&format!("Content-Length: {}",body.len()));
            let mut s=TcpStream::connect(addr).unwrap();
            s.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
            s.write_all(format!("{req}\r\n\r\n{body}").as_bytes()).unwrap();
            let mut reply=String::new();s.read_to_string(&mut reply).unwrap();reply
        };
        let first=fixture_frame();
        assert_eq!(send(first),"");
        let mut mutation=first;mutation.snapshot.counters[0]+=1;
        assert!(send(mutation).starts_with("HTTP/1.1 400"));
        assert!(send(first).ends_with("OK v3 1"));
        assert!(send(first).ends_with("OK v3 1"));
        let second=Frame{seq:2,kind:Kind::Snapshot,..first};
        assert!(send(second).ends_with("OK v3 2"));
        assert!(send(first).starts_with("HTTP/1.1 400"));
        let end=Frame{seq:3,kind:Kind::End,snapshot:Snapshot::EMPTY,command:Command::None,result:ResultCode::None};
        assert!(send(end).ends_with("OK v3 3"));
        worker.join().unwrap();
        for expected in [first,second,end]{assert_eq!(q.poll().unwrap().unwrap().0,expected);}
        assert!(q.poll().unwrap().is_none());
    }
    #[test]fn listener_rebind_preserves_authenticated_sequence_and_lost_ack(){
        use crate::bridge_protocol::{Kind,Snapshot,Command,ResultCode};
        let initial=TcpListener::bind("127.0.0.1:0").unwrap();
        let initial_addr=initial.local_addr().unwrap();
        let replacement=TcpListener::bind("127.0.0.1:0").unwrap();
        let replacement_addr=replacement.local_addr().unwrap();
        let worker=thread::spawn(move||{
            let mut seen=Vec::new();
            let mut replacement=Some(replacement);
            let mut accepted=0u32;
            let mut injected=false;
            let mut bind_attempts=0u32;
            serve_listener_with(initial,KEY,true,false,||false,|f,stream,reply|{
                seen.push(f);
                // Simulate an interrupted ACK on the original socket.
                if f.seq==1{Ok(())}else{stream.write_all(reply).map_err(|_|"fixture ACK failed")}
            },|address|{
                assert_eq!(address,initial_addr);
                bind_attempts+=1;
                if bind_attempts==1{return Err(io::Error::other("fixture bind unavailable"));}
                replacement.take().ok_or_else(||io::Error::other("unexpected additional rebind"))
            },|listener|{
                if accepted==1&&!injected{
                    injected=true;
                    return Err(io::Error::other("fixture listener failure"));
                }
                let result=listener.accept();
                if result.is_ok(){accepted+=1;}
                result
            }).unwrap();
            assert!(injected);assert_eq!(bind_attempts,2);
            seen
        });
        let send=|address,frame:Frame|{
            let body=frame.encode();
            let req=request("").replace("Content-Length: 30",&format!("Content-Length: {}",body.len()));
            let mut stream=TcpStream::connect(address).unwrap();
            stream.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
            stream.write_all(format!("{req}\r\n\r\n{body}").as_bytes()).unwrap();
            let mut reply=String::new();stream.read_to_string(&mut reply).unwrap();reply
        };
        let first=fixture_frame();
        assert_eq!(send(initial_addr,first),"");
        let mut mutation=first;mutation.snapshot.counters[0]+=1;
        assert!(send(replacement_addr,mutation).starts_with("HTTP/1.1 400"));
        assert!(send(replacement_addr,first).ends_with("OK v3 1"));
        let gap=Frame{seq:4,kind:Kind::Snapshot,..first};
        assert!(send(replacement_addr,gap).starts_with("HTTP/1.1 400"));
        let second=Frame{seq:2,kind:Kind::Snapshot,..first};
        assert!(send(replacement_addr,second).ends_with("OK v3 2"));
        let end=Frame{seq:3,kind:Kind::End,snapshot:Snapshot::EMPTY,command:Command::None,result:ResultCode::None};
        assert!(send(replacement_addr,end).ends_with("OK v3 3"));
        assert_eq!(worker.join().unwrap(),vec![first,second,end]);
    }
    #[test]fn bounded_listener_does_not_rebind_after_transport_error(){
        let listener=TcpListener::bind("127.0.0.1:0").unwrap();
        let error=serve_listener_with(listener,KEY,false,false,||false,|_,_,_|panic!("no frame expected"),
            |_|panic!("bounded receiver must not rebind"),
            |_|Err(io::Error::other("fixture listener failure"))).unwrap_err();
        assert_eq!(error.to_string(),"fixture listener failure");
    }
    #[test]fn listener_rebind_observes_stop_even_while_bind_is_unavailable(){
        let listener=TcpListener::bind("127.0.0.1:0").unwrap();
        let stop=std::cell::Cell::new(false);
        let mut calls=0;
        serve_listener_with(listener,KEY,true,false,||stop.get(),|_,_,_|panic!("no frame expected"),
            |_|{calls+=1;stop.set(true);Err(io::Error::other("fixture bind unavailable"))},
            |_|Err(io::Error::other("fixture listener failure"))).unwrap();
        assert_eq!(calls,1);
    }
    #[test]fn fresh_passive_listener_requests_reset_without_accepting_old_history(){
        use crate::bridge_protocol::{Kind,Snapshot,Command,ResultCode};
        for (unlimited,passive) in [(false,false),(false,true),(true,false),(true,true)]{
            let listener=TcpListener::bind("127.0.0.1:0").unwrap();
            let addr=listener.local_addr().unwrap();
            let worker=thread::spawn(move||{
                let mut seen=Vec::new();
                serve_listener(listener,KEY,unlimited,passive,||false,|f,stream,reply|{
                    seen.push(f);
                    stream.write_all(reply).map_err(|_|"fixture ACK failed")
                }).unwrap();
                seen
            });
            let send=|frame:Frame,key:&str|{
                let body=frame.encode();
                let req=request("").replace(KEY,key).replace("Content-Length: 30",&format!("Content-Length: {}",body.len()));
                let mut stream=TcpStream::connect(addr).unwrap();
                stream.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
                stream.write_all(format!("{req}\r\n\r\n{body}").as_bytes()).unwrap();
                let mut reply=String::new();stream.read_to_string(&mut reply).unwrap();reply
            };
            let first=fixture_frame();
            let old=Frame{seq:5,kind:Kind::Snapshot,..first};
            assert!(send(old,"ffffffffffffffffffffffffffffffff").starts_with("HTTP/1.1 400"));
            let reply=send(old,KEY);
            if passive{
                assert!(reply.starts_with("HTTP/1.1 409"));
                assert!(reply.ends_with(bridge_protocol::PASSIVE_RESET));
            }else{assert!(reply.starts_with("HTTP/1.1 400"));}
            assert!(send(first,KEY).ends_with("OK v3 1"));
            assert!(send(old,KEY).starts_with("HTTP/1.1 400"));
            let end=Frame{seq:2,kind:Kind::End,snapshot:Snapshot::EMPTY,command:Command::None,result:ResultCode::None};
            assert!(send(end,KEY).ends_with("OK v3 2"));
            assert_eq!(worker.join().unwrap(),vec![first,end]);
        }
    }
    #[test]fn observation_queue_preserves_fifo_and_distinguishes_close(){
        let q=ObservationQueue::default();
        assert!(q.poll().unwrap().is_none());
        for seq in 1..=3{
            let mut f=fixture_frame();f.seq=seq;
            q.publish(f,||Ok(())).unwrap();
        }
        q.finish(false);
        for seq in 1..=3{assert_eq!(q.poll().unwrap().unwrap().0.seq,seq);}
        assert!(q.poll().is_err());
        assert!(q.publish(fixture_frame(),||panic!("closed queue must not ack")).is_err());
        let failed=ObservationQueue::default();
        failed.publish(fixture_frame(),||Ok(())).unwrap();
        failed.finish(true);
        assert!(failed.poll().is_err());
    }
    #[test]fn observation_queue_wait_preserves_timeout_and_fault(){
        let q=ObservationQueue::default();
        assert_eq!(q.recv_timeout(Duration::ZERO).unwrap_err(),"diagnostic observation wait timed out");
        q.publish(fixture_frame(),||Ok(())).unwrap();
        assert_eq!(q.recv_timeout(Duration::ZERO).unwrap().0.seq,1);
        q.finish(true);
        assert_eq!(q.recv_timeout(Duration::from_secs(1)).unwrap_err(),"diagnostic receiver failed");
    }
    #[test]fn observation_queue_wait_observes_published_frame(){
        let q=std::sync::Arc::new(ObservationQueue::default());
        let producer=q.clone();
        let worker=thread::spawn(move||producer.publish(fixture_frame(),||Ok(())));
        assert_eq!(q.recv_timeout(Duration::from_secs(2)).unwrap().0.seq,1);
        worker.join().unwrap().unwrap();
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
    #[test]fn split_request_survives_single_read_timeout(){
        let listener=TcpListener::bind("127.0.0.1:0").unwrap();
        let addr=listener.local_addr().unwrap();
        let body=fixture_frame().encode();
        let client=thread::spawn(move||{
            let mut s=TcpStream::connect(addr).unwrap();
            let req=request("").replace("Content-Length: 30",&format!("Content-Length: {}",body.len()));
            s.write_all(format!("{req}\r\n\r\n").as_bytes()).unwrap();
            thread::sleep(Duration::from_millis(700));
            s.write_all(body.as_bytes()).unwrap();
        });
        let (mut stream,_)=listener.accept().unwrap();
        let frame=read_request(&mut stream,KEY,Instant::now()+Duration::from_secs(2)).unwrap();
        assert_eq!(frame.seq,1);
        client.join().unwrap();
    }
    #[test]fn stalled_request_does_not_extend_absolute_deadline(){
        let listener=TcpListener::bind("127.0.0.1:0").unwrap();
        let addr=listener.local_addr().unwrap();
        let client=TcpStream::connect(addr).unwrap();
        let (mut stream,_)=listener.accept().unwrap();
        let start=Instant::now();
        assert_eq!(read_request(&mut stream,KEY,start+Duration::from_millis(650)).unwrap_err(),"TCP request deadline exceeded");
        assert!(start.elapsed()>=Duration::from_millis(650));
        drop(client);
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
