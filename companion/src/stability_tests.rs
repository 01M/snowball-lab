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
    assert!(cycle::result_recovery_due(elapsed,true));
    assert!(!cycle::result_recovery_due(elapsed,false));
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
    assert!(plan::verify_recovery_stats(before,observed,Some(Command::Throw)).is_ok());
    assert!(plan::verify(before,observed,Command::Throw).is_err());
    let mut changed=observed;changed.snapshot.inventory=Some((18,20,104));
    assert!(plan::verify_recovery_stats(before,changed,Some(Command::Throw)).is_err());
}
