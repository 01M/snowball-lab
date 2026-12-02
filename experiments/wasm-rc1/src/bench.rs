//! Native Rust microbenchmark. Not a WASM/Phoenix timing measurement.
mod core;
mod archive;
mod board;
mod economy;
use core::{Tracker,Response,Stats,parse_content};
use economy::{Input,Offer,multi};
use std::hint::black_box;
use std::time::Instant;

fn stats()->Stats{Stats{balls:0,capacity:5,coins:0,hits:0,misses:0,times_hit:0,collected:0,chance:50,cooldown:30,upgrades:[(0,10),(0,5),(0,10),(0,5)]}}
fn filled()->Tracker{let mut t=Tracker::default();t.apply(1,1,Response::Stats(stats()));for id in 2..=4096{t.apply(id,id,Response::Shop);}assert_eq!(t.seen_len(),4096);t}
fn measure<F:FnMut()>(name:&str,n:usize,mut f:F){
    for _ in 0..5{f();}
    let mut samples=Vec::with_capacity(n);
    for _ in 0..n{let t=Instant::now();f();samples.push(t.elapsed().as_nanos());}
    samples.sort_unstable();
    let q=|p:usize|samples[(n*p).div_ceil(100)-1];
    let mean=samples.iter().sum::<u128>() as f64/n as f64;
    println!("{name}: n={n} mean_ns={mean:.1} p50_ns={} p95_ns={} p99_ns={}",q(50),q(95),q(99));
}
fn main(){
    let t=filled();
    measure("full_tracker_clone_4096",1000,||{black_box(Tracker::clone(black_box(&t)));});
    measure("presentation_view_4096",1000,||{black_box(black_box(&t).view());});
    let bodies=[
        ("collect","❄️ You scooped up 1 snowball! You now have **1/5**."),
        ("throw","# 🎯 HIT!\n-# +10 🪙 coins · 0 snowballs left"),
        ("collect","❄️ You scooped up 1 snowball! You now have **1/5**."),
        ("throw","# 💨 Miss...\n-# +3 🪙 coins · 0 snowballs left")];
    measure("core_parse_apply_2000_events",100,||{
        let mut t=Tracker::default();t.apply(1,1,Response::Stats(stats()));
        for i in 0..2000{let (c,b)=bodies[i%4];let id=i as u64+2;assert_eq!(t.apply(id,id,parse_content(c,b)),"event accepted");}
        let s=t.state.as_ref().unwrap();
        assert_eq!((s.balls,s.coins,s.hits,s.misses,s.collected),(0,6500,500,500,1000));black_box(t);
    });
    let i=Input{current:[20,4,54,30],balls:8,coins:216,offers:vec![Offer{index:0,value:23,cost:152},Offer{index:1,value:5,cost:175},Offer{index:2,value:58,cost:40},Offer{index:3,value:26,cost:40}]};
    let r=multi(&i);assert_eq!(r.each_ref().map(|x|x.result.hits),[25647,13331,8903]);
    assert_eq!(r.each_ref().map(|x|x.result.coins),[300376,173701,119665]);
    measure("offline_model_65_sequences",40,||{black_box(multi(black_box(&i)));});
    println!("PASS native Rust fixtures; timings exclude gateway, host storage and rendering");
}
