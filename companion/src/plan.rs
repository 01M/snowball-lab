//! Explicit bounded diagnostic test plan; only configured participant labels are permitted.
use crate::{model::Command,bridge_protocol::{Frame,Kind,Status,ResultCode,Command as WireCommand}};

pub fn parse(input:&str)->Result<Vec<Command>, &'static str>{
    let commands=input.split(',').map(Command::parse).collect::<Option<Vec<_>>>()
        .ok_or("plan must be comma-separated collect/throw")?;
    if commands.is_empty()||commands.len()>8{return Err("plan must contain 1..=8 actions");}
    Ok(commands)
}
pub fn ready(frame:Frame,command:Command)->bool{
    if frame.kind==Kind::End||frame.snapshot.status!=Status::Observed{return false;}
    match frame.snapshot.inventory{
        Some((b,c,_))=>match command{Command::Collect=>b<c,Command::Throw=>b>0,Command::Stats|Command::Shop=>false},
        None=>false,
    }
}
pub fn fresh_stats(frame:Frame)->bool{
    frame.kind==Kind::Event&&frame.command==WireCommand::Stats&&frame.result==ResultCode::Stats&&frame.snapshot.status==Status::Observed&&frame.snapshot.inventory.is_some()
}
// Setup requests are read-only and separate from gameplay progress.
pub fn verify_setup(before:Frame,after:Frame,command:Command)->Result<(),&'static str>{
    if before.seq.checked_add(1)!=Some(after.seq)||!after.valid()||
        after.kind!=Kind::Event||after.snapshot.status!=Status::Observed{
        return Err("setup sequence or observation invalid");
    }
    let [a,r,c,d]=before.snapshot.counters;
    if [r,c,d]!=after.snapshot.counters[1..]{return Err("setup refusal, cooldown or duplicate");}
    match command{
        Command::Stats if fresh_stats(after)&&a.checked_add(1)==Some(after.snapshot.counters[0])=>Ok(()),
        Command::Shop if fresh_stats(before)&&after.command==WireCommand::Upgrade&&after.result==ResultCode::Shop
            &&before.snapshot.inventory==after.snapshot.inventory&&before.snapshot.counters==after.snapshot.counters
            &&after.snapshot.timing.is_some()=>Ok(()),
        _=>Err("setup query response did not match; no retry"),
    }
}
pub fn verify(before:Frame,after:Frame,command:Command)->Result<(),&'static str>{
    if before.seq.checked_add(1)!=Some(after.seq)||after.kind!=Kind::Event||after.snapshot.status!=Status::Observed{
        return Err("unexpected sequence, frame type, or stale state");
    }
    let wire=match command{Command::Collect=>WireCommand::Collect,Command::Throw=>WireCommand::Throw,
        Command::Stats|Command::Shop=>return Err("setup query is not a gameplay step")};
    if after.command!=wire{return Err("different command observed");}
    let Some((b,c,m))=before.snapshot.inventory else{return Err("missing baseline");};
    let Some((nb,nc,nm))=after.snapshot.inventory else{return Err("missing inventory");};
    let [accepted,rejected,cooldowns,duplicates]=before.snapshot.counters;
    if c!=nc||before.snapshot.timing!=after.snapshot.timing||accepted.checked_add(1)!=Some(after.snapshot.counters[0])
        ||[rejected,cooldowns,duplicates]!=after.snapshot.counters[1..]{
        return Err("counters or capacity changed unexpectedly");
    }
    let valid=match (command,after.result){
        (Command::Collect,ResultCode::Collected)=>nb>b&&nb<=c&&nm==m,
        (Command::Throw,ResultCode::Hit)=>b.checked_sub(1)==Some(nb)&&m.checked_add(10)==Some(nm),
        (Command::Throw,ResultCode::Miss)=>b.checked_sub(1)==Some(nb)&&m.checked_add(3)==Some(nm),
        _=>false,
    };
    if valid{Ok(())}else{Err("result is refused, unknown, or inventory delta disagrees")}
}
// A confirmed refusal is not a successful gameplay step. Accept it only
// when sequence, command, inventory, timing and every other counter agree.
pub fn verify_cycle_result(before:Frame,after:Frame,command:Command,scheduled:bool)->Result<(),&'static str>{
    if after.result!=ResultCode::Cooldown{
        verify(before,after,command)?;
        if scheduled&&command==Command::Collect{
            let (_,batch)=before.snapshot.timing.ok_or("missing validated refill yield")?;
            let (balls,capacity,coins)=before.snapshot.inventory.ok_or("missing baseline")?;
            let threshold=crate::cycle::full_refill_threshold(capacity,batch).ok_or("invalid refill yield")?;
            if balls>threshold||after.snapshot.inventory!=Some((balls+batch.min(capacity),capacity,coins)){
                return Err("collect yield differs from full refill; refresh stats/shop before continuing");
            }
        }
        return Ok(());
    }
    let wire=match command{
        Command::Throw=>WireCommand::Throw,Command::Collect=>WireCommand::Collect,
        _=>return Err("unexpected cooldown command"),
    };
    let [a,r,c,d]=before.snapshot.counters;
    if !before.valid()||!after.valid()||before.seq.checked_add(1)!=Some(after.seq)
        ||after.kind!=Kind::Event||after.command!=wire
        ||before.snapshot.status!=Status::Observed||after.snapshot.status!=Status::Observed
        ||before.snapshot.inventory!=after.snapshot.inventory||before.snapshot.timing!=after.snapshot.timing
        ||c.checked_add(1).is_none_or(|next|after.snapshot.counters!=[a,r,next,d]){
        return Err("cooldown observation inconsistent; no retry");
    }
    if scheduled{Ok(())}else{Err("server cooldown; fixed test plan stopped")}
}
// Recovery accepts an authoritative fresh stats frame only in sequence.
 // Do not attribute a stats-only difference to the original action.
pub fn verify_recovery_stats(before:Frame,after:Frame,unresolved:Option<Command>)->Result<(),&'static str>{
    verify_setup(before,after,Command::Stats)?;
    let Some((b,c,m))=before.snapshot.inventory else{return Err("recovery missing baseline");};
    let Some((nb,nc,nm))=after.snapshot.inventory else{return Err("recovery missing inventory");};
    if c!=nc||before.snapshot.timing.is_none()||before.snapshot.timing!=after.snapshot.timing{
        return Err("recovery timing or capacity changed");
    }
    let unchanged=b==nb&&m==nm;
    let plausible=match unresolved{
        Some(Command::Throw)=>b.checked_sub(1)==Some(nb)&&(m.checked_add(3)==Some(nm)||m.checked_add(10)==Some(nm)),
        Some(Command::Collect)=>nb>b&&nb<=c&&nm==m&&before.snapshot.timing.is_some_and(|(_,batch)|nb-b==batch.min(c-b)),
        _=>false,
    };
    if unchanged||plausible{Ok(())}else{Err("recovery stats differ beyond the unresolved action")}
}
pub fn clean_label(s:&str)->String{
    s.trim().trim_start_matches('@').replace(['\u{fe0e}','\u{fe0f}'],"").to_lowercase()
}
/// Exact accessible label only; no prefix, substring or index matching.
pub fn candidate_matches(label:&str,own:&str,target:&str)->bool{
    !label.contains(['\r','\n'])&&target_matches(&format!("/throw target:@{label}"),own,target)
}
/// The displayed label is only an additional guard.
/// This is only an additional guard, not a Discord account-ID verification.
pub fn target_matches(draft:&str,own:&str,target:&str)->bool{

    let Some(chosen)=draft.strip_prefix("/throw target:@")else{return false;};
    let (a,b,c)=(clean_label(chosen),clean_label(own),clean_label(target));
    !a.is_empty()&&!b.is_empty()&&!c.is_empty()&&b!=c&&a==c&&!chosen.contains(['\r','\n'])
}
/// Test-only candidate policy. Never treats a list position as identity.
pub fn eligible_candidate(labels:&[(&str,bool)],own:&str,fixed:Option<&str>)->Option<usize>{
    let own=clean_label(own);
    if own.is_empty(){return None;}
    let eligible=|i:usize|{
        let name=labels[i].0;
        let normalized=clean_label(name);
        !normalized.is_empty()&&!name.contains(['\r','\n'])&&normalized!=own
            &&fixed.is_none_or(|f|clean_label(f)==normalized)
            &&labels.iter().filter(|(n,_)|clean_label(n)==normalized).count()==1
    };
    (0..labels.len()).find(|&i|labels[i].1&&eligible(i))
        .or_else(||(0..labels.len()).find(|&i|eligible(i)))
}
#[cfg(test)]
mod tests{
    use super::*;
    use crate::bridge_protocol::Snapshot;
    fn frame(seq:u64,b:u32,m:u32,command:WireCommand,result:ResultCode)->Frame{
        Frame{seq,kind:Kind::Event,snapshot:Snapshot::new(false,Some((b,20,m)),[seq as u32,0,0,0]),command,result}
    }
    #[test]fn setup_queries_validate_without_purchase(){
        let start=Frame{seq:1,kind:Kind::Start,snapshot:Snapshot::new(false,None,[1,0,0,0]),command:WireCommand::None,result:ResultCode::None};
        let stats=frame(2,18,424,WireCommand::Stats,ResultCode::Stats);
        assert!(verify_setup(start,stats,Command::Stats).is_ok());
        let mut shop=frame(3,18,424,WireCommand::Upgrade,ResultCode::Shop);
        shop.snapshot=Snapshot::new(false,Some((18,20,424)),stats.snapshot.counters).with_timing(18,6);
        assert!(verify_setup(stats,shop,Command::Shop).is_ok());
        let mut bad=shop;bad.result=ResultCode::Purchase;
        assert!(verify_setup(stats,bad,Command::Shop).is_err());
        bad=shop;bad.snapshot.inventory=Some((18,20,423));
        assert!(verify_setup(stats,bad,Command::Shop).is_err());
        bad=shop;bad.snapshot.timing=None;
        assert!(verify_setup(stats,bad,Command::Shop).is_err());
        bad=shop;bad.seq+=1;
        assert!(verify_setup(stats,bad,Command::Shop).is_err());
        bad=stats;bad.snapshot.counters[0]=1;
        assert!(verify_setup(start,bad,Command::Stats).is_err());
        assert!(parse("stats").is_err()&&parse("upgrade").is_err());
        assert!(!ready(stats,Command::Stats));
    }
    #[test]fn bounded_plan(){
        assert_eq!(parse("collect,throw").unwrap(),vec![Command::Collect,Command::Throw]);
        for s in ["","throw,","/collect","collect,upgrade","throw,throw,throw,throw,throw,throw,throw,throw,throw"]{assert!(parse(s).is_err());}
    }
    #[test]fn verifies_expected_changes(){
        let a=frame(2,18,788,WireCommand::Stats,ResultCode::Stats);
        let b=frame(3,20,788,WireCommand::Collect,ResultCode::Collected);
        let c=frame(4,19,798,WireCommand::Throw,ResultCode::Hit);
        let d=frame(5,18,801,WireCommand::Throw,ResultCode::Miss);
        assert!(fresh_stats(a));assert!(ready(a,Command::Collect));assert!(!ready(b,Command::Collect));
        assert!(verify(a,b,Command::Collect).is_ok());assert!(verify(b,c,Command::Throw).is_ok());assert!(verify(c,d,Command::Throw).is_ok());
    }
    #[test]fn recovery_stats_do_not_invent_confirmation(){
        let mut before=frame(2,19,100,WireCommand::Stats,ResultCode::Stats);
        before.snapshot=before.snapshot.with_timing(18,6);
        for (balls,coins,command,valid) in [
            (19,100,Some(Command::Throw),true),(18,110,Some(Command::Throw),true),
            (18,103,Some(Command::Throw),true),(18,100,Some(Command::Throw),false),
            (20,100,Some(Command::Collect),true),(18,110,None,false),(19,100,None,true)]{
            let mut stats=frame(3,balls,coins,WireCommand::Stats,ResultCode::Stats);
            stats.snapshot=stats.snapshot.with_timing(18,6);
            assert_eq!(verify_recovery_stats(before,stats,command).is_ok(),valid);
            stats.seq=4;
            assert!(verify_recovery_stats(before,stats,command).is_err());
        }
    }
    #[test]fn delayed_observation_requires_same_verified_delta(){
        use std::time::Duration;
        use crate::cycle::{result_wait,ResultWait,LATE_RESULT_LIMIT};
        let before=frame(2,19,100,WireCommand::Stats,ResultCode::Stats);
        let hit=frame(3,18,110,WireCommand::Throw,ResultCode::Hit);
        let late=Duration::from_secs(45);
        assert_eq!(result_wait(late,Duration::from_secs(30)),ResultWait::Late);
        assert!(verify(before,hit,Command::Throw).is_ok());
        let mut wrong=hit;wrong.seq+=1;
        assert!(verify(before,wrong,Command::Throw).is_err());
        wrong=hit;wrong.snapshot.inventory=Some((19,20,110));
        assert!(verify(before,wrong,Command::Throw).is_err());
        assert_eq!(result_wait(LATE_RESULT_LIMIT,Duration::from_secs(30)),ResultWait::Expired);
    }
    #[test]fn rejects_timing_change_mid_plan(){
        let mut a=frame(2,18,788,WireCommand::Stats,ResultCode::Stats);
        let mut b=frame(3,20,788,WireCommand::Collect,ResultCode::Collected);
        a.snapshot=a.snapshot.with_timing(18,5);
        b.snapshot=b.snapshot.with_timing(18,5);
        assert!(verify(a,b,Command::Collect).is_ok());
        b.snapshot=b.snapshot.with_timing(14,5);
        assert!(verify(a,b,Command::Collect).is_err());
    }
    #[test]fn replay_mixed_observations(){
        // Offline replay of a fixed eight-step fixture: no UI, no network,
        // no real accounts. Exercise wire decoding and result verification.
        let mut before=frame(2,18,424,WireCommand::Stats,ResultCode::Stats);
        before.snapshot=before.snapshot.with_timing(18,6);
        let t=std::time::Instant::now();
        let mut scheduler=crate::cycle::Scheduler::new(t,18,6).unwrap();
        for (second,command,result,b,m) in [
            (4,Command::Throw,ResultCode::Hit,17,434),
            (8,Command::Throw,ResultCode::Miss,16,437),
            (12,Command::Throw,ResultCode::Hit,15,447),
            (16,Command::Throw,ResultCode::Hit,14,457),
            (19,Command::Collect,ResultCode::Collected,20,457),
            (20,Command::Throw,ResultCode::Miss,19,460),
            (24,Command::Throw,ResultCode::Hit,18,470),
            (28,Command::Throw,ResultCode::Hit,17,480),
        ]{
            let now=t+std::time::Duration::from_secs(second);
            let (balls,capacity,_)=before.snapshot.inventory.unwrap();
            assert_eq!(scheduler.next(now,balls,capacity),Some(command));
            let wire=match command{Command::Collect=>WireCommand::Collect,Command::Throw=>WireCommand::Throw,_=>unreachable!()};
            let mut after=frame(before.seq+1,b,m,wire,result);
            after.snapshot=after.snapshot.with_timing(18,6);
            let decoded=Frame::parse(after.encode().as_bytes()).unwrap();
            assert!(ready(before,command));
            assert!(verify(before,decoded,command).is_ok());
            let mut wrong=decoded;
            wrong.snapshot.counters[3]+=1;
            assert!(verify(before,wrong,command).is_err());
            scheduler.completed(command,now);
            before=decoded;
        }
        assert_eq!(before.snapshot.inventory,Some((17,20,480)));
    }
    #[test]fn long_offline_observation_replay(){
        // Deterministic synthetic frames only: no UI, sockets, accounts or real commands.
        let mut receiver=crate::bridge_protocol::Receiver::default();
        let start=Frame{seq:1,kind:Kind::Start,snapshot:Snapshot::EMPTY,command:WireCommand::None,result:ResultCode::None};
        assert!(receiver.accept(&start));
        let mut before=frame(2,20,0,WireCommand::Stats,ResultCode::Stats);
        before.snapshot=before.snapshot.with_timing(18,6);
        assert!(receiver.accept(&before));
        let mut throws=0u32;
        let mut collects=0u32;
        for i in 0..10_000u64{
            let (balls,_,coins)=before.snapshot.inventory.unwrap();
            let (command,wire,result,next_balls,next_coins)=if balls==0{
                collects+=1;
                (Command::Collect,WireCommand::Collect,ResultCode::Collected,6,coins)
            }else{
                throws+=1;
                let hit=i%2==0;
                (Command::Throw,WireCommand::Throw,if hit{ResultCode::Hit}else{ResultCode::Miss},balls-1,coins+if hit{10}else{3})
            };
            let mut after=frame(before.seq+1,next_balls,next_coins,wire,result);
            after.snapshot=after.snapshot.with_timing(18,6);
            let decoded=Frame::parse(after.encode().as_bytes()).unwrap();
            assert!(ready(before,command));
            assert!(verify(before,decoded,command).is_ok());
            let mut gap=decoded;gap.seq+=1;
            assert!(!receiver.accept(&gap));
            assert!(receiver.accept(&decoded));
            assert!(!receiver.accept(&decoded));
            before=decoded;
        }
        assert_eq!(throws+collects,10_000);
        assert!(throws>0&&collects>0);
        let end=Frame{seq:before.seq+1,kind:Kind::End,snapshot:Snapshot::EMPTY,command:WireCommand::None,result:ResultCode::None};
        assert!(receiver.accept(&end)&&receiver.ended());
    }
    #[test]fn scheduled_collect_requires_full_usable_yield(){
        for capacity in [5u32,20,35]{for batch in 1..=6{
            let balls=capacity.saturating_sub(batch);
            let mut before=frame(2,balls,100,WireCommand::Stats,ResultCode::Stats);
            before.snapshot.inventory=Some((balls,capacity,100));
            before.snapshot=before.snapshot.with_timing(10,batch);
            let mut after=frame(3,capacity,100,WireCommand::Collect,ResultCode::Collected);
            after.snapshot.inventory=Some((capacity,capacity,100));
            after.snapshot=after.snapshot.with_timing(10,batch);
            assert!(verify_cycle_result(before,after,Command::Collect,true).is_ok());
            let mut short=after;short.snapshot.inventory=Some((capacity-1,capacity,100));
            assert!(verify_cycle_result(before,short,Command::Collect,true).is_err());
            if batch.min(capacity)>1{
                let mut early=before;early.snapshot.inventory=Some((balls+1,capacity,100));
                assert!(verify_cycle_result(early,after,Command::Collect,true).is_err());
                assert!(verify_cycle_result(early,after,Command::Collect,false).is_ok());
            }
        }}
    }
    #[test]fn cooldown_is_verified_but_not_success(){
        let mut before=frame(19,15,1434,WireCommand::Throw,ResultCode::Hit);
        before.snapshot.counters=[17,0,0,0];
        before.snapshot=before.snapshot.with_timing(18,6);
        for (command,wire) in [(Command::Throw,WireCommand::Throw),(Command::Collect,WireCommand::Collect)]{
            let mut after=before;
            after.seq=20;after.command=wire;after.result=ResultCode::Cooldown;
            after.snapshot.counters[2]=1;
            assert!(verify_cycle_result(before,after,command,true).is_ok());
            assert!(verify_cycle_result(before,after,command,false).is_err());
            assert!(verify(before,after,command).is_err());
            for (index,value) in [(0,18),(1,1),(2,2),(3,1)]{
                let mut bad=after;bad.snapshot.counters[index]=value;
                assert!(verify_cycle_result(before,bad,command,true).is_err());
            }
            let mut bad=after;bad.snapshot.inventory=Some((14,20,1434));
            assert!(verify_cycle_result(before,bad,command,true).is_err());
            bad=after;bad.seq+=1;
            assert!(verify_cycle_result(before,bad,command,true).is_err());
            bad=after;bad.snapshot.timing=None;
            assert!(verify_cycle_result(before,bad,command,true).is_err());
            bad=after;bad.command=WireCommand::Upgrade;
            assert!(verify_cycle_result(before,bad,command,true).is_err());
        }
    }
    #[test]fn no_retry_on_refusal_or_gap(){
        let a=frame(2,18,788,WireCommand::Stats,ResultCode::Stats);
        for result in [ResultCode::Cooldown,ResultCode::SelfTarget,ResultCode::Duplicate,ResultCode::Empty,ResultCode::Rejected,ResultCode::Unverified]{
            assert!(verify(a,frame(3,18,788,WireCommand::Throw,result),Command::Throw).is_err());
        }
        assert!(verify(a,frame(4,17,798,WireCommand::Throw,ResultCode::Hit),Command::Throw).is_err());
        assert!(verify(a,frame(3,17,799,WireCommand::Throw,ResultCode::Hit),Command::Throw).is_err());
    }
    #[test]fn dynamic_candidate_policy(){
        assert_eq!(eligible_candidate(&[("Self",true)],"Self",None),None);
        assert_eq!(eligible_candidate(&[("Self",true),("Peer",false)],"Self",None),Some(1));
        assert_eq!(eligible_candidate(&[("Peer",true),("Other",false)],"Self",None),Some(0));
        assert_eq!(eligible_candidate(&[("Peer",true),("peer",false)],"Self",None),None);
        assert_eq!(eligible_candidate(&[("Peer",true)],"Self",Some("Other")),None);
        assert_eq!(eligible_candidate(&[("Peer",false)],"",None),None);
    }
    #[test]fn exact_accessible_candidate_only(){
        assert!(candidate_matches("Example ☃️","Self","Example ☃"));
        assert!(!candidate_matches("Example extra","Self","Example"));
        assert!(!candidate_matches("Example example123","Self","Example"));
        assert!(!candidate_matches("Self","Self","Self"));
        assert!(!candidate_matches("","Self","Example"));
    }
    #[test]fn exact_manual_target_guard(){
        assert!(target_matches("/throw target:@Example ☃️","Self","Example ☃"));
        assert!(!target_matches("/throw target:@Self","Self","Self"));
        assert!(!target_matches("/throw target:@Other","Self","Example"));
        assert!(!target_matches("/throw target:Example","Self","Example"));
    }
}
