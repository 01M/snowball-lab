//! Bounded diagnostic publisher state, independent of Sunbird.
use crate::bridge_protocol::{Command,Frame,Kind,ResultCode,Snapshot};
use std::collections::VecDeque;
const LIMIT:usize=16;
const ENDING_RETRY_LIMIT:u32=8;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Phase{Idle,Starting,Active,Ending,Ended,Failed}
pub struct Session{
    pub phase:Phase,
    pub status:&'static str,
    pub last_ack:Option<u64>,
    pub last_ack_time:Option<u64>,
    next:u64,
    transport_failures:u32,
    queue:VecDeque<Frame>,
    last_snapshot:Option<Snapshot>,
    pub account_epoch:u64,
    pub key:String,
}
impl Default for Session{
    fn default()->Self{Self{phase:Phase::Idle,status:"Bridge not started",last_ack:None,last_ack_time:None,next:1,transport_failures:0,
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
        // Explicit stop must not inherit an exhausted retry count from an
        // earlier active outage. Give the terminal drain its own budget.
        self.transport_failures=0;
        self.enqueue(Kind::End,Snapshot::EMPTY,Command::None,ResultCode::None);
    }
    // The head is retained until its exact acknowledgement arrives. No
    // mutation, sequence change or action request is involved in retrying it.
    pub fn pending(&self)->Option<Frame>{if self.live(){self.queue.front().copied()}else{None}}
    pub fn transport_retry(&mut self,frame:Frame)->Option<u32>{
        if !self.live(){return None;}
        if self.pending()!=Some(frame){self.fail("Bridge stopped: retry frame mismatch");return None;}
        // Active observation delivery is not a finite attempt budget:
        // a transport outage does not invalidate already queued evidence.
        // Explicitly ending a stream remains bounded.
        if self.phase==Phase::Ending&&self.transport_failures>=ENDING_RETRY_LIMIT{
            self.fail("Bridge stopped: terminal transport retry budget exhausted");return None;
        }
        let delay=500u32.checked_shl(self.transport_failures.min(4)).unwrap_or(8000);
        self.transport_failures=self.transport_failures.saturating_add(1);
        self.status=if self.phase==Phase::Ending{"Bridge stopping: transport retry"}else{"Bridge waiting: transport retry"};
        Some(delay)
    }
    pub fn restart_passive(&mut self,frame:Frame,snapshot:Snapshot)->bool{
        if !self.publishing()||frame.seq<=1||self.pending()!=Some(frame){return false;}
        // Old queued observations are not acknowledged or replayed into the
        // new history. The receiver has explicitly declared a history gap.
        let epoch=self.account_epoch;
        let key=self.key.clone();
        self.start(epoch,key,snapshot);
        self.status="Bridge restarting: passive history gap";
        true
    }
    pub fn has_pending(&self)->bool{!self.queue.is_empty()}
    pub fn snapshot_changed(&self,snapshot:Snapshot)->bool{self.last_snapshot!=Some(snapshot)}
    pub fn acknowledged(&mut self,frame:Frame,time:u64){
        if !self.live(){return;}
        if self.last_ack.unwrap_or(0).checked_add(1)!=Some(frame.seq)||self.pending()!=Some(frame){
            self.fail("Bridge stopped: unexpected acknowledgement");return;
        }
        self.queue.pop_front();
        self.transport_failures=0;
        self.last_ack=Some(frame.seq);self.last_ack_time=Some(time);
        if frame.kind==Kind::End{self.phase=Phase::Ended;self.status="Bridge stopped";self.key.clear();}
        else if self.phase!=Phase::Ending{self.phase=Phase::Active;self.status="Bridge acknowledged";}
    }
}
/// A matching observed shop takes precedence. Without one, the dated catalog
/// supplies the shovel yield only when every reported level/cap and visible
/// effect agrees with the reference. Never infer a yield from inventory alone.
pub fn attach_timing(snapshot:Snapshot,stats:&crate::core::Stats,shop:Option<&crate::economy::Shop>,reference_allowed:bool)->Snapshot{
    if snapshot.status!=crate::bridge_protocol::Status::Observed
        ||snapshot.inventory!=Some((stats.balls,stats.capacity,stats.coins)){return snapshot;}
    if let Some(q)=shop{
        if let Some(input)=q.input(stats){
            return snapshot.with_timing(stats.cooldown,input.current[1]);
        }
        // Same-level but inconsistent live evidence must not be hidden by a reference fallback.
        if q.levels==stats.upgrades{return snapshot;}
    }
    if !reference_allowed{return snapshot;}
    use crate::catalog::{CAPS,reference_effect};
    let mut effects=[0;4];
    for (i,(level,cap)) in stats.upgrades.iter().copied().enumerate(){
        if cap!=CAPS[i]{return snapshot;}
        let Some(value)=reference_effect(i,level)else{return snapshot;};
        effects[i]=value;
    }
    if [effects[0],effects[2],effects[3]]!=[stats.capacity,stats.chance,stats.cooldown]{return snapshot;}
    snapshot.with_timing(stats.cooldown,effects[1])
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
    #[test]fn timing_uses_matching_shop_then_consistent_catalog(){
        use crate::{core::Stats,economy::Shop};
        let s=Stats{balls:12,capacity:20,coins:424,hits:7,misses:1,times_hit:0,collected:20,chance:74,cooldown:18,upgrades:[(5,10),(5,5),(6,10),(3,5)]};
        let snapshot=Snapshot::new(false,Some((12,20,424)),[1,0,0,0]);
        let mut q=Shop{coins:351,levels:s.upgrades,current:[20,6,74,18],offers:vec![]};
        assert_eq!(attach_timing(snapshot,&s,None,true).timing,Some((18,6)));
        assert_eq!(attach_timing(snapshot,&s,None,false).timing,None);
        assert_eq!(attach_timing(snapshot,&s,Some(&q),false).timing,Some((18,6)));
        assert_eq!(attach_timing(snapshot,&s,Some(&q),true).timing,Some((18,6)));
        q.levels[1]=(4,5);
        assert_eq!(attach_timing(snapshot,&s,Some(&q),true).timing,Some((18,6)));
        q.levels=s.upgrades;
        q.current[1]=7;
        assert_eq!(attach_timing(snapshot,&s,Some(&q),true).timing,Some((18,7)));
        q.current[0]=21;
        assert_eq!(attach_timing(snapshot,&s,Some(&q),true).timing,None);
        q.current=[20,6,74,18];
        assert_eq!(attach_timing(Snapshot::EMPTY,&s,Some(&q),true).timing,None);
    }
    #[test]fn reference_timing_covers_all_upgrade_combinations(){
        use crate::{core::Stats,catalog::{CAPS,reference_effect}};
        for pockets in 0..=10{for shovel in 0..=5{for mittens in 0..=5{
            let capacity=reference_effect(0,pockets).unwrap();
            let cooldown=reference_effect(3,mittens).unwrap();
            let mut s=Stats{balls:0,capacity,coins:424,hits:7,misses:1,times_hit:0,collected:20,chance:90,cooldown,
                upgrades:[(pockets,CAPS[0]),(shovel,CAPS[1]),(10,CAPS[2]),(mittens,CAPS[3])]};
            let snapshot=Snapshot::new(false,Some((0,capacity,424)),[1,0,0,0]);
            assert_eq!(attach_timing(snapshot,&s,None,true).timing,Some((cooldown,shovel+1)));
            s.chance=89;
            assert_eq!(attach_timing(snapshot,&s,None,true).timing,None);
            s.chance=90;s.upgrades[1].1=6;
            assert_eq!(attach_timing(snapshot,&s,None,true).timing,None);
        }}}
    }
    #[test]fn ordered_start_event_stop(){
        let mut s=started();let f=s.pending().unwrap();assert_eq!(f.kind,Kind::Start);
        s.acknowledged(f,10);assert_eq!(s.phase,Phase::Active);
        s.observe(Snapshot::EMPTY,Some((Command::Collect,ResultCode::Cooldown)),false);
        s.end();let f=s.pending().unwrap();assert_eq!(f.seq,2);s.acknowledged(f,11);
        let f=s.pending().unwrap();assert_eq!(f.kind,Kind::End);s.acknowledged(f,12);
        assert_eq!(s.phase,Phase::Ended);assert!(s.key.is_empty());assert_eq!(s.last_ack,Some(3));
    }
    #[test]fn unchanged_state_does_not_send(){
        let mut s=started();let first=s.pending().unwrap();s.acknowledged(first,1);s.observe(Snapshot::EMPTY,None,false);assert!(!s.has_pending());
        s.observe(Snapshot::EMPTY,None,true);assert_eq!(s.pending().unwrap().kind,Kind::Snapshot);
    }
    #[test]fn unrelated_passive_observations_do_not_consume_sequence_or_queue(){
        let snapshot=Snapshot::new(false,Some((12,20,424)),[1,0,0,0]).with_timing(18,6);
        let mut s=Session::default();s.start(1,"key".into(),snapshot);
        let f=s.pending().unwrap();s.acknowledged(f,1);
        for _ in 0..50_000{
            assert!(!s.snapshot_changed(snapshot));
            s.observe(snapshot,None,false);
        }
        assert!(!s.has_pending());assert_eq!(s.phase,Phase::Active);
        let changed=Snapshot::new(false,Some((11,20,434)),[2,0,0,0]).with_timing(18,6);
        assert!(s.snapshot_changed(changed));
        s.observe(changed,Some((Command::Throw,ResultCode::Hit)),false);
        let second=s.pending().unwrap();assert_eq!(second.seq,2);s.acknowledged(second,2);
        assert!(!s.has_pending());
    }
    #[test]fn transport_retries_retain_exact_head_and_fifo(){
        let mut s=started();let first=s.pending().unwrap();
        s.observe(Snapshot::EMPTY,None,true);
        let mut delays=Vec::new();
        for _ in 0..8{
            delays.push(s.transport_retry(first).unwrap());
            assert_eq!(s.pending(),Some(first));
            assert_eq!(s.last_ack,None);
        }
        assert_eq!(delays,vec![500,1000,2000,4000,8000,8000,8000,8000]);
        s.acknowledged(first,11);
        let second=s.pending().unwrap();assert_eq!(second.seq,2);
        assert_eq!(s.transport_retry(second),Some(500));
        s.acknowledged(second,12);assert!(!s.has_pending());assert_eq!(s.last_ack,Some(2));
    }
    #[test]fn long_active_outage_preserves_exact_frame_and_bounded_backoff(){
        let mut s=started();let first=s.pending().unwrap();
        s.acknowledged(first,1);
        s.observe(Snapshot::EMPTY,None,true);
        let held=s.pending().unwrap();
        for i in 0..10_000{
            let delay=s.transport_retry(held).unwrap();
            assert!(delay<=8000);
            if i>=4{assert_eq!(delay,8000);}
            assert_eq!(s.pending(),Some(held));
            assert_eq!(s.last_ack,Some(1));
            assert_eq!(s.phase,Phase::Active);
        }
        s.acknowledged(held,2);assert!(!s.has_pending());
        s.observe(Snapshot::EMPTY,None,true);
        let next=s.pending().unwrap();assert_eq!(next.seq,3);
        assert_eq!(s.transport_retry(next),Some(500));
    }
    #[test]fn passive_reset_starts_fresh_history_without_acknowledging_old_frames(){
        let mut s=started();
        let first=s.pending().unwrap();
        assert!(!s.restart_passive(first,Snapshot::EMPTY));
        s.acknowledged(first,1);
        s.observe(Snapshot::EMPTY,None,true);
        s.observe(Snapshot::EMPTY,None,true);
        let pending=s.pending().unwrap();
        let mut wrong=pending;wrong.seq+=1;
        assert!(!s.restart_passive(wrong,Snapshot::EMPTY));
        let snapshot=Snapshot::new(false,Some((4,20,100)),[8,0,0,0]).with_timing(18,6);
        assert!(s.restart_passive(pending,snapshot));
        assert_eq!(s.last_ack,None);assert_eq!(s.account_epoch,1);assert_eq!(s.key,"key");
        let start=s.pending().unwrap();
        assert_eq!(start.seq,1);assert_eq!(start.kind,Kind::Start);assert_eq!(start.snapshot,snapshot);
        s.acknowledged(start,2);assert!(!s.has_pending());
        s.end();let end=s.pending().unwrap();
        assert!(!s.restart_passive(end,snapshot));assert_eq!(s.phase,Phase::Ending);
    }
    #[test]fn explicit_stop_still_has_a_finite_retry_budget(){
        let mut s=started();let first=s.pending().unwrap();
        for _ in 0..100{assert!(s.transport_retry(first).is_some());}
        s.end();assert_eq!(s.phase,Phase::Ending);
        for _ in 0..ENDING_RETRY_LIMIT{assert!(s.transport_retry(first).is_some());}
        assert_eq!(s.transport_retry(first),None);assert_eq!(s.phase,Phase::Failed);
        assert_eq!(s.last_ack,None);assert!(!s.has_pending());assert!(s.key.is_empty());
    }
    #[test]fn changed_frame_fails_closed(){
        let mut s=started();let mut wrong=s.pending().unwrap();wrong.snapshot.counters[0]+=1;
        assert_eq!(s.transport_retry(wrong),None);assert_eq!(s.phase,Phase::Failed);
        let mut s=started();s.acknowledged(wrong,1);assert_eq!(s.phase,Phase::Failed);
    }
    #[test]fn queue_overflow_fails_closed(){
        let mut s=started();for _ in 0..LIMIT{s.observe(Snapshot::EMPTY,None,true);}
        assert_eq!(s.phase,Phase::Failed);assert!(s.pending().is_none());assert!(s.key.is_empty());
    }
    #[test]fn failure_clears_pending_and_ignores_late_ack(){
        let mut s=started();let f=s.pending().unwrap();s.observe(Snapshot::EMPTY,None,true);
        s.fail("account changed");s.acknowledged(f,10);assert_eq!(s.phase,Phase::Failed);assert!(!s.has_pending());
        s.observe(Snapshot::EMPTY,None,true);assert!(s.pending().is_none());
    }
    #[test]fn ack_sequence_checked(){
        let mut s=started();let mut f=s.pending().unwrap();f.seq=2;s.acknowledged(f,1);assert_eq!(s.phase,Phase::Failed);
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
