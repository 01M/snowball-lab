//! Cross-component offline regression fixtures. No UI, external service,
//! real account, keyboard input or wall-clock gameplay waits.
use std::time::{Duration,Instant};
use crate::{
    bridge::ObservationQueue,
    bridge_protocol::{Frame,Kind,Snapshot as WireSnapshot,Command as WireCommand,ResultCode},
    cycle::{self,IdleReadGate,PauseReadHealth,ResumeGate},
    model::{Snapshot,Command,ReadObservation,ReadAbsence},
    prepare::result_readiness,
    plan,
};

fn empty()->Snapshot{
    Snapshot{composer_name:"fixture".into(),focused:true,read_only:false,
        value:String::new(),document:Some(String::new()),
        suggestions:vec![],argument_lists:vec![]}
}
fn event(seq:u64,balls:u32,coins:u32,command:WireCommand,result:ResultCode)->Frame{
    Frame{seq,kind:Kind::Event,
        snapshot:WireSnapshot::new(false,Some((balls,20,coins)),[seq as u32,0,0,0]).with_timing(18,6),
        command,result}
}
fn ready(observation:ReadObservation<Snapshot>)->bool{
    observation.into_option().is_some_and(|s|result_readiness(&s,"fixture").is_ok())
}

#[test]
fn incomplete_read_interrupts_consecutive_resume_evidence(){
    let mut resume=ResumeGate::default();
    let mut health=PauseReadHealth::default();
    let now=Instant::now();
    let mut idle=IdleReadGate::default();
    idle.verified(now);
    assert!(!idle.due(now,false));
    assert!(!resume.sample(ready(ReadObservation::Observed(empty()))));
    for reason in [ReadAbsence::MissingComposer,ReadAbsence::AmbiguousComposer,
        ReadAbsence::ComposerIdentityChanged,ReadAbsence::ListItemTypeChanged,ReadAbsence::DraftChanged]{
        assert!(!resume.sample(ready(ReadObservation::Unavailable(reason))));
        assert!(!resume.sample(ready(ReadObservation::Observed(empty()))));
    }
    assert!(!health.stale());
    assert!(!resume.sample(false));
    health.clear();
    let mut changed=empty();
    changed.document=Some("changed".into());
    assert!(!resume.sample(ready(ReadObservation::Observed(changed))));
    assert!(!resume.sample(ready(ReadObservation::Observed(empty()))));
    assert!(resume.sample(ready(ReadObservation::Observed(empty()))));
    idle.reset();
    assert!(idle.due(now,false));
}

#[test]
fn queued_observation_remains_verifiable_after_long_read_pause(){
    let before=event(2,19,100,WireCommand::Stats,ResultCode::Stats);
    let after=event(3,18,110,WireCommand::Throw,ResultCode::Hit);
    let queue=ObservationQueue::default();
    let mut resume=ResumeGate::default();
    queue.publish(after,||Ok(())).unwrap();
    // A structural failure cannot be treated as an empty composer.
    assert!(!resume.sample(ready(ReadObservation::Unavailable(ReadAbsence::DraftChanged))));
    assert!(!resume.sample(ready(ReadObservation::Observed(empty()))));
    assert!(resume.sample(ready(ReadObservation::Observed(empty()))));
    let elapsed=Duration::from_secs(3600);
    assert_eq!(cycle::result_wait(elapsed,Duration::from_secs(8)),cycle::ResultWait::Expired);
    // The existing matching-event verifier takes priority over an
    // expired clock. This fixture exercises component contracts only.
    let (observed,_)=queue.poll().unwrap().unwrap();
    assert!(plan::verify(before,observed,Command::Throw).is_ok());
    assert!(queue.poll().unwrap().is_none());
    assert!(plan::verify(observed,observed,Command::Throw).is_err());
    let mut gap=after;gap.seq+=1;
    assert!(plan::verify(before,gap,Command::Throw).is_err());
}

#[test]
fn queue_fault_prevents_buffered_prefix_from_being_consumed(){
    let q=ObservationQueue::default();
    let before=event(2,19,100,WireCommand::Stats,ResultCode::Stats);
    let after=event(3,18,110,WireCommand::Throw,ResultCode::Hit);
    assert!(plan::verify(before,after,Command::Throw).is_ok());
    q.publish(after,||Ok(())).unwrap();
    let next=event(4,17,113,WireCommand::Throw,ResultCode::Miss);
    assert!(q.publish(next,||Err(std::io::Error::other("fixture ACK failure"))).is_err());
    assert!(q.poll().is_err());
    assert!(q.recv_timeout(Duration::ZERO).is_err());
}

#[test]
fn stats_only_observation_is_not_a_verified_action(){
    let before=event(2,19,100,WireCommand::Stats,ResultCode::Stats);
    let stats=event(3,18,103,WireCommand::Stats,ResultCode::Stats);
    let q=ObservationQueue::default();
    q.publish(stats,||Ok(())).unwrap();
    let (observed,_)=q.recv_timeout(Duration::ZERO).unwrap();
    assert!(plan::verify(before,observed,Command::Throw).is_err());
}

#[test]
fn informational_frames_do_not_settle_missing_result(){
    let before=event(2,19,100,WireCommand::Stats,ResultCode::Stats);
    let mut projection=plan::ObservationProjection::new(before);
    let q=ObservationQueue::default();
    let mut raw=before;
    raw.seq+=1;raw.kind=Kind::Snapshot;raw.command=WireCommand::None;raw.result=ResultCode::None;
    q.publish(raw,||Ok(())).unwrap();
    let (observed,_)=q.poll().unwrap().unwrap();
    assert!(projection.observe(observed).unwrap().is_none());
    assert!(q.recv_timeout(Duration::ZERO).is_err());
    assert_eq!(cycle::result_wait(cycle::LATE_RESULT_LIMIT,Duration::from_secs(8)),cycle::ResultWait::Expired);
    // A real missing frame is detectable, not a reason to synthesize a result.
    let mut gap=event(5,18,110,WireCommand::Throw,ResultCode::Hit);
    gap.snapshot.counters=before.snapshot.counters;
    gap.snapshot.counters[0]+=1;
    assert!(projection.observe(gap).is_err());
}

#[test]
fn delayed_matching_frame_after_information_is_still_the_original_result(){
    let before=event(2,19,100,WireCommand::Stats,ResultCode::Stats);
    let mut projection=plan::ObservationProjection::new(before);
    let mut raw=before;
    raw.seq+=1;raw.kind=Kind::Snapshot;raw.command=WireCommand::None;raw.result=ResultCode::None;
    assert!(projection.observe(raw).unwrap().is_none());
    let mut late=event(4,18,110,WireCommand::Throw,ResultCode::Hit);
    late.snapshot.counters=before.snapshot.counters;
    late.snapshot.counters[0]+=1;
    let verified=projection.observe(late).unwrap().unwrap();
    assert_eq!(verified.seq,3);
    assert!(plan::verify(before,verified,Command::Throw).is_ok());
    // Duplicate transport sequences must never confirm a second action.
    assert!(projection.observe(late).is_err());
}

#[test]
fn accepted_result_recovers_through_ack_loss_information_and_read_outage(){
    let now=Instant::now();
    let baseline=event(2,19,100,WireCommand::Stats,ResultCode::Stats);
    let q=ObservationQueue::default();
    let mut projection=plan::ObservationProjection::new(baseline);
    let mut pending=plan::PendingResult::new(baseline,Command::Throw,now);
    let stats=event(3,19,100,WireCommand::Stats,ResultCode::Stats);
    let hit=event(4,18,110,WireCommand::Throw,ResultCode::Hit);
    let latest=event(5,18,110,WireCommand::Stats,ResultCode::Stats);
    q.publish(stats,||Ok(())).unwrap();
    q.publish_recoverable(hit,||Err(std::io::Error::other("fixture lost ACK"))).unwrap();
    q.publish(latest,||Ok(())).unwrap();
    for expected in [false,true,false]{
        let (raw,received)=q.poll().unwrap().unwrap();
        let logical=projection.observe(raw).unwrap().unwrap();
        assert_eq!(pending.observe(logical,received),Ok(expected));
        assert_eq!(pending.sample(ready(ReadObservation::Unavailable(ReadAbsence::MissingComposer))),None);
    }
    for _ in 0..1000{assert_eq!(pending.sample(false),None);}
    assert_eq!(pending.sample(ready(ReadObservation::Observed(empty()))),None);
    let settled=pending.sample(ready(ReadObservation::Observed(empty()))).unwrap();
    assert_eq!(settled.result,ResultCode::Hit);assert_eq!(settled.baseline,latest);
    let next=event(6,17,113,WireCommand::Throw,ResultCode::Miss);
    assert!(plan::verify(settled.baseline,next,Command::Throw).is_ok());
}

#[test]
fn unverified_checkpoint_preserves_state_but_not_action_count(){
    let now=Instant::now();
    let before=event(2,19,100,WireCommand::Stats,ResultCode::Stats);
    let stats=event(3,18,110,WireCommand::Stats,ResultCode::Stats);
    let q=ObservationQueue::default();
    let mut projection=plan::ObservationProjection::new(before);
    let mut pending=plan::PendingResult::new(before,Command::Throw,now);
    pending.begin_checkpoint_after(now).unwrap();
    q.publish(stats,||Ok(())).unwrap();
    let (raw,received)=q.poll().unwrap().unwrap();
    assert_eq!(pending.observe(projection.observe(raw).unwrap().unwrap(),received),Ok(false));
    assert!(!pending.has_result());
    assert_eq!(pending.sample(ready(ReadObservation::Unavailable(ReadAbsence::MissingComposer))),None);
    assert_eq!(pending.sample(true),None);
    let settled=pending.sample(true).unwrap();
    assert!(settled.checkpoint);assert_eq!(settled.result,ResultCode::None);
    assert_eq!(settled.baseline,stats);
    let (cooldown,batch)=settled.baseline.snapshot.timing.unwrap();
    let scheduler=cycle::Scheduler::new(now,cooldown,batch).unwrap();
    assert_eq!(scheduler.next(now,18,20),None);
    let next=event(4,17,113,WireCommand::Throw,ResultCode::Miss);
    assert!(plan::verify_cycle_result(settled.baseline,next,Command::Throw,true).is_ok());
}


// Exercise the real read-only observation queue across a full virtual day.
// No service connection, control effects, keyboard, clipboard or scheduler.
#[test]
fn passive_observation_virtual_day_preserves_order_and_timeout_boundaries(){
    let mut total=0u64;
    let mut idle=0u64;
    for _epoch in 0..24{
        let q=ObservationQueue::default();
        for seq in 1..=3600u64{
            if seq%10==0{
                assert!(q.poll().unwrap().is_none());
                assert_eq!(q.recv_timeout(Duration::ZERO).unwrap_err(),"diagnostic observation wait timed out");
                idle+=1;
            }
            let frame=Frame{seq,kind:if seq==1{Kind::Start}else{Kind::Snapshot},
                snapshot:WireSnapshot::new(false,Some((19,20,100)),[0,0,0,0]).with_timing(18,6),
                command:WireCommand::None,result:ResultCode::None};
            q.publish(frame,||Ok(())).unwrap();
            let (received,_)=q.poll().unwrap().unwrap();
            assert_eq!(received.seq,seq);
            assert_eq!(received.kind,frame.kind);
            assert_eq!(received.snapshot,frame.snapshot);
            assert!(q.poll().unwrap().is_none());
            total+=1;
        }
        q.finish(false);
        assert!(q.poll().is_err());
    }
    assert_eq!(total,86_400);
    assert_eq!(idle,8_640);
}

#[test]
fn passive_observation_overflow_is_explicit_and_never_acks_excess(){
    let q=ObservationQueue::default();
    let mut acks=0;
    for seq in 1..=32u64{
        let frame=Frame{seq,kind:Kind::Snapshot,
            snapshot:WireSnapshot::new(false,Some((19,20,100)),[0,0,0,0]),
            command:WireCommand::None,result:ResultCode::None};
        q.publish(frame,||{acks+=1;Ok(())}).unwrap();
    }
    let frame=Frame{seq:33,kind:Kind::Snapshot,
        snapshot:WireSnapshot::new(false,Some((19,20,100)),[0,0,0,0]),
        command:WireCommand::None,result:ResultCode::None};
    assert!(q.publish(frame,||{acks+=1;Ok(())}).is_err());
    assert_eq!(acks,32);
    assert!(q.poll().is_err());
}
