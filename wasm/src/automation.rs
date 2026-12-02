//! Bounded offline automation dry-run. No host calls, network or live state mutations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action { Collect, Throw }
impl Action {
    pub fn label(self) -> &'static str {
        match self { Self::Collect => "Collect", Self::Throw => "Throw" }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Step { pub at: u32, pub action: Action, pub balls_after: u32 }
pub const HORIZON: u32 = 60;
pub const GAP: u32 = 2;
pub const MAX_STEPS: usize = 30;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Config {
    pub balls: u32, pub capacity: u32, pub gain: u32,
    pub collect_interval: u32, pub throw_interval: u32,
}
/// Simulates an initially ready game on a virtual clock. No live cooldown
/// history, latency, success rates or server guarantees are inferred.
pub fn dry_run(c: Config) -> Option<Vec<Step>> {
    if c.capacity == 0 || c.balls > c.capacity || c.gain == 0
        || c.collect_interval == 0 || c.throw_interval == 0 { return None; }
    let mut balls = c.balls;
    let (mut now, mut collect_at, mut throw_at) = (0u32, 0u32, 0u32);
    let mut steps = Vec::new();
    while now < HORIZON && steps.len() < MAX_STEPS {
        let collect = if balls < c.capacity { now.max(collect_at) } else { u32::MAX };
        let throw = if balls > 0 { now.max(throw_at) } else { u32::MAX };
        let at = collect.min(throw);
        if at >= HORIZON { break; }
        let action = if throw <= collect {
            balls -= 1;
            throw_at = at.saturating_add(c.throw_interval);
            Action::Throw
        } else {
            balls += c.gain.min(c.capacity - balls);
            collect_at = at.saturating_add(c.collect_interval);
            Action::Collect
        };
        steps.push(Step { at, action, balls_after: balls });
        now = at + GAP;
    }
    Some(steps)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn config() -> Config {
        Config { balls: 0, capacity: 5, gain: 1, collect_interval: 30, throw_interval: 5 }
    }
    #[test]
    fn empty_inventory_collects_first() {
        let steps = dry_run(config()).unwrap();
        assert_eq!(steps[0], Step { at: 0, action: Action::Collect, balls_after: 1 });
        assert_eq!(steps[1], Step { at: 2, action: Action::Throw, balls_after: 0 });
        assert_eq!(steps[2].at, 30);
    }
    #[test]
    fn full_inventory_throws_first() {
        let steps = dry_run(Config { balls: 5, ..config() }).unwrap();
        assert_eq!(steps[0], Step { at: 0, action: Action::Throw, balls_after: 4 });
    }
    #[test]
    fn caps_inventory_and_respects_both_intervals() {
        let c = Config { balls: 2, capacity: 3, gain: u32::MAX, collect_interval: 7, throw_interval: 5 };
        let steps = dry_run(c).unwrap();
        let mut last_c = None;
        let mut last_t = None;
        let mut balls = c.balls;
        for (i,s) in steps.iter().enumerate() {
            assert!(s.at < HORIZON && s.balls_after <= c.capacity);
            if i > 0 { assert!(s.at >= steps[i-1].at + GAP); }
            match s.action {
                Action::Collect => {
                    if let Some(t) = last_c { assert!(s.at >= t + c.collect_interval); }
                    last_c = Some(s.at);
                    assert!(balls < c.capacity);
                    balls += c.gain.min(c.capacity-balls);
                }
                Action::Throw => {
                    if let Some(t) = last_t { assert!(s.at >= t + c.throw_interval); }
                    last_t = Some(s.at);
                    assert!(balls > 0);
                    balls -= 1;
                }
            }
            assert_eq!(s.balls_after, balls);
        }
        assert!(steps.len() <= MAX_STEPS);
        assert_eq!(steps, dry_run(c).unwrap());
    }
    #[test]
    fn invalid_config_is_rejected() {
        assert!(dry_run(Config { balls: 6, ..config() }).is_none());
        assert!(dry_run(Config { capacity: 0, ..config() }).is_none());
        assert!(dry_run(Config { gain: 0, ..config() }).is_none());
        assert!(dry_run(Config { collect_interval: 0, ..config() }).is_none());
        assert!(dry_run(Config { throw_interval: 0, ..config() }).is_none());
    }
    #[test]
    fn huge_intervals_do_not_overflow() {
        let c = Config { collect_interval: u32::MAX, throw_interval: u32::MAX, ..config() };
        assert_eq!(dry_run(c).unwrap().len(), 2);
    }
}

#[derive(Clone, Debug)]
pub struct Run {
    config: Config, steps: Vec<Step>, cursor: usize, pending: Option<Step>,
    time: u32, balls: u32, status: &'static str, active: bool,
}
impl Run {
    pub fn start(config: Config) -> Option<Self> {
        let steps=dry_run(config)?;
        let active=!steps.is_empty();
        Some(Self { config, steps, cursor:0, pending:None, time:0,
            balls:config.balls, status:if active{"Ready"}else{"Complete"}, active })
    }
    pub fn active(&self)->bool{self.active}
    pub fn status(&self)->&'static str{self.status}
    pub fn time(&self)->u32{self.time}
    pub fn balls(&self)->u32{self.balls}
    pub fn capacity(&self)->u32{self.config.capacity}
    pub fn completed(&self)->usize{self.cursor}
    pub fn total(&self)->usize{self.steps.len()}
    pub fn pending(&self)->Option<Step>{self.pending}
    pub fn stop(&mut self,reason:&'static str){
        if self.active{self.active=false;self.pending=None;self.status=reason;}
    }
    pub fn advance(&mut self){
        if !self.active||self.pending.is_some(){return;}
        if let Some(step)=self.steps.get(self.cursor).copied(){
            self.time=step.at;self.pending=Some(step);self.status="Waiting for mock response";
        }else{self.stop("Complete");}
    }
    fn reply(&mut self,observed:u32){
        if !self.active{return;}
        let Some(step)=self.pending else{return;};
        if observed!=step.balls_after{self.stop("Mock response mismatch");return;}
        self.balls=observed;self.cursor+=1;self.pending=None;
        if self.cursor==self.steps.len(){self.stop("Complete");}else{self.status="Ready";}
    }
    pub fn success(&mut self){
        if let Some(step)=self.pending{self.reply(step.balls_after);}
    }
    pub fn mismatch(&mut self){
        if let Some(step)=self.pending{self.reply(if step.balls_after==0{1}else{0});}
    }
    pub fn timeout(&mut self){
        if self.active&&self.pending.is_some(){self.time=self.time.saturating_add(10);self.stop("Mock timeout");}
    }
}
#[cfg(test)]
mod executor_tests{
    use super::*;
    fn start()->Run{
        Run::start(Config{balls:0,capacity:5,gain:1,collect_interval:30,throw_interval:5}).unwrap()
    }
    #[test] fn one_pending_and_confirmed_only(){
        let mut r=start();r.advance();let pending=r.pending();r.advance();
        assert_eq!(r.pending(),pending);assert_eq!(r.balls(),0);assert_eq!(r.completed(),0);
        r.success();assert_eq!(r.balls(),1);assert_eq!(r.completed(),1);
        r.success();assert_eq!(r.completed(),1);assert!(r.pending().is_none());
    }
    #[test] fn successful_run_finishes(){
        let mut r=start();let n=r.total();
        for _ in 0..n{r.advance();r.success();}
        assert!(!r.active());assert_eq!(r.status(),"Complete");assert_eq!(r.completed(),n);
        r.advance();assert!(r.pending().is_none());
    }
    #[test] fn timeout_stops_without_applying(){
        let mut r=start();r.advance();r.timeout();assert_eq!(r.status(),"Mock timeout");
        assert_eq!(r.time(),10);assert_eq!(r.balls(),0);assert_eq!(r.completed(),0);assert!(!r.active());
        r.success();assert_eq!(r.balls(),0);
    }
    #[test] fn mismatch_stops_without_applying(){
        let mut r=start();r.advance();r.mismatch();assert_eq!(r.status(),"Mock response mismatch");
        assert!(!r.active());assert_eq!(r.balls(),0);assert_eq!(r.completed(),0);
    }
    #[test] fn stop_clears_pending_and_is_terminal(){
        let mut r=start();r.advance();r.stop("Account changed");r.success();r.advance();r.stop("other");
        assert_eq!(r.status(),"Account changed");assert!(r.pending().is_none());assert_eq!(r.completed(),0);
    }
    #[test] fn responses_without_pending_are_noops(){
        let mut r=start();r.success();r.timeout();r.mismatch();
        assert!(r.active());assert_eq!(r.status(),"Ready");assert_eq!(r.capacity(),5);assert_eq!(r.time(),0);
    }
}
