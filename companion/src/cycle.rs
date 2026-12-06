//! Pure timing model for explicitly authorized test sessions.
//! Positive-only timing margin; no network requests or retries.
use crate::model::Command;
use std::time::{Duration,Instant};
use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher,Hasher};
pub const MAX_STEPS:usize=64;
pub const MAX_DURATION:Duration=Duration::from_secs(600);
pub const THROW_INTERVAL:Duration=Duration::from_secs(3);
pub const THROW_JITTER_MAX_MS:u64=200;
// Once input has been accepted and its draft has cleared, a delayed
// observation can still settle that same action. No new input in this wait.
pub const LATE_RESULT_LIMIT:Duration=Duration::from_secs(120);
// One retry of a read-only snapshot, never a control action.
pub const ELEMENT_NOT_AVAILABLE:u32=0x80040201;
pub fn stale_read_delay(code:u32,remaining:Option<Duration>)->Option<Duration>{
    let delay=Duration::from_millis(500);
    (code==ELEMENT_NOT_AVAILABLE&&remaining.is_none_or(|r|r>delay)).then_some(delay)
}
// A caller supplies only a read/prepare operation, not an effect. The
// operation is repeated at most once; recovery never handles a second error.
pub fn retry_read_once<T,E>(mut read:impl FnMut()->Result<T,E>,
    mut recover:impl FnMut(&E)->Result<bool,E>)->Result<T,E>{
    match read(){
        Err(e) if recover(&e)?=>read(),
        other=>other,
    }
}
// The effect closure is invoked only after complete preparation and fresh
// external validation. Its error can never enter retry_read_once.
pub fn prepare_then_effect<T,U,E>(read:impl FnMut()->Result<T,E>,
    recover:impl FnMut(&E)->Result<bool,E>,validate:impl FnOnce()->Result<(),E>,
    effect:impl FnOnce(T)->Result<U,E>)->Result<U,E>{
    let prepared=retry_read_once(read,recover)?;
    validate()?;
    effect(prepared)
}
// A passive reacquisition must fit both the session and result-wait budget.
pub fn read_retry_deadline(session:Option<Instant>,boundary:Option<Instant>)->Option<Instant>{
    match (session,boundary){
        (Some(a),Some(b))=>Some(a.min(b)),
        (a,b)=>a.or(b),
    }
}
// Read-only recovery probes are intentionally infrequent during an outage.
pub const MAX_RECOVERY_PROBES:u32=3;
pub const MAX_RECOVERY_DURATION:Duration=Duration::from_secs(240);
pub fn recovery_expired(attempt:u32,elapsed:Duration)->bool{
    attempt>=MAX_RECOVERY_PROBES||elapsed>=MAX_RECOVERY_DURATION
}
pub fn recovery_backoff(attempt:u32)->Duration{
    Duration::from_secs(15u64<<attempt.min(3))
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ResultWait{Normal,Late,Expired}
pub fn result_wait(elapsed:Duration,normal:Duration)->ResultWait{
    if elapsed>=LATE_RESULT_LIMIT{ResultWait::Expired}
    else if elapsed>=normal{ResultWait::Late}
    else{ResultWait::Normal}
}
// Only called after accepted input, current empty-composer validation,
// and examination of available observations. A long pause may skip Late.
pub fn result_recovery_due(elapsed:Duration,unlimited:bool)->bool{
    unlimited&&elapsed>=Duration::from_secs(30)
}
// Force a new observation at the existing wait transitions; do not extend
// timeouts by throttling. The 30s recovery boundary is for the regular
// unlimited result path; template recovery already uses a 30s normal wait.
pub fn result_boundary_due(elapsed:Duration,normal:Duration,late_reported:bool,recovery_at_30:bool)->bool{
    elapsed>=LATE_RESULT_LIMIT||(!late_reported&&elapsed>=normal)||
        (recovery_at_30&&elapsed>=Duration::from_secs(30))
}
// Provenance comes from a successful paste or a completed input transition,
// never a prefix match against arbitrary user text.
pub enum InterruptedDraft<'a>{Exact(&'a str),Command{command:Command,accepted_tab:bool}}
impl<'a> InterruptedDraft<'a>{
    pub fn from_phase(command:Command,phase:crate::prepare::Phase)->Option<Self>{
        use crate::prepare::Phase;
        if command==Command::Throw{return None;}
        match phase{
            Phase::AwaitMenu|Phase::AwaitSelection=>Some(Self::Command{command,accepted_tab:false}),
            Phase::AwaitDraft|Phase::ReadyToSubmit=>Some(Self::Command{command,accepted_tab:true}),
            _=>None,
        }
    }
    pub fn matches(&self,value:&str)->bool{
        !value.is_empty()&&match self{
            Self::Exact(expected)=>*expected==value,
            Self::Command{command,accepted_tab}=>value==command.text()||(*accepted_tab&&command.draft_observed(value)),
        }
    }
}
// Read-only pause samples may be temporarily stale, but a persistent
// provider failure is not a normal focus pause. Missing composer remains
// distinct: it can mean the user is viewing another part of the window.
pub const PAUSE_STALE_LIMIT:u32=10;
#[derive(Default)]
pub struct PauseReadHealth{consecutive_stale:u32}
impl PauseReadHealth{
    pub fn clear(&mut self){self.consecutive_stale=0;}
    pub fn stale(&mut self)->bool{
        self.consecutive_stale=self.consecutive_stale.saturating_add(1);
        self.consecutive_stale>=PAUSE_STALE_LIMIT
    }
}
// Two consecutive matching foreground/composer observations are required.
#[derive(Default)]
pub struct ResumeGate{stable:bool}
impl ResumeGate{
    pub fn sample(&mut self,ready:bool)->bool{
        let resume=self.stable&&ready;
        self.stable=ready;
        resume
    }
}
// Throttle UIA only during passive observation. Native window and
// bridge checks remain outside this gate. A boundary always needs a fresh read.
const IDLE_UIA_INTERVAL:Duration=Duration::from_secs(1);
#[derive(Default)]
pub struct IdleReadGate{last_verified:Option<Instant>}
impl IdleReadGate{
    pub fn due(&self,now:Instant,boundary:bool)->bool{
        boundary||self.last_verified.is_none_or(|last|now.saturating_duration_since(last)>=IDLE_UIA_INTERVAL)
    }
    pub fn verified(&mut self,now:Instant){self.last_verified=Some(now);}
    pub fn reset(&mut self){self.last_verified=None;}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Limit{Bounded(usize),Unlimited}
impl Limit{
    pub fn total(self)->Option<u64>{match self{Self::Bounded(n)=>Some(n as u64),Self::Unlimited=>None}}
    pub fn deadline(self,now:Instant)->Option<Instant>{match self{Self::Bounded(_)=>Some(now+MAX_DURATION),Self::Unlimited=>None}}
}
pub fn expired(deadline:Option<Instant>,now:Instant)->bool{deadline.is_some_and(|d|now>=d)}
// The maximum usable batch is bounded by the entire inventory capacity.
pub fn full_refill_threshold(capacity:u32,batch:u32)->Option<u32>{
    if capacity==0||batch==0{return None;}
    Some(capacity.saturating_sub(batch))
}
pub struct Scheduler{
    cooldown:Duration, batch:u32, next_collect:Instant,next_throw:Instant,
    jitter_seed:Option<u64>,
}
impl Scheduler{
    pub fn new(now:Instant,cooldown:u32,batch:u32)->Option<Self>{
        // Session-local entropy; the PRNG is used only for a small timing margin.
        Self::with_seed(now,cooldown,batch,Some(RandomState::new().build_hasher().finish()))
    }
    fn with_seed(now:Instant,cooldown:u32,batch:u32,jitter_seed:Option<u64>)->Option<Self>{
        if !(1..=600).contains(&cooldown)||!(1..=100).contains(&batch){return None;}
        let cooldown=Duration::from_secs(u64::from(cooldown)+1);
        // Initial server timer is unknown. Wait at least one full cooldown.
        let mut scheduler=Self{cooldown,batch,next_collect:now+cooldown,next_throw:now,jitter_seed};
        let delay=scheduler.throw_delay();
        scheduler.next_throw=now+delay;
        Some(scheduler)
    }
    fn throw_delay(&mut self)->Duration{
        let margin=self.jitter_seed.as_mut().map_or(0,|seed|{
            *seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            (*seed>>32)%(THROW_JITTER_MAX_MS+1)
        });
        THROW_INTERVAL+Duration::from_millis(margin)
    }
    pub fn next_throw_at(&self)->Instant{self.next_throw}
    pub fn next(&self,now:Instant,balls:u32,capacity:u32)->Option<Command>{
        if capacity==0||balls>capacity{return None;}
        if full_refill_threshold(capacity,self.batch).is_some_and(|threshold|balls<=threshold)&&now>=self.next_collect{
            Some(Command::Collect)
        }else if balls>0&&now>=self.next_throw{
            Some(Command::Throw)
        }else{None}
    }
    // Call only after verified completion, using confirmation time.
    pub fn cooldown_refused(&mut self,command:Command,now:Instant)->Duration{
        let margin=Duration::from_secs(1);
        match command{
            Command::Throw=>{
                let delay=THROW_INTERVAL+margin;
                self.next_throw=self.next_throw.max(now+delay);
                self.next_throw.saturating_duration_since(now)
            },
            Command::Collect=>{
                let delay=self.cooldown+margin;
                self.next_collect=self.next_collect.max(now+delay);
                self.next_collect.saturating_duration_since(now)
            },
            _=>Duration::ZERO,
        }
    }
    pub fn completed(&mut self,command:Command,confirmed_at:Instant){
        match command{
            Command::Collect=>self.next_collect=confirmed_at+self.cooldown,
            Command::Throw=>{
                let delay=self.throw_delay();
                self.next_throw=confirmed_at+delay;
            },
            Command::Stats|Command::Shop=>{}, // Setup queries are outside the gameplay scheduler.
        }
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn interrupted_draft_is_exact_and_never_post_submit(){
        use crate::prepare::Phase;
        let t=InterruptedDraft::Exact("/throw target:@fixture");
        assert!(t.matches("/throw target:@fixture"));
        for value in ["","/throw","/throw target:@other","/throw target:@fixture ","ordinary text"]{
            assert!(!t.matches(value));
        }
        for command in [Command::Stats,Command::Collect]{
            let typed=InterruptedDraft::from_phase(command,Phase::AwaitMenu).unwrap();
            let ready=InterruptedDraft::from_phase(command,Phase::ReadyToSubmit).unwrap();
            let draft=format!("{} ",command.text());
            assert!(typed.matches(command.text()));
            assert!(!typed.matches(&draft));
            assert!(ready.matches(&draft));
            assert!(!ready.matches(&format!("{} extra",command.text())));
            for phase in [Phase::Initial,Phase::AwaitClear,Phase::Finished,Phase::Stopped]{
                assert!(InterruptedDraft::from_phase(command,phase).is_none());
            }
        }
        assert!(InterruptedDraft::from_phase(Command::Throw,Phase::ReadyToSubmit).is_none());
    }
    #[test]fn focus_resume_requires_two_consecutive_ready_samples(){
        let mut gate=ResumeGate::default();
        for ready in [false,true,false,true,false,false,true]{
            assert!(!gate.sample(ready));
        }
        assert!(gate.sample(true));
        assert!(!gate.sample(false));
        assert!(!gate.sample(true));
        assert!(gate.sample(true));
    }
    #[test]fn idle_read_gate_requires_fresh_boundary_and_resumed_reads(){
        let t=Instant::now();
        let mut gate=IdleReadGate::default();
        assert!(gate.due(t,false));
        gate.verified(t);
        for ms in [0,250,500,750,999]{
            let now=t+Duration::from_millis(ms);
            assert!(!gate.due(now,false));
            assert!(gate.due(now,true));
        }
        assert!(gate.due(t+Duration::from_secs(1),false));
        gate.verified(t+Duration::from_secs(1));
        assert!(!gate.due(t+Duration::from_millis(1250),false));
        gate.reset();
        assert!(gate.due(t+Duration::from_millis(1250),false));
    }
    #[test]fn read_retry_reconstructs_evidence_once_and_never_retries_an_effect(){
        use std::cell::Cell;
        // All three UIA effect paths share this exact prepare/effect driver.
        // Model each read boundary with stale, persistent, fatal, expired,
        // external-validation and post-effect failures.
        for stage in ["control","paste","target"]{
            for fault in 0..7{
                let calls=Cell::new(0);
                let effects=Cell::new(0);
                let validation=Cell::new(0);
                let result=prepare_then_effect(||{
                    let n=calls.get();calls.set(n+1);
                    match (fault,n){(1,0)|(2,_)=>Err(ELEMENT_NOT_AVAILABLE),
                        (3,0)=>Err(0x80010108),(4,0)=>Err(ELEMENT_NOT_AVAILABLE),_=>Ok(n)}
                },|code|Ok(*code==ELEMENT_NOT_AVAILABLE&&fault!=4),
                ||{validation.set(validation.get()+1);if fault==5{Err(0x80004004)}else{Ok(())}},
                |prepared|{
                    effects.set(effects.get()+1);
                    assert_eq!(prepared,calls.get()-1);
                    if fault==6{Err(ELEMENT_NOT_AVAILABLE)}else{Ok(())}
                });
                assert_eq!(calls.get(),if matches!(fault,1|2){2}else{1},"{stage}/{fault}");
                assert_eq!(validation.get(),if matches!(fault,0|1|5|6){1}else{0},"{stage}/{fault}");
                assert_eq!(effects.get(),if matches!(fault,0|1|6){1}else{0},"{stage}/{fault}");
                assert_eq!(result.is_ok(),matches!(fault,0|1),"{stage}/{fault}");
            }
        }
    }
    #[test]fn read_retry_does_not_run_again_when_revalidation_fails(){
        use std::cell::Cell;
        let calls=Cell::new(0);
        let r:Result<(),u32>=retry_read_once(||{calls.set(calls.get()+1);Err(ELEMENT_NOT_AVAILABLE)},
            |_|Err(0x80004004));
        assert_eq!(r,Err(0x80004004));assert_eq!(calls.get(),1);
    }
    #[test]fn recovery_budget_is_bounded_even_after_suspend(){
        assert!(!recovery_expired(2,Duration::from_secs(239)));
        assert!(recovery_expired(3,Duration::ZERO));
        assert!(recovery_expired(0,MAX_RECOVERY_DURATION));
        assert!(recovery_expired(0,Duration::from_secs(3600)));
    }
    #[test]fn recovery_backoff_is_capped(){
        assert_eq!((0..6).map(|n|recovery_backoff(n).as_secs()).collect::<Vec<_>>(),vec![15,30,60,120,120,120]);
        assert_eq!(recovery_backoff(u32::MAX),Duration::from_secs(120));
    }
    #[test]fn late_result_wait_has_hard_boundary(){
        for normal in [Duration::from_secs(8),Duration::from_secs(30)]{
            assert_eq!(result_wait(normal-Duration::from_millis(1),normal),ResultWait::Normal);
            assert_eq!(result_wait(normal,normal),ResultWait::Late);
            assert_eq!(result_wait(LATE_RESULT_LIMIT-Duration::from_millis(1),normal),ResultWait::Late);
            assert_eq!(result_wait(LATE_RESULT_LIMIT,normal),ResultWait::Expired);
        }
    }
    #[test]fn stale_read_delay_only_accepts_element_unavailable_with_budget(){
        let delay=Duration::from_millis(500);
        assert_eq!(stale_read_delay(ELEMENT_NOT_AVAILABLE,None),Some(delay));
        assert_eq!(stale_read_delay(ELEMENT_NOT_AVAILABLE,Some(delay+Duration::from_millis(1))),Some(delay));
        for remaining in [Duration::ZERO,Duration::from_millis(499),delay]{
            assert_eq!(stale_read_delay(ELEMENT_NOT_AVAILABLE,Some(remaining)),None);
        }
        for code in [0x80040200,0x80010108,0x800706ba,0x80004005]{
            assert_eq!(stale_read_delay(code,None),None);
        }
    }
    #[test]fn read_retry_deadline_preserves_the_earliest_bound(){
        let t=Instant::now();
        let short=t+Duration::from_secs(8);
        let long=t+Duration::from_secs(120);
        assert_eq!(read_retry_deadline(None,None),None);
        assert_eq!(read_retry_deadline(Some(short),None),Some(short));
        assert_eq!(read_retry_deadline(None,Some(long)),Some(long));
        assert_eq!(read_retry_deadline(Some(long),Some(short)),Some(short));
        assert_eq!(read_retry_deadline(Some(short),Some(long)),Some(short));
        let now=short-Duration::from_millis(499);
        assert_eq!(stale_read_delay(ELEMENT_NOT_AVAILABLE,
            read_retry_deadline(Some(long),Some(short)).map(|d|d.saturating_duration_since(now))),None);
    }
    #[test]fn pause_read_health_bounds_consecutive_stale_failures(){
        let mut h=PauseReadHealth::default();
        for _ in 1..PAUSE_STALE_LIMIT{assert!(!h.stale());}
        h.clear();
        for _ in 1..PAUSE_STALE_LIMIT{assert!(!h.stale());}
        assert!(h.stale());
        assert!(h.stale());
        h.clear();
        assert!(!h.stale());
    }
    #[test]fn recovery_boundary_is_not_lost_after_a_long_pause(){
        for elapsed in [Duration::ZERO,Duration::from_millis(29999),Duration::from_secs(30),
            Duration::from_secs(119),LATE_RESULT_LIMIT,Duration::from_secs(3600)]{
            assert!(!result_recovery_due(elapsed,false));
            assert_eq!(result_recovery_due(elapsed,true),elapsed>=Duration::from_secs(30));
        }
        assert_eq!(result_wait(LATE_RESULT_LIMIT,Duration::from_secs(8)),ResultWait::Expired);
        assert!(result_recovery_due(LATE_RESULT_LIMIT,true));
    }
    #[test]fn passive_result_boundaries_do_not_extend_existing_timeouts(){
        let ms=Duration::from_millis;
        let normal=Duration::from_secs(8);
        assert!(!result_boundary_due(ms(7999),normal,false,true));
        assert!(result_boundary_due(ms(8000),normal,false,true));
        assert!(!result_boundary_due(ms(8001),normal,true,true));
        assert!(!result_boundary_due(ms(29999),normal,true,true));
        assert!(result_boundary_due(ms(30000),normal,true,true));
        assert!(!result_boundary_due(ms(30000),normal,true,false));
        let template=Duration::from_secs(30);
        assert!(!result_boundary_due(ms(29999),template,false,false));
        assert!(result_boundary_due(ms(30000),template,false,false));
        assert!(!result_boundary_due(ms(30001),template,true,false));
        assert!(result_boundary_due(LATE_RESULT_LIMIT,template,true,false));
        assert!(result_boundary_due(LATE_RESULT_LIMIT,normal,true,true));
    }
    #[test]fn unlimited_has_no_fixed_step_or_time_budget(){
        let t=Instant::now();
        let finite=Limit::Bounded(MAX_STEPS);
        assert_eq!(finite.total(),Some(MAX_STEPS as u64));
        assert!(!expired(finite.deadline(t),t+MAX_DURATION-Duration::from_secs(1)));
        assert!(expired(finite.deadline(t),t+MAX_DURATION));
        let continuous=Limit::Unlimited;
        assert_eq!(continuous.total(),None);
        assert!(!expired(continuous.deadline(t),t+Duration::from_secs(86400)));
    }
    #[test]fn full_refill_threshold_all_levels_and_inventory_boundaries(){
        let t=Instant::now();
        for pockets in 0..=10{for shovel in 0..=5{for mittens in 0..=5{
            let capacity:u32=5+3*pockets;
            let batch:u32=1+shovel;
            let cooldown=30-4*mittens;
            let s=Scheduler::with_seed(t,cooldown,batch,None).unwrap();
            let due=t+Duration::from_secs(u64::from(cooldown)+1);
            let threshold=capacity.saturating_sub(batch);
            assert_eq!(full_refill_threshold(capacity,batch),Some(threshold));
            for balls in 0..=capacity{
                assert_ne!(s.next(due-Duration::from_millis(1),balls,capacity),Some(Command::Collect));
                assert_eq!(s.next(due,balls,capacity)==Some(Command::Collect),balls<=threshold);
            }
        }}}
        assert_eq!(full_refill_threshold(0,6),None);
        assert_eq!(full_refill_threshold(35,0),None);
        assert_eq!(full_refill_threshold(5,6),Some(0));
    }
    #[test]fn independent_timers_and_no_tiny_refill(){
        let t=Instant::now();
        let mut s=Scheduler::with_seed(t,18,5,None).unwrap();
        let at=|n|t+Duration::from_secs(n);
        assert_eq!(s.next(t,17,20),None);
        assert_eq!(s.next(at(2),17,20),None);
        assert_eq!(s.next(at(3),17,20),Some(Command::Throw));
        s.completed(Command::Throw,at(3));
        assert_eq!(s.next(at(5),16,20),None);
        assert_eq!(s.next(at(6),16,20),Some(Command::Throw));
        s.completed(Command::Throw,at(6));
        assert_eq!(s.next(at(19),16,20),Some(Command::Throw));
        assert_eq!(s.next(at(19),15,20),Some(Command::Collect));
        s.completed(Command::Collect,at(19));
        assert_eq!(s.next(at(20),20,20),Some(Command::Throw));
        assert_eq!(s.next(at(37),0,20),None);
        assert_eq!(s.next(at(38),0,20),Some(Command::Collect));
    }
    #[test]fn synthetic_mixed_fixture(){
        let t=Instant::now();
        let at=|n|t+Duration::from_secs(n);
        let mut scheduler=Scheduler::with_seed(t,18,6,None).unwrap();
        // Fixed fixture from verified shop parameters, not a live executor.
        assert_eq!(scheduler.next(at(0),18,20),None);
        let mut balls=18;
        for second in [3,6,9,12]{
            assert_eq!(scheduler.next(at(second),balls,20),Some(Command::Throw));
            scheduler.completed(Command::Throw,at(second));
            balls-=1;
            assert_eq!(scheduler.next(at(second+1),balls,20),None);
        }
        assert_eq!(balls,14);
        assert_eq!(scheduler.next(at(19),balls,20),Some(Command::Collect));
        scheduler.completed(Command::Collect,at(19));
        assert_eq!(scheduler.next(at(20),20,20),Some(Command::Throw));
        assert_eq!(scheduler.next(at(37),0,20),None);
        assert_eq!(scheduler.next(at(38),0,20),Some(Command::Collect));
    }
    #[test]fn throw_interval_has_exact_three_second_boundary(){
        let t=Instant::now();
        let mut s=Scheduler::with_seed(t,18,6,None).unwrap();
        assert_eq!(THROW_INTERVAL,Duration::from_secs(3));
        let sent=t+THROW_INTERVAL;
        assert_eq!(s.next(sent-Duration::from_millis(1),20,20),None);
        assert_eq!(s.next(sent,20,20),Some(Command::Throw));
        s.completed(Command::Throw,sent);
        assert_eq!(s.next(sent+Duration::from_millis(2999),19,20),None);
        assert_eq!(s.next(sent+Duration::from_millis(3000),19,20),Some(Command::Throw));
    }
    #[test]fn cooldown_refusal_waits_full_interval_without_shortening_existing_timer(){
        let t=Instant::now();
        let mut s=Scheduler::with_seed(t,18,6,None).unwrap();
        let now=t+Duration::from_secs(30);
        assert_eq!(s.cooldown_refused(Command::Throw,now),Duration::from_secs(4));
        assert_eq!(s.next(now+Duration::from_millis(3999),15,20),None);
        assert_eq!(s.next(now+Duration::from_secs(4),15,20),Some(Command::Throw));
        assert_eq!(s.cooldown_refused(Command::Collect,now),Duration::from_secs(20));
        assert_eq!(s.next(now+Duration::from_millis(19999),0,20),None);
        assert_eq!(s.next(now+Duration::from_secs(20),0,20),Some(Command::Collect));
    }
    #[test]fn acceptance_and_confirmation_are_separate_clocks(){
        let t=Instant::now();
        let mut s=Scheduler::with_seed(t,18,6,None).unwrap();
        let sent=t+THROW_INTERVAL;
        let confirmed=sent+Duration::from_millis(1300);
        // Caller records completion only after a matching observation.
        s.completed(Command::Throw,confirmed);
        assert_eq!(s.next(confirmed,19,20),None);
        assert_eq!(s.next(confirmed+THROW_INTERVAL-Duration::from_millis(1),19,20),None);
        assert_eq!(s.next(confirmed+THROW_INTERVAL,19,20),Some(Command::Throw));
        let collect=t+Duration::from_secs(20);
        s.completed(Command::Collect,collect);
        assert_eq!(s.next(collect+Duration::from_secs(18),0,20),None);
        assert_eq!(s.next(collect+Duration::from_secs(19),0,20),Some(Command::Collect));
    }
    #[test]fn randomized_offline_confirmation_latency_fixture(){
        // Reproducible pseudo-random latencies; no live delay or input changes.
        let t=Instant::now();
        let mut seed=0x5eed_u64;
        for _ in 0..1000 {
            seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let latency=Duration::from_millis((seed>>32)%8001);
            let mut s=Scheduler::with_seed(t,18,6,None).unwrap();
            let sent=t+THROW_INTERVAL;
            let confirmed=sent+latency;
            s.completed(Command::Throw,confirmed);
            let expected=confirmed+THROW_INTERVAL;
            assert_eq!(s.next(expected,19,20),Some(Command::Throw));
            assert_eq!(s.next(confirmed,19,20),None);
            assert_eq!(s.next(expected-Duration::from_millis(1),19,20),None);
        }
    }
    #[test]fn positive_throw_jitter_is_bounded_and_stable(){
        let t=Instant::now();
        let max=THROW_INTERVAL+Duration::from_millis(THROW_JITTER_MAX_MS);
        let live=Scheduler::new(t,18,6).unwrap();
        assert!(live.jitter_seed.is_some());
        assert!((THROW_INTERVAL..=max).contains(&live.next_throw_at().duration_since(t)));
        let mut s=Scheduler::with_seed(t,18,6,Some(0x5eed)).unwrap();
        let mut copy=Scheduler::with_seed(t,18,6,Some(0x5eed)).unwrap();
        let mut seen=std::collections::BTreeSet::new();
        for n in 0..1000{
            let sent=t+Duration::from_secs(4*n+4);
            s.completed(Command::Throw,sent);
            copy.completed(Command::Throw,sent);
            let due=s.next_throw_at();
            let delay=due.duration_since(sent);
            assert!((THROW_INTERVAL..=max).contains(&delay));
            assert_eq!(due,copy.next_throw_at());
            assert_eq!(s.next(due-Duration::from_millis(1),19,20),None);
            assert_eq!(s.next(due,19,20),Some(Command::Throw));
            assert_eq!(s.next_throw_at(),due);
            seen.insert(delay);
        }
        assert!(seen.len()>1);
        let due=s.next_throw_at();
        let collect=t+Duration::from_secs(4005);
        s.completed(Command::Collect,collect);
        assert_eq!(s.next_throw_at(),due);
        assert_eq!(s.next(collect+Duration::from_millis(18999),0,20),None);
        assert_eq!(s.next(collect+Duration::from_secs(19),0,20),Some(Command::Collect));
    }
    #[test]fn invalid_timing_and_empty(){
        let t=Instant::now();
        assert!(Scheduler::with_seed(t,0,5,None).is_none());
        assert!(Scheduler::with_seed(t,18,0,None).is_none());
        let s=Scheduler::with_seed(t,18,5,None).unwrap();
        assert_eq!(s.next(t,0,20),None);
        assert_eq!(s.next(t+Duration::from_secs(20),20,20),Some(Command::Throw));
        assert_eq!(s.next(t+Duration::from_secs(20),21,20),None);
    }
}
