//! Standalone synthetic native benchmark. Not linked into the WASM plugin.
#![allow(dead_code)]
#[path="src/core.rs"] mod core;
#[path="src/archive.rs"] mod archive;
#[path="src/board.rs"] mod board;
#[path="src/chart_text.rs"] mod chart_text;
#[path="src/economy.rs"] mod economy;
#[path="src/history.rs"] mod history;
#[path="src/journal.rs"] mod journal;
#[path="src/storage_codec.rs"] mod storage_codec;
use std::{hint::black_box,time::Instant};
const ACCOUNT:u64=42;
const EPOCH:u64=1_796_200_000_000;
const MESSAGE:u64=1_575_000_000_000_000_000;
fn measure<T>(name:&str,count:usize,mut f:impl FnMut()->T){
    for _ in 0..3{black_box(f());}
    let mut times=Vec::with_capacity(count);
    for _ in 0..count{let start=Instant::now();black_box(f());times.push(start.elapsed().as_secs_f64()*1000.0);}
    times.sort_by(f64::total_cmp);
    let p95=(count*95).div_ceil(100)-1;
    println!("{name:34} n={count:3} median={:.4} ms p95={:.4} ms",times[count/2],times[p95]);
}
fn main(){
    println!("Snowball Lab synthetic native benchmark; optimized rustc; not Phoenix/WASM");
    let mut board=board::Board::default();
    for i in 0..board::LIMIT as u64{
        let scores=std::array::from_fn(|j|200_000+i as u32*3-(j as u32)*5000+(i%17) as u32);
        assert_eq!(board.push(board::Snapshot{id:MESSAGE+i,time:EPOCH+i*5000,scores}),board::Change::Added);
    }
    let mut archive=archive::Archive::new(ACCOUNT);
    for i in 0..archive::LIMIT as u64{
        let stats=core::Stats{balls:10,capacity:20,coins:170,hits:122,misses:104,times_hit:5,collected:232,chance:74,cooldown:18,upgrades:[(5,10),(3,5),(6,10),(3,5)]};
        assert!(archive.push(archive::Record{segment:MESSAGE+i,message:MESSAGE+i,time:EPOCH+i*5000,stats,hits:0,misses:0,earned:0,matched:false}));
    }
    let mut journal=journal::Journal::new(ACCOUNT);
    for i in 0..journal::LIMIT as u64{
        let event=if i%16==0{journal::Event::Snapshot}else if i%3==0{journal::Event::Miss}else{journal::Event::Hit};
        assert!(journal.push(journal::Entry{message:MESSAGE+i,time:EPOCH+i*5000,segment:MESSAGE+i/16*16,event,balls:10,capacity:20,coins:170+i as u32*3,chance:if i<64{70}else{74}}));
    }
    let mut hist=history::History::new(ACCOUNT);
    for index in 0..4{
        for level in 1..=10u32{
            let (from,to)=if index==3{(30,26)}else{(20,24)};
            hist.quotes.push(history::Quote{index,level,from,to,cost:100+level,message:MESSAGE+u64::from(level),time:EPOCH});
        }
    }
    for i in 0..history::RANK_LIMIT as u64{
        assert!(hist.observe_rank(&board::Personal{rank:42,hits:100+i as u32},MESSAGE+i,EPOCH+i*5000));
    }
    assert_eq!((board.rows.len(),archive.records.len(),journal.entries.len(),hist.quotes.len(),hist.ranks.len()),(board::LIMIT,archive::LIMIT,journal::LIMIT,history::QUOTE_LIMIT,history::RANK_LIMIT));
    let bb=board.encode();let aa=archive.encode();let jj=journal.encode();let hh=hist.encode();
    assert_eq!(board::Board::decode(&bb).as_ref(),Some(&board));
    assert_eq!(archive::Archive::decode(&aa,ACCOUNT).as_ref(),Some(&archive));
    assert_eq!(journal::Journal::decode(&jj,ACCOUNT).as_ref(),Some(&journal));
    assert_eq!(history::History::decode(&hh,ACCOUNT).as_ref(),Some(&hist));
    println!("Encoded bytes: board={} archive={} journal={} history={}",bb.len(),aa.len(),jj.len(),hh.len());
    measure("board encode 2048",100,||black_box(&board).encode());
    measure("board decode 2048",100,||board::Board::decode(black_box(&bb)));
    measure(&format!("archive encode {}",archive::LIMIT),100,||black_box(&archive).encode());
    measure(&format!("archive decode {}",archive::LIMIT),100,||archive::Archive::decode(black_box(&aa),ACCOUNT));
    measure(&format!("journal encode {}",journal::LIMIT),100,||black_box(&journal).encode());
    measure(&format!("journal decode {}",journal::LIMIT),100,||journal::Journal::decode(black_box(&jj),ACCOUNT));
    measure("history encode 40+128",100,||black_box(&hist).encode());
    measure("history decode 40+128",100,||history::History::decode(black_box(&hh),ACCOUNT));
    measure("journal JSON export",100,||black_box(&journal).export_json());
    measure("journal CSV export",100,||black_box(&journal).export_csv());
    for size in [board::PlotSize::Compact,board::PlotSize::Wide]{
        let ranks=[0,1,2,4,9];let (lo,hi)=board::trend_range(&board.rows,&ranks);
        measure(&format!("five trend paths {size:?}"),50,||{
            let mut bytes=0;
            for rank in ranks{let points=board::trend_coords(black_box(&board.rows),rank,lo,hi,size);
                for y in 0..size.rows(){for x in 0..size.columns(){bytes+=board::tile_path(&points,size,x,y).len();}}
            }
            bytes
        });
        measure(&format!("five bounded trends {size:?}"),50,||{
            let mut bytes=0;
            for rank in ranks{let points=board::trend_coords(black_box(&board.rows),rank,lo,hi,size);
                bytes+=chart_text::bounded_svg_tiles(&points,size).iter().map(String::len).sum::<usize>();
            }
            bytes
        });
        measure(&format!("balance tiles {size:?}"),50,||{
            let p=black_box(&journal).balance_plot(size).unwrap();let mut bytes=0;
            for y in 0..size.rows(){for x in 0..size.columns(){bytes+=p.tile(x,y).len();}}bytes
        });
    }
    let input=economy::Input{current:[20,4,74,18],balls:10,coins:170,offers:vec![
        economy::Offer{index:0,value:23,cost:152},economy::Offer{index:1,value:5,cost:175},
        economy::Offer{index:2,value:78,cost:419},economy::Offer{index:3,value:14,cost:274}]};
    let timing=economy::Timing::DEFAULT;let mut changed=timing;changed.adjust(0,1);
    let mut cache=None;
    assert_eq!(economy::ModelCache::evaluate(&mut cache,&input,timing),economy::multi(&input,timing));
    assert_eq!(economy::ModelCache::evaluate(&mut cache,&input,changed),economy::multi(&input,changed));
    measure("simulation uncached",15,||economy::multi(black_box(&input),timing));
    economy::ModelCache::evaluate(&mut cache,&input,timing);
    measure("simulation same cache",100,||economy::ModelCache::evaluate(&mut cache,black_box(&input),timing));
    let mut alternate=false;
    measure("simulation one changed interval",15,||{alternate=!alternate;
        economy::ModelCache::evaluate(&mut cache,black_box(&input),if alternate{changed}else{timing})
    });
    println!("All fixtures synthetic; round-trip and simulation equality assertions passed.");
}
