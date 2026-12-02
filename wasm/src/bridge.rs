//! Bounded diagnostic publisher state, independent of Sunbird.
use crate::bridge_protocol::{Command,Frame,Kind,ResultCode,Snapshot};
use std::collections::VecDeque;
const LIMIT:usize=16;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Phase{Idle,Starting,Active,Ending,Ended,Failed}
pub struct Session{
    pub phase:Phase,
    pub status:&'static str,
    pub last_ack:Option<u64>,
    pub last_ack_time:Option<u64>,
    next:u64,
    queue:VecDeque<Frame>,
    last_snapshot:Option<Snapshot>,
    pub account_epoch:u64,
    pub key:String,
}
impl Default for Session{
    fn default()->Self{Self{phase:Phase::Idle,status:"Bridge not started",last_ack:None,last_ack_time:None,next:1,
        queue:VecDeque::new(),last_snapshot:None,account_epoch:0,key:String::new()}}
}
impl Session{
    pub fn live(&self)->bool{matches!(self.phase,Phase::Starting|Phase::Active|Phase::Ending)}
    pub fn publishing(&self)->bool{matches!(self.phase,Phase::Starting|Phase::Active)}
    pub fn fail(&mut self,status:&'static str){
        self.phase=Phase::Failed;self.status=status;self.queue.clear();self.key.clear();
    }
    pub fn start(&mut self,epoch:u64,key:String,snapshot:Snapshot){
        *self=Self::default();self.phase=Phase::Starting;self.status="Bridge starting";
        self.account_epoch=epoch;self.key=key;
        self.enqueue(Kind::Start,snapshot,Command::None,ResultCode::None);
    }
    fn enqueue(&mut self,kind:Kind,snapshot:Snapshot,command:Command,result:ResultCode){
        if self.queue.len()>=LIMIT{self.fail("Bridge stopped: queue full");return;}
        let Some(next)=self.next.checked_add(1)else{self.fail("Bridge stopped: sequence exhausted");return;};
        let frame=Frame{seq:self.next,kind,snapshot,command,result};
        if !frame.valid(){self.fail("Bridge stopped: invalid frame");return;}
        self.next=next;
        self.last_snapshot=Some(snapshot);self.queue.push_back(frame);
    }
    pub fn observe(&mut self,snapshot:Snapshot,event:Option<(Command,ResultCode)>,manual:bool){
        if !self.publishing(){return;}
        if let Some((command,result))=event{
            self.enqueue(Kind::Event,snapshot,command,result);
        }else if manual||self.last_snapshot!=Some(snapshot){
            self.enqueue(Kind::Snapshot,snapshot,Command::None,ResultCode::None);
        }
    }
    pub fn end(&mut self){
        if !self.publishing(){return;}
        self.phase=Phase::Ending;self.status="Bridge stopping";
        self.enqueue(Kind::End,Snapshot::EMPTY,Command::None,ResultCode::None);
    }
    pub fn pop(&mut self)->Option<Frame>{if self.live(){self.queue.pop_front()}else{None}}
    pub fn has_pending(&self)->bool{!self.queue.is_empty()}
    pub fn acknowledged(&mut self,frame:Frame,time:u64){
        if !self.live(){return;}
        if self.last_ack.unwrap_or(0).checked_add(1)!=Some(frame.seq){self.fail("Bridge stopped: unexpected acknowledgement");return;}
        self.last_ack=Some(frame.seq);self.last_ack_time=Some(time);
        if frame.kind==Kind::End{self.phase=Phase::Ended;self.status="Bridge stopped";self.key.clear();}
        else if self.phase!=Phase::Ending{self.phase=Phase::Active;self.status="Bridge acknowledged";}
    }
}
/// A validated shop quote provides the observed shovel effect, not a level formula.
pub fn attach_timing(snapshot:Snapshot,stats:&crate::core::Stats,shop:Option<&crate::economy::Shop>)->Snapshot{
    match shop.and_then(|q|q.input(stats)){
        Some(input)=>snapshot.with_timing(stats.cooldown,input.current[1]),
        None=>snapshot,
    }
}
/// Classification is based on the verified Tracker outcome, not raw text alone.
/// A recognized refusal may still leave Tracker stale.
pub fn classify(command:Command,parsed:ResultCode,outcome:&str)->Option<(Command,ResultCode)>{
    if command==Command::None{return None;}
    let result=match outcome{
        "ignored old response"=>return None,
        "duplicate"=>ResultCode::Duplicate,
        "stats accepted" if command==Command::Stats=>ResultCode::Stats,
        "event accepted" if matches!(parsed,ResultCode::Collected|ResultCode::Hit|ResultCode::Miss|ResultCode::Purchase)=>parsed,
        "cooldown; unchanged"=>ResultCode::Cooldown,
        "empty; unchanged"=>ResultCode::Empty,
        "shop observed; not imported"=>ResultCode::Shop,
        "waiting for fresh stats"=>ResultCode::Unverified,
        "self target; unchanged" if command==Command::Throw=>ResultCode::SelfTarget,
        "immune target; unchanged" if command==Command::Throw=>ResultCode::Rejected,
        "inventory full; unchanged" if command==Command::Collect=>ResultCode::Rejected,
        _=>ResultCode::Rejected,
    };
    Some((command,result))
}
#[cfg(test)]
mod tests{
    use super::*;
    fn started()->Session{let mut s=Session::default();s.start(1,"key".into(),Snapshot::EMPTY);s}
    #[test]fn timing_requires_matching_quote(){
        use crate::{core::Stats,economy::Shop};
        let s=Stats{balls:12,capacity:20,coins:424,hits:7,misses:1,times_hit:0,collected:20,chance:74,cooldown:18,upgrades:[(5,10),(5,5),(6,10),(3,5)]};
        let snapshot=Snapshot::new(false,Some((12,20,424)),[1,0,0,0]);
        let mut q=Shop{coins:351,levels:s.upgrades,current:[20,6,74,18],offers:vec![]};
        assert_eq!(attach_timing(snapshot,&s,None).timing,None);
        assert_eq!(attach_timing(snapshot,&s,Some(&q)).timing,Some((18,6)));
        q.levels[1]=(4,5);
        assert_eq!(attach_timing(snapshot,&s,Some(&q)).timing,None);
        q.levels=s.upgrades;
        assert_eq!(attach_timing(Snapshot::EMPTY,&s,Some(&q)).timing,None);
    }
    #[test]fn ordered_start_event_stop(){
        let mut s=started();let f=s.pop().unwrap();assert_eq!(f.kind,Kind::Start);
        s.acknowledged(f,10);assert_eq!(s.phase,Phase::Active);
        s.observe(Snapshot::EMPTY,Some((Command::Collect,ResultCode::Cooldown)),false);
        s.end();let f=s.pop().unwrap();assert_eq!(f.seq,2);s.acknowledged(f,11);
        let f=s.pop().unwrap();assert_eq!(f.kind,Kind::End);s.acknowledged(f,12);
        assert_eq!(s.phase,Phase::Ended);assert!(s.key.is_empty());assert_eq!(s.last_ack,Some(3));
    }
    #[test]fn unchanged_state_does_not_send(){
        let mut s=started();s.pop();s.observe(Snapshot::EMPTY,None,false);assert!(!s.has_pending());
        s.observe(Snapshot::EMPTY,None,true);assert_eq!(s.pop().unwrap().kind,Kind::Snapshot);
    }
    #[test]fn queue_overflow_fails_closed(){
        let mut s=started();for _ in 0..LIMIT{s.observe(Snapshot::EMPTY,None,true);}
        assert_eq!(s.phase,Phase::Failed);assert!(s.pop().is_none());assert!(s.key.is_empty());
    }
    #[test]fn failure_clears_pending_and_ignores_late_ack(){
        let mut s=started();let f=s.pop().unwrap();s.observe(Snapshot::EMPTY,None,true);
        s.fail("account changed");s.acknowledged(f,10);assert_eq!(s.phase,Phase::Failed);assert!(!s.has_pending());
        s.observe(Snapshot::EMPTY,None,true);assert!(s.pop().is_none());
    }
    #[test]fn ack_sequence_checked(){
        let mut s=started();let mut f=s.pop().unwrap();f.seq=2;s.acknowledged(f,1);assert_eq!(s.phase,Phase::Failed);
    }
    #[test]fn classification_does_not_claim_unverified_success(){
        assert_eq!(classify(Command::Throw,ResultCode::Hit,"waiting for fresh stats"),Some((Command::Throw,ResultCode::Unverified)));
        assert_eq!(classify(Command::Throw,ResultCode::Hit,"throw inventory or reward mismatch"),Some((Command::Throw,ResultCode::Rejected)));
        assert_eq!(classify(Command::Throw,ResultCode::Miss,"event accepted"),Some((Command::Throw,ResultCode::Miss)));
        assert_eq!(classify(Command::Throw,ResultCode::None,"self target; unchanged"),Some((Command::Throw,ResultCode::SelfTarget)));
        assert_eq!(classify(Command::Throw,ResultCode::None,"immune target; unchanged"),Some((Command::Throw,ResultCode::Rejected)));
        assert_eq!(classify(Command::Collect,ResultCode::Collected,"duplicate"),Some((Command::Collect,ResultCode::Duplicate)));
        assert_eq!(classify(Command::Collect,ResultCode::Collected,"ignored old response"),None);
    }
}
