//! Opt-in, bounded timing aggregates and isolated explicit synthetic probes.
//! No host, persistence, real account inputs, or gameplay operations.
use crate::{catalog,core,forecast,optimizer,planner};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
#[repr(usize)]
pub enum Metric {
    Strategy,StrategyCache,Forecast,ForecastCache,Payback,PaybackCache,
    Frozen,FrozenCache,Revalidate,EconomyTree,EndgameProjection,EndgameCompare,
    SyntheticHour,SyntheticLong,SyntheticCache,SyntheticForecast,SyntheticPayback,
}
impl Metric {
    pub const ALL:[Self;17]=[Self::Strategy,Self::StrategyCache,Self::Forecast,Self::ForecastCache,
        Self::Payback,Self::PaybackCache,Self::Frozen,Self::FrozenCache,Self::Revalidate,
        Self::EconomyTree,Self::EndgameProjection,Self::EndgameCompare,Self::SyntheticHour,
        Self::SyntheticLong,Self::SyntheticCache,Self::SyntheticForecast,Self::SyntheticPayback];
    pub fn label(self)->&'static str{
        match self{
            Self::Strategy=>"Strategy cold",Self::StrategyCache=>"Strategy cached",
            Self::Forecast=>"MAX forecast cold",Self::ForecastCache=>"MAX forecast cached",
            Self::Payback=>"Payback cold",Self::PaybackCache=>"Payback cached",
            Self::Frozen=>"Frozen MAX cold",Self::FrozenCache=>"Frozen MAX cached",
            Self::Revalidate=>"Gateway planner revalidation",Self::EconomyTree=>"Economy tree construction",
            Self::EndgameProjection=>"Endgame projection",Self::EndgameCompare=>"Endgame comparison",
            Self::SyntheticHour=>"Synthetic strategy 1h",Self::SyntheticLong=>"Synthetic strategy 12h",
            Self::SyntheticCache=>"Synthetic cached batch (1000 requests)",
            Self::SyntheticForecast=>"Synthetic fixed-plan MAX 12h",
            Self::SyntheticPayback=>"Synthetic shovel payback 12h",
        }
    }
    pub fn task(task:planner::Task,reused:bool)->Self{
        match (task,reused){
            (planner::Task::Strategy(_),false)=>Self::Strategy,
            (planner::Task::Strategy(_),true)=>Self::StrategyCache,
            (planner::Task::MaxForecast,false)=>Self::Forecast,
            (planner::Task::MaxForecast,true)=>Self::ForecastCache,
            (planner::Task::Payback(_),false)=>Self::Payback,
            (planner::Task::Payback(_),true)=>Self::PaybackCache,
        }
    }
}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct Sample {
    pub count:u64,pub sum_ms:u64,pub max_ms:u64,pub last_ms:u64,
    pub zero:u64,pub reversed:u64,pub unsuccessful:u64,pub max_actions:u64,
}
impl Sample {
    const EMPTY:Self=Self{count:0,sum_ms:0,max_ms:0,last_ms:0,zero:0,reversed:0,unsuccessful:0,max_actions:0};
    pub fn record(&mut self,start:u64,end:u64,ok:bool,actions:u64){
        if !ok{self.unsuccessful=self.unsuccessful.saturating_add(1);return;}
        let Some(ms)=end.checked_sub(start)else{
            self.reversed=self.reversed.saturating_add(1);return;
        };
        self.count=self.count.saturating_add(1);
        self.sum_ms=self.sum_ms.saturating_add(ms);
        self.max_ms=self.max_ms.max(ms);
        self.last_ms=ms;
        self.zero=self.zero.saturating_add(u64::from(ms==0));
        self.max_actions=self.max_actions.max(actions);
    }
    pub fn mean(self)->Option<f64>{(self.count>0).then(||self.sum_ms as f64/self.count as f64)}
    pub fn present(self)->bool{self.count>0||self.reversed>0||self.unsuccessful>0}
}
#[derive(Clone,Debug)]
pub struct Report{rows:[Sample;17]}
impl Report {
    pub const fn new()->Self{Self{rows:[Sample::EMPTY;17]}}
    pub fn sample(&self,m:Metric)->Sample{self.rows[m as usize]}
    pub fn record(&mut self,m:Metric,start:u64,end:u64,ok:bool,actions:u64){
        self.rows[m as usize].record(start,end,ok,actions);
    }
    pub fn render(&self,version:&'static str,host:&str,enabled:bool)->String{
        use std::fmt::Write;
        let host=crate::ui_state::host_version_label(host);
        let mut s=format!("Snowball Lab {version} | host {host}\nperformance enabled={enabled}\nclock=host.now unix milliseconds; nonmonotonic; zero=below resolution; guest only\n");
        for m in Metric::ALL{
            let v=self.sample(m);
            if !v.present(){continue;}
            let mean=v.mean().map_or_else(||"n/a".to_owned(),|x|format!("{x:.2}"));
            let duration=|ms:u64|if v.count==0{"n/a".to_owned()}else{ms.to_string()};
            let _=writeln!(s,"{}: n={} mean_ms={} last_ms={} max_ms={} zero={} reversed={} unsuccessful={} max_actions={}",
                m.label(),v.count,mean,duration(v.last_ms),duration(v.max_ms),v.zero,v.reversed,v.unsuccessful,v.max_actions);
        }
        s
    }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Probe{Hour,Long,Forecast,Payback}
fn fixture(long:bool)->planner::Context{
    // Private local tracker, never shared with the host's Tracker.
    let mut t=core::Tracker::default();
    t.apply(1,1,core::Response::Stats(core::Stats{
        balls:0,capacity:5,coins:0,hits:0,misses:0,times_hit:0,collected:0,
        chance:50,cooldown:30,upgrades:std::array::from_fn(|i|(0,catalog::CAPS[i]))}));
    let mut s=planner::Settings::DEFAULT;
    if long{s.adjust_interval(-2);s.adjust_horizon(3);}
    planner::Context::from_observed(planner::Scope{account:1,epoch:1},&t.view(),None,&[],s)
        .expect("constant validated synthetic fixture")
}
// Each press runs one bounded task. Cache batch is 1000 lookups only;
// no implicit heavy task, no queued jobs, no real workspace access.
pub fn run_probe(probe:Probe,clock:impl Fn()->u64,report:&mut Report)->bool{
    let c=fixture(probe!=Probe::Hour);
    match probe{
        Probe::Hour|Probe::Long=>{
            let mut w=planner::Workspace::new();
            let task=planner::Task::Strategy(optimizer::Objective::FastestMax);
            let start=clock();
            let status=w.calculate_interactive(c,task);
            let end=clock();
            let actions=match status{Ok(planner::RunStatus::Computed{actions})=>actions,_=>0};
            let ok=actions>0&&actions<=planner::task_bound(c,task);
            report.record(if probe==Probe::Hour{Metric::SyntheticHour}else{Metric::SyntheticLong},
                start,end,ok,actions);
            if !ok{return false;}
            let start=clock();
            let mut cached=true;
            for _ in 0..1000{
                if std::hint::black_box(w.calculate_interactive(std::hint::black_box(c),task))
                    !=Ok(planner::RunStatus::Reused){cached=false;break;}
            }
            report.record(Metric::SyntheticCache,start,clock(),cached,0);
            cached
        },
        Probe::Forecast|Probe::Payback=>{
            let scenario=c.settings().scenario();
            let task=if probe==Probe::Forecast{planner::Task::MaxForecast}else{planner::Task::Payback(1)};
            // Fixed full purchase sequence for timing only, not a recommendation
            // or an optimizer output. Fixture setup excluded from timer.
            let plan:Vec<_>=[1,3,2,0].into_iter().flat_map(|i|
                std::iter::repeat_n(i,catalog::CAPS[i] as usize)).collect();
            let start=clock();
            let result=if probe==Probe::Forecast{
                forecast::time_to_max(c.start(),&plan,scenario).map(|r|r.actions)
            }else{forecast::upgrade_payback(c.start(),1,scenario).map(|r|r.actions)};
            let end=clock();
            let actions=result.unwrap_or(0);
            let ok=actions>0&&actions<=planner::task_bound(c,task);
            report.record(if probe==Probe::Forecast{Metric::SyntheticForecast}else{Metric::SyntheticPayback},
                start,end,ok,actions);
            ok
        }
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn wall_clock_zero_reverse_and_failure_are_distinct(){
        let mut r=Report::new();
        for (start,end,ok,actions) in [(5,5,true,3),(10,13,true,8),(20,19,true,100),(30,40,false,100)]{
            r.record(Metric::Strategy,start,end,ok,actions);
        }
        let v=r.sample(Metric::Strategy);
        assert_eq!((v.count,v.zero,v.reversed,v.unsuccessful,v.last_ms,v.max_ms,v.max_actions),(2,1,1,1,3,3,8));
        assert_eq!(v.mean(),Some(1.5));
        assert_eq!(r.sample(Metric::Payback).mean(),None);
        assert!(!r.sample(Metric::Payback).present());
        let s=r.render("test","host",true);
        assert!(s.contains("zero=1 reversed=1 unsuccessful=1 max_actions=8"));
        assert!(!s.contains("Payback cold"));
        r.record(Metric::Payback,10,20,false,0);
        assert!(r.render("test","host",true).contains("Payback cold: n=0 mean_ms=n/a last_ms=n/a max_ms=n/a"));
    }
    #[test]fn performance_export_uses_existing_host_version_allowlist(){
        let r=Report::new();
        let good="2026.12.03.0002-9337630";
        assert!(r.render("test",good,true).contains(good));
        for bad in ["C:\\Users\\private","123456789012345678","host\naccount: secret","2026.12.03.0002-9337630\nsecret"]{
            let report=r.render("test",bad,false);
            assert!(report.contains("host unrecognized"));
            assert!(!report.contains(bad));
        }
    }
    #[test]fn all_metrics_unique_and_task_cache_separate(){
        for (i,m) in Metric::ALL.into_iter().enumerate(){assert_eq!(m as usize,i);}
        assert_ne!(Metric::task(planner::Task::MaxForecast,false),Metric::task(planner::Task::MaxForecast,true));
        assert_eq!(Metric::task(planner::Task::Payback(3),true),Metric::PaybackCache);
        assert_eq!(Metric::task(planner::Task::Strategy(optimizer::Objective::Hits),false),Metric::Strategy);
        let mut v=Sample{count:u64::MAX,sum_ms:u64::MAX,zero:u64::MAX,..Sample::EMPTY};
        v.record(1,1,true,1);assert_eq!((v.count,v.sum_ms,v.zero),(u64::MAX,u64::MAX,u64::MAX));
    }
    #[test]fn isolated_probes_respect_existing_bounds_and_cache(){
        let clock=std::cell::Cell::new(0u64);
        let now=||{let t=clock.get();clock.set(t+1);t};
        let mut r=Report::new();
        for p in [Probe::Hour,Probe::Long,Probe::Forecast,Probe::Payback]{
            assert!(run_probe(p,now,&mut r));
        }
        for m in [Metric::SyntheticHour,Metric::SyntheticLong,Metric::SyntheticForecast,Metric::SyntheticPayback]{
            let v=r.sample(m);assert_eq!((v.count,v.last_ms,v.unsuccessful),(1,1,0));
            assert!(v.max_actions>0&&v.max_actions<=planner::INTERACTIVE_ACTION_LIMIT);
        }
        assert_eq!(r.sample(Metric::SyntheticCache).count,2);
        assert_eq!(r.sample(Metric::SyntheticCache).max_actions,0);
        assert!(!r.sample(Metric::Strategy).present());
    }
}
