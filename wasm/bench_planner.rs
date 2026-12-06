//! Synthetic optimized native timing; never linked into the plugin.
#![allow(dead_code)]
#[path="src/core.rs"] mod core;
#[path="src/board.rs"] mod board;
#[path="src/economy.rs"] mod economy;
#[path="src/catalog.rs"] mod catalog;
#[path="src/history.rs"] mod history;
#[path="src/storage_codec.rs"] mod storage_codec;
#[path="src/progression.rs"] mod progression;
#[path="src/optimizer.rs"] mod optimizer;
#[path="src/forecast.rs"] mod forecast;
#[path="src/planner.rs"] mod planner;
use std::{hint::black_box,time::Instant};
use planner::{Context,Scope,Settings,Workspace,Task,RunStatus};
use optimizer::Objective;

fn context(levels:[u32;4],balls:u32,coins:u32,interval:u32,horizon_step:i32)->Context {
    let mut t=core::Tracker::default();
    let effects:[u32;4]=std::array::from_fn(|i|catalog::reference_effect(i,levels[i]).unwrap());
    let stats=core::Stats{balls,capacity:effects[0],coins,hits:0,misses:0,times_hit:0,
        collected:0,chance:effects[2],cooldown:effects[3],
        upgrades:std::array::from_fn(|i|(levels[i],catalog::CAPS[i]))};
    t.apply(1,1,core::Response::Stats(stats));
    let mut s=Settings::DEFAULT;s.adjust_interval(interval as i32-5);s.adjust_horizon(horizon_step);
    Context::from_observed(Scope{account:42,epoch:1},&t.view(),None,&[],s).unwrap()
}
fn measure(c:Context,task:Task) {
    let mut times=[0f64;3];let mut expected=None;
    for ms in &mut times {
        let mut w=Workspace::new();
        if task==Task::MaxForecast {
            w.calculate(c,Task::Strategy(Objective::FastestMax)).unwrap();
        }
        let t=Instant::now();
        let status=black_box(w.calculate(black_box(c),black_box(task)).unwrap());
        *ms=t.elapsed().as_secs_f64()*1000.0;
        let RunStatus::Computed{actions}=status else {panic!("cold request was not computed");};
        assert!(expected.is_none_or(|e|e==actions));expected=Some(actions);
        assert!(actions<=planner::task_bound(c,task));
        assert_eq!(w.calculate(c,task),Ok(RunStatus::Reused));
        let t=Instant::now();
        for _ in 0..1000 {
            assert_eq!(black_box(w.calculate(black_box(c),task)),Ok(RunStatus::Reused));
        }
        println!("planner cached 1000 requests: {:.4} ms",t.elapsed().as_secs_f64()*1000.0);
    }
    times.sort_by(f64::total_cmp);
    if let Task::Strategy(_)=task{
        let p=planner::strategy_profile(c).expect("valid interactive profile");
        println!("planner profile width={} training={} reduced={} bound={}",p.beam_width,p.training_samples,p.reduced,p.action_bound);
    }
    println!("planner {:?} levels={:?} interval={} horizon={} policy={:?} actions={} median_ms={:.4} max_ms={:.4}",
        task,c.start().levels(),c.settings().interval(),c.settings().horizon(),c.settings().collect_policy(),
        expected.unwrap(),times[1],times[2]);
}
fn main() {
    println!("Snowball Lab planner: three optimized native cold runs per case; not WASM/Phoenix.");
    for (levels,balls,coins,interval,step) in [
        ([0,0,0,0],0,0,5,-2),
        ([0,0,0,0],0,0,5,0),
        ([0,0,0,0],0,0,3,3),
        ([0,0,0,0],0,0,5,3),
        ([0,0,0,0],0,0,60,3),
        ([5,5,9,3],18,6301,5,0),
        ([9,4,9,4],10,0,3,3),
        (catalog::CAPS,35,1784,3,3),
    ] {
        let c=context(levels,balls,coins,interval,step);
        for o in [Objective::Hits,Objective::Coins,Objective::FastestMax] {
            measure(c,Task::Strategy(o));
        }
        measure(c,Task::MaxForecast);
        if levels[1]<catalog::CAPS[1] { measure(c,Task::Payback(1)); }
    }
    let mut t=core::Tracker::default();
    t.apply(1,1,core::Response::Stats(core::Stats{balls:0,capacity:5,coins:0,hits:0,misses:0,
        times_hit:0,collected:0,chance:50,cooldown:30,
        upgrades:std::array::from_fn(|i|(0,catalog::CAPS[i]))}));
    let mut s=Settings::DEFAULT;s.adjust_interval(-2);s.adjust_horizon(3);
    s.set_collect_policy(progression::CollectPolicy::FullYield);
    let c=Context::from_observed(Scope{account:42,epoch:1},&t.view(),None,&[],s).unwrap();
    for o in [Objective::Hits,Objective::Coins,Objective::FastestMax] {measure(c,Task::Strategy(o));}
    measure(c,Task::MaxForecast);measure(c,Task::Payback(1));
}
