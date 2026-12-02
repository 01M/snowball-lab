//! Bounded journal and cumulative totals of accepted incoming observations.
use crate::core::{Response,Tracker};
pub const LIMIT:usize=128;
const WIDTH:usize=9;
const TOTAL_WIDTH:usize=6;
const MAX_BYTES:usize=32_768;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Event{Snapshot,Collect(u32),Hit,Miss,CollectCooldown,ThrowCooldown,Empty,Purchase{index:u8,cost:u32}}
impl Event{
    pub fn from_response(r:&Response,command:&str)->Option<Self>{
        match (r,command){
            (Response::Stats(_),"stats")=>Some(Self::Snapshot),
            (Response::Collect{gained,..},"collect")=>Some(Self::Collect(*gained)),
            (Response::Throw{hit:true,..},"throw")=>Some(Self::Hit),
            (Response::Throw{hit:false,..},"throw")=>Some(Self::Miss),
            (Response::Cooldown,"collect")=>Some(Self::CollectCooldown),
            (Response::Cooldown,"throw")=>Some(Self::ThrowCooldown),
            (Response::Empty,"throw")=>Some(Self::Empty),
            _=>None,
        }
    }
    fn outcome(self)->&'static str{
        match self{
            Self::Snapshot=>"stats accepted",
            Self::Collect(_)|Self::Hit|Self::Miss|Self::Purchase{..}=>"event accepted",
            Self::CollectCooldown|Self::ThrowCooldown=>"cooldown; unchanged",
            Self::Empty=>"empty; unchanged",
        }
    }
    fn numbers(self)->(u64,u64){
        match self{
            Self::Snapshot=>(0,0),Self::Collect(n)=>(1,u64::from(n)),
            Self::Hit=>(2,0),Self::Miss=>(3,0),
            Self::CollectCooldown=>(4,0),Self::ThrowCooldown=>(5,0),Self::Empty=>(6,0),
            Self::Purchase{index,cost}=>(7+u64::from(index),u64::from(cost)),
        }
    }
    fn from_numbers(kind:u64,amount:u64)->Option<Self>{
        match (kind,amount){
            (0,0)=>Some(Self::Snapshot),(1,n) if n>0=>Some(Self::Collect(u32::try_from(n).ok()?)),
            (2,0)=>Some(Self::Hit),(3,0)=>Some(Self::Miss),(4,0)=>Some(Self::CollectCooldown),
            (5,0)=>Some(Self::ThrowCooldown),(6,0)=>Some(Self::Empty),
            (7..=10,n) if n>0=>Some(Self::Purchase{index:(kind-7) as u8,cost:u32::try_from(n).ok()?}),_=>None,
        }
    }
    // Only fixed ASCII literals and integers enter export serialization.
    // No raw message content or account/message/segment snowflakes.
    fn export_fields(self)->(&'static str,Option<&'static str>,u32,u32,u32){
        match self{
            Self::Snapshot=>("stats",None,0,0,0),
            Self::Collect(n)=>("collect",None,n,0,0),
            Self::Hit=>("hit",None,0,10,0),
            Self::Miss=>("miss",None,0,3,0),
            Self::CollectCooldown=>("collect_cooldown",None,0,0,0),
            Self::ThrowCooldown=>("throw_cooldown",None,0,0,0),
            Self::Empty=>("empty_inventory",None,0,0,0),
            Self::Purchase{index,cost}=>("purchase",["bigger_pockets","snow_shovel","aim_training","warm_mittens"].get(usize::from(index)).copied(),0,0,cost),
        }
    }
    pub fn label(self)->String{
        match self{
            Self::Snapshot=>"Stats".into(),Self::Collect(n)=>format!("Collect +{n}"),
            Self::Hit=>"Hit +10 coins".into(),Self::Miss=>"Miss +3 coins".into(),
            Self::CollectCooldown=>"Collect cooldown".into(),Self::ThrowCooldown=>"Throw cooldown".into(),
            Self::Empty=>"Empty inventory".into(),
            Self::Purchase{index,cost}=>format!("{} −{cost} coins",crate::core::NAMES.get(usize::from(index)).unwrap_or(&"Upgrade")),
        }
    }
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Entry{
    pub message:u64,pub time:u64,pub segment:u64,pub event:Event,
    pub balls:u32,pub capacity:u32,pub coins:u32,pub chance:u32,
}
impl Entry{
    fn valid(&self)->bool{
        self.message>=self.segment&&self.segment>0&&self.time>0&&self.capacity>0
        &&self.balls<=self.capacity&&self.chance<=100
        &&match self.event{Event::Collect(n)=>n>0&&n<=self.balls,Event::Empty=>self.balls==0,Event::Purchase{index,cost}=>index<4&&cost>0,_=>true}
    }
    pub fn accepted(t:&Tracker,event:Event,outcome:&str,message:u64,time:u64)->Option<Self>{
        if t.stale.is_some()||outcome!=event.outcome(){return None;}
        let s=t.state.as_ref()?;
        let e=Self{message,time,segment:t.segment,event,balls:s.balls,capacity:s.capacity,coins:s.coins,chance:s.chance};
        e.valid().then_some(e)
    }
}
/// Totals of retained accepted events only. Not a lifetime balance statement.
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct Summary{
    pub observations:usize,pub segments:usize,pub hits:u32,pub misses:u32,
    pub earned:u64,pub spent:u64,pub purchases:u32,pub collected:u64,
    pub chance_groups:Vec<(u32,u32,u32)>,
}
impl Summary{
    pub fn net(&self)->i128{i128::from(self.earned)-i128::from(self.spent)}
}
/// Cumulative journal observations, not the lifetime statistics of the game.
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct Totals{
    pub observations:u64,pub hits:u64,pub misses:u64,
    pub purchases:u64,pub spent:u64,pub collected:u64,
}
impl Totals{
    pub fn earned(&self)->u128{10*u128::from(self.hits)+3*u128::from(self.misses)}
    pub fn net(&self)->i128{self.earned() as i128-i128::from(self.spent)}
    fn with_event(mut self,event:Event)->Option<Self>{
        self.observations=self.observations.checked_add(1)?;
        match event{
            Event::Hit=>self.hits=self.hits.checked_add(1)?,
            Event::Miss=>self.misses=self.misses.checked_add(1)?,
            Event::Purchase{cost,..}=>{
                self.purchases=self.purchases.checked_add(1)?;
                self.spent=self.spent.checked_add(u64::from(cost))?;
            }
            Event::Collect(n)=>self.collected=self.collected.checked_add(u64::from(n))?,
            _=>{}
        }
        Some(self)
    }
    fn numbers(self)->[u64;TOTAL_WIDTH]{
        [self.observations,self.hits,self.misses,self.purchases,self.spent,self.collected]
    }
    fn from_numbers(v:&[u64])->Option<Self>{
        let &[observations,hits,misses,purchases,spent,collected]=v else{return None;};
        let out=Self{observations,hits,misses,purchases,spent,collected};
        out.valid().then_some(out)
    }
    fn valid(self)->bool{
        let Some(other)=self.observations.checked_sub(self.hits)
            .and_then(|n|n.checked_sub(self.misses)).and_then(|n|n.checked_sub(self.purchases)) else{return false;};
        self.spent>=self.purchases
            &&u128::from(self.spent)<=u128::from(self.purchases)*u128::from(u32::MAX)
            &&u128::from(self.collected)<=u128::from(other)*u128::from(u32::MAX)
    }
    fn without(self,retained:Self)->Option<Self>{
        let a=self.numbers();let b=retained.numbers();
        let mut prefix=[0;TOTAL_WIDTH];
        for i in 0..TOTAL_WIDTH{prefix[i]=a[i].checked_sub(b[i])?;}
        Self::from_numbers(&prefix)
    }
}
pub const BALANCE_TILES:u32=12;
/// Receipt-time plot of the newest nondecreasing clock suffix. Never connect
/// distinct observation segments; points and lines are display-only.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct BalancePlot{
    pub first:u64,pub last:u64,pub min:u32,pub max:u32,pub count:usize,
    pub runs:Vec<Vec<(u32,u32)>>,
}
impl BalancePlot{
    pub fn tile(&self,tile:u32)->String{
        let mut svg=String::new();
        if tile>=BALANCE_TILES{return svg;}
        let left=tile*24;let right=left+24;
        for run in &self.runs{
            svg.push_str(&format!(r#"<path d="{}" stroke="currentColor" stroke-width="1.5" fill="none"/>"#,crate::board::tile_path(run,tile)));
            for &(x,y) in run{
                if x>=left&&(x<right||(tile+1==BALANCE_TILES&&x==right)){
                    svg.push_str(&format!(r#"<circle cx="{}" cy="{y}" r="0.9" fill="currentColor"/>"#,x-left));
                }
            }
        }
        svg
    }
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Journal{pub account:u64,pub entries:Vec<Entry>,totals:Totals}
fn checksum(ns:&[u64])->u64{
    let mut h=0xcbf29ce484222325_u64;
    for n in ns{for b in n.to_le_bytes(){h=(h^u64::from(b)).wrapping_mul(0x100000001b3);}}h
}
impl Journal{
    pub fn new(account:u64)->Self{Self{account,entries:vec![],totals:Totals::default()}}
    pub fn cumulative(&self)->Totals{self.totals}
    pub fn summary(&self)->Summary{
        let mut out=Summary::default();let mut segment=None;
        let mut groups=std::collections::BTreeMap::<u32,(u32,u32)>::new();
        for e in &self.entries{
            out.observations+=1;
            if segment!=Some(e.segment){out.segments+=1;segment=Some(e.segment);}
            match e.event{
                Event::Hit=>{out.hits+=1;out.earned+=10;groups.entry(e.chance).or_default().0+=1;}
                Event::Miss=>{out.misses+=1;out.earned+=3;groups.entry(e.chance).or_default().1+=1;}
                Event::Collect(n)=>out.collected+=u64::from(n),
                Event::Purchase{cost,..}=>{out.purchases+=1;out.spent+=u64::from(cost);}
                _=>{}
            }
        }
        out.chance_groups=groups.into_iter().map(|(chance,(hits,misses))|(chance,hits,misses)).collect();
        out
    }
    pub fn balance_plot(&self)->Option<BalancePlot>{
        let start=self.entries.windows(2).rposition(|w|w[1].time<w[0].time).map_or(0,|i|i+1);
        let rows=&self.entries[start..];
        let first=rows.first()?.time;let last=rows.last()?.time;
        let duration=last.checked_sub(first)?;
        if duration==0{return None;}
        let min=rows.iter().map(|e|e.coins).min()?;
        let max=rows.iter().map(|e|e.coins).max()?;
        let span=u64::from(max-min);
        let mut runs:Vec<Vec<(u32,u32)>>=vec![];let mut previous=None;
        for e in rows{
            if previous!=Some(e.segment){runs.push(vec![]);previous=Some(e.segment);}
            let x=(u128::from(e.time-first)*u128::from(BALANCE_TILES*24)/u128::from(duration)) as u32;
            let y=if span==0{12}else{21-((u64::from(e.coins-min)*18+span/2)/span) as u32};
            let run=runs.last_mut().expect("segment started");
            if run.last()!=Some(&(x,y)){run.push((x,y));}
        }
        Some(BalancePlot{first,last,min,max,count:rows.len(),runs})
    }
    pub fn push(&mut self,e:Entry)->bool{
        if self.account==0||!e.valid()||self.entries.last().is_some_and(|p|e.message<=p.message||e.segment<p.segment){return false;}
        // Update counters only once, after validation; reject overflow before any mutation.
        let Some(totals)=self.totals.with_event(e.event) else{return false;};
        if self.entries.len()>=LIMIT{self.entries.remove(0);}
        self.entries.push(e);self.totals=totals;true
    }
    // Segment numbers are ordinal within this export, not stable IDs.
    fn export_rows(&self)->impl Iterator<Item=(u32,&Entry)>+'_{
        let mut previous=None;
        let mut ordinal=0u32;
        self.entries.iter().map(move |e|{
            if previous!=Some(e.segment){ordinal+=1;previous=Some(e.segment);}
            (ordinal,e)
        })
    }
    /// Export the retained journal, not the internal persistence format.
    pub fn export_json(&self)->String{
        use std::fmt::Write as _;
        let mut out=format!(r#"{{"schema_version":1,"scope":"retained_journal","retained_limit":{LIMIT},"events":["#);
        for (i,(segment,e)) in self.export_rows().enumerate(){
            if i>0{out.push(',');}
            let (event,upgrade,collected,earned,spent)=e.event.export_fields();
            let upgrade=upgrade.map_or_else(||"null".to_owned(),|v|format!("\"{v}\""));
            let _=write!(out,r#"{{"receipt_ms":{},"segment":{},"event":"{}","upgrade":{},"collected":{},"earned":{},"spent":{},"balls":{},"capacity":{},"coins":{},"listed_chance_pct":{}}}"#,
                e.time,segment,event,upgrade,collected,earned,spent,e.balls,e.capacity,e.coins,e.chance);
        }
        out.push_str("]}");out
    }
    /// CSV uses comma separators, CRLF and a header. Strings are fixed safe tokens.
    pub fn export_csv(&self)->String{
        use std::fmt::Write as _;
        let mut out="schema_version,receipt_ms,segment,event,upgrade,collected,earned,spent,balls,capacity,coins,listed_chance_pct\r\n".to_owned();
        for (segment,e) in self.export_rows(){
            let (event,upgrade,collected,earned,spent)=e.event.export_fields();
            let _=write!(out,"1,{},{},{},{},{},{},{},{},{},{},{}\r\n",
                e.time,segment,event,upgrade.unwrap_or(""),collected,earned,spent,e.balls,e.capacity,e.coins,e.chance);
        }
        out
    }
    pub fn encode(&self)->String{
        let mut v=vec![3,self.account,self.entries.len() as u64];
        v.extend(self.totals.numbers());
        for e in &self.entries{
            let (kind,amount)=e.event.numbers();
            v.extend([e.message,e.time,e.segment,kind,amount,u64::from(e.balls),u64::from(e.capacity),u64::from(e.coins),u64::from(e.chance)]);
        }
        let h=checksum(&v);v.push(h);
        format!("[{}]",v.iter().map(u64::to_string).collect::<Vec<_>>().join(","))
    }
    pub fn decode(raw:&str,account:u64)->Option<Self>{
        if raw.len()>MAX_BYTES||account==0{return None;}
        let mut v=vec![];
        for token in raw.trim().strip_prefix('[')?.strip_suffix(']')?.split(','){
            if v.len()>=4+TOTAL_WIDTH+WIDTH*LIMIT{return None;}
            let t=token.trim();if t.is_empty()||!t.bytes().all(|b|b.is_ascii_digit()){return None;}
            v.push(t.parse::<u64>().ok()?);
        }
        let h=v.pop()?;if v.len()<3||!matches!(v[0],1|2|3)||v[1]!=account||checksum(&v)!=h{return None;}
        let n=usize::try_from(v[2]).ok()?;
        let header=if v[0]==3{3+TOTAL_WIDTH}else{3};
        if n>LIMIT||v.len()!=header+WIDTH*n{return None;}
        let mut j=Self::new(account);
        // Rebuild only retained contributions. Legacy versions have no older totals.
        for x in v[header..].chunks_exact(WIDTH){
            if v[0]==1&&x[3]>6{return None;}
            let e=Entry{message:x[0],time:x[1],segment:x[2],event:Event::from_numbers(x[3],x[4])?,
                balls:u32::try_from(x[5]).ok()?,capacity:u32::try_from(x[6]).ok()?,coins:u32::try_from(x[7]).ok()?,chance:u32::try_from(x[8]).ok()?};
            if !j.push(e){return None;}
        }
        if v[0]==3{
            let totals=Totals::from_numbers(&v[3..header])?;
            let prefix=totals.without(j.totals)?;
            // Eviction is possible only once the retained window has filled.
            if prefix.observations>0&&n!=LIMIT{return None;}
            j.totals=totals;
        }
        Some(j)
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use crate::core::Stats;
    fn stats()->Stats{Stats{balls:18,capacity:20,coins:486,hits:74,misses:72,times_hit:2,collected:161,chance:54,cooldown:30,upgrades:[(5,10),(3,5),(1,10),(0,5)]}}
    fn apply(t:&mut Tracker,j:&mut Journal,id:u64,command:&str,r:Response)->bool{
        let event=Event::from_response(&r,command);
        let outcome=t.apply(id,id,r);
        event.and_then(|e|Entry::accepted(t,e,outcome,id,id*1000)).is_some_and(|e|j.push(e))
    }
    #[test]fn replay_observed_arithmetic(){
        let mut t=Tracker::default();let mut j=Journal::new(42);
        assert!(apply(&mut t,&mut j,1,"stats",Response::Stats(stats())));
        assert!(apply(&mut t,&mut j,2,"throw",Response::Throw{hit:true,reward:10,left:17}));
        assert!(apply(&mut t,&mut j,3,"throw",Response::Throw{hit:true,reward:10,left:16}));
        assert!(apply(&mut t,&mut j,4,"collect",Response::Collect{gained:4,left:20,capacity:20}));
        let s=t.state.as_ref().unwrap();
        assert_eq!((s.balls,s.coins,s.hits,s.collected),(20,506,76,165));
        assert_eq!(j.entries.len(),4);assert_eq!(j.entries[3].event,Event::Collect(4));
        assert_eq!(Journal::decode(&j.encode(),42),Some(j));
    }
    #[test]fn duplicates_and_rejections_not_recorded_as_success(){
        let mut t=Tracker::default();let mut j=Journal::new(42);
        assert!(apply(&mut t,&mut j,1,"stats",Response::Stats(stats())));
        let r=Response::Throw{hit:false,reward:3,left:17};
        assert!(apply(&mut t,&mut j,2,"throw",r.clone()));
        assert!(!apply(&mut t,&mut j,2,"throw",r));
        assert!(apply(&mut t,&mut j,3,"throw",Response::Cooldown));
        assert!(apply(&mut t,&mut j,4,"collect",Response::Cooldown));
        assert!(!apply(&mut t,&mut j,5,"throw",Response::Throw{hit:true,reward:99,left:16}));
        assert!(!apply(&mut t,&mut j,6,"collect",Response::Collect{gained:1,left:18,capacity:20}));
        assert_eq!(j.entries.len(),4);assert_eq!(j.entries[2].event,Event::ThrowCooldown);
        assert_eq!(j.entries[3].event,Event::CollectCooldown);assert_eq!(j.entries[3].coins,489);
    }
    #[test]fn bounded_and_ordered(){
        let mut j=Journal::new(42);
        for message in 1..=200{assert!(j.push(Entry{message,time:message,segment:1,event:Event::Snapshot,balls:0,capacity:5,coins:0,chance:50}));}
        assert_eq!(j.entries.len(),LIMIT);assert_eq!(j.entries[0].message,73);
        assert!(!j.push(j.entries[0].clone()));
        assert_eq!(Journal::decode(&j.encode(),42),Some(j));
    }
    #[test]fn purchase_archive_and_legacy(){
        let mut j=Journal::new(42);
        assert!(j.push(Entry{message:1,time:1000,segment:1,event:Event::Snapshot,balls:18,capacity:20,coins:506,chance:54}));
        let legacy=[1,42,1,1,1000,1,0,0,18,20,506,54];
        let raw=format!("[{},{}]",legacy.iter().map(u64::to_string).collect::<Vec<_>>().join(","),checksum(&legacy));
        assert_eq!(Journal::decode(&raw,42),Some(j.clone()));
        assert!(j.push(Entry{message:2,time:2000,segment:1,event:Event::Purchase{index:3,cost:40},balls:18,capacity:20,coins:466,chance:54}));
        assert_eq!(Journal::decode(&j.encode(),42),Some(j.clone()));
        assert_eq!(j.entries[1].event.label(),"Warm Mittens −40 coins");
        let mut bad=j.entries[1].clone();bad.message=3;bad.event=Event::Purchase{index:4,cost:40};assert!(!j.push(bad));
    }
    #[test]fn retained_summary_after_segment_reset(){
        let mut j=Journal::new(42);
        for (message,time,segment,event,coins,chance) in [
            (1,1000,1,Event::Snapshot,410,66),
            (2,2000,1,Event::Purchase{index:2,cost:164},246,70),
            (3,3000,3,Event::Snapshot,246,70),
            (4,4000,3,Event::Hit,256,70),
            (5,5000,3,Event::Miss,259,70),
        ]{assert!(j.push(Entry{message,time,segment,event,balls:18,capacity:20,coins,chance}));}
        let s=j.summary();assert_eq!((s.observations,s.segments,s.hits,s.misses,s.earned,s.spent,s.net()),(5,2,1,1,13,164,-151));
        assert_eq!(s.chance_groups,vec![(70,1,1)]);
        assert_eq!(Journal::decode(&j.encode(),42).unwrap().summary(),s);
        assert_eq!(j.balance_plot().unwrap().runs.len(),2);
    }
    #[test]fn balance_plot_breaks_and_clock_rollback(){
        let mut j=Journal::new(42);
        for (message,time,segment,coins) in [(1,1000,1,100),(2,2000,1,200),(3,3000,3,250),(4,500,3,300),(5,1000,3,350),(6,1500,6,350)]{
            assert!(j.push(Entry{message,time,segment,event:Event::Snapshot,balls:0,capacity:5,coins,chance:50}));
        }
        let p=j.balance_plot().unwrap();
        assert_eq!((p.first,p.last,p.min,p.max,p.count),(500,1500,300,350,3));
        assert_eq!(p.runs,vec![vec![(0,21),(144,3)],vec![(288,3)]]);
        assert!(p.tile(11).contains("circle"));assert!(p.tile(BALANCE_TILES).is_empty());
        assert_eq!(j.summary().observations,6);
        let empty=Journal::new(42);assert!(empty.balance_plot().is_none());assert_eq!(empty.summary(),Summary::default());
    }
    #[test]fn export_exact_purchase_and_reset(){
        let mut j=Journal::new(999_999_999_999_999_991);
        let id=777_777_777_777_777_771;
        for (i,(event,coins,chance)) in [
            (Event::Snapshot,410,66),(Event::Purchase{index:2,cost:164},246,70),
            (Event::Snapshot,246,70),
        ].into_iter().enumerate(){
            let message=id+i as u64;
            assert!(j.push(Entry{message,time:1000+1000*i as u64,segment:if i<2{id}else{message},event,balls:20,capacity:20,coins,chance}));
        }
        let json=j.export_json();
        assert_eq!(json,concat!(
            r#"{"schema_version":1,"scope":"retained_journal","retained_limit":128,"events":["#,
            r#"{"receipt_ms":1000,"segment":1,"event":"stats","upgrade":null,"collected":0,"earned":0,"spent":0,"balls":20,"capacity":20,"coins":410,"listed_chance_pct":66},"#,
            r#"{"receipt_ms":2000,"segment":1,"event":"purchase","upgrade":"aim_training","collected":0,"earned":0,"spent":164,"balls":20,"capacity":20,"coins":246,"listed_chance_pct":70},"#,
            r#"{"receipt_ms":3000,"segment":2,"event":"stats","upgrade":null,"collected":0,"earned":0,"spent":0,"balls":20,"capacity":20,"coins":246,"listed_chance_pct":70}]}"#
        ));
        let csv=j.export_csv();
        assert_eq!(csv,concat!("schema_version,receipt_ms,segment,event,upgrade,collected,earned,spent,balls,capacity,coins,listed_chance_pct\r\n",
            "1,1000,1,stats,,0,0,0,20,20,410,66\r\n",
            "1,2000,1,purchase,aim_training,0,0,164,20,20,246,70\r\n",
            "1,3000,2,stats,,0,0,0,20,20,246,70\r\n"));
        for out in [&json,&csv]{assert!(!out.contains(&j.account.to_string()));assert!(!out.contains(&id.to_string()));}
        assert_eq!(Journal::decode(&j.encode(),j.account).unwrap().export_json(),json);
    }
    #[test]fn export_event_fields_match_observed_accounting(){
        let cases=[
            (Event::Snapshot,("stats",None,0,0,0)),
            (Event::Collect(4),("collect",None,4,0,0)),
            (Event::Hit,("hit",None,0,10,0)),
            (Event::Miss,("miss",None,0,3,0)),
            (Event::CollectCooldown,("collect_cooldown",None,0,0,0)),
            (Event::ThrowCooldown,("throw_cooldown",None,0,0,0)),
            (Event::Empty,("empty_inventory",None,0,0,0)),
            (Event::Purchase{index:0,cost:20},("purchase",Some("bigger_pockets"),0,0,20)),
            (Event::Purchase{index:1,cost:30},("purchase",Some("snow_shovel"),0,0,30)),
            (Event::Purchase{index:2,cost:25},("purchase",Some("aim_training"),0,0,25)),
            (Event::Purchase{index:3,cost:40},("purchase",Some("warm_mittens"),0,0,40)),
        ];
        for (event,expected) in cases{assert_eq!(event.export_fields(),expected);}
    }
    #[test]fn export_empty_bounded_and_preserves_receipt_order(){
        let mut j=Journal::new(42);
        assert_eq!(j.export_json(),r#"{"schema_version":1,"scope":"retained_journal","retained_limit":128,"events":[]}"#);
        assert_eq!(j.export_csv().lines().count(),1);
        for message in 1..=200{
            assert!(j.push(Entry{message,time:201-message,segment:message,event:Event::Snapshot,balls:0,capacity:5,coins:0,chance:50}));
        }
        let rows:Vec<_>=j.export_rows().collect();
        assert_eq!(rows.len(),LIMIT);
        assert_eq!((rows[0].0,rows[0].1.time),(1,128));
        assert_eq!((rows[LIMIT-1].0,rows[LIMIT-1].1.time),(128,1));
        assert_eq!(j.export_csv().lines().count(),LIMIT+1);
        assert!(j.export_csv().lines().all(|l|l.split(',').count()==12));
        assert!(j.export_json().len()<MAX_BYTES);
    }
    fn entry(message:u64,event:Event)->Entry{
        Entry{message,time:message,segment:1,event,balls:20,capacity:20,coins:100,chance:54}
    }
    fn rechecksum(mut v:Vec<u64>)->String{
        let h=checksum(&v);v.push(h);
        format!("[{}]",v.iter().map(u64::to_string).collect::<Vec<_>>().join(","))
    }
    fn encoded_numbers(j:&Journal)->Vec<u64>{
        let raw=j.encode();
        let mut v:Vec<u64>=raw.trim_matches(['[',']']).split(',').map(|s|s.parse().unwrap()).collect();
        v.pop();v
    }
    #[test]fn cumulative_survives_eviction_and_reload(){
        let mut j=Journal::new(42);
        for id in 1..=200{
            let event=match id%5{
                0=>Event::Hit,1=>Event::Miss,2=>Event::Collect(4),
                3=>Event::Purchase{index:2,cost:164},_=>Event::Snapshot,
            };
            assert!(j.push(entry(id,event)));
        }
        let t=j.cumulative();
        assert_eq!((t.observations,t.hits,t.misses,t.purchases,t.earned(),t.spent,t.collected,t.net()),
            (200,40,40,40,520,6560,160,-6040));
        assert_eq!(j.summary().observations,128);
        let mut restored=Journal::decode(&j.encode(),42).unwrap();
        assert_eq!(restored,j);
        assert!(restored.push(entry(201,Event::Hit)));
        assert_eq!(restored.cumulative().earned(),530);
        assert_eq!(restored.cumulative().observations,201);
        assert_eq!(restored.entries.len(),LIMIT);
    }
    #[test]fn cumulative_legacy_v1_v2_migration_counts_once(){
        let a=[1,42,1,1,1000,1,2,0,18,20,506,54];
        let b=[2,42,2,1,1000,1,2,0,18,20,506,54,2,2000,1,9,164,18,20,342,54];
        let j=Journal::decode(&rechecksum(a.to_vec()),42).unwrap();
        assert_eq!((j.cumulative().observations,j.cumulative().earned()),(1,10));
        let j=Journal::decode(&rechecksum(b.to_vec()),42).unwrap();
        let t=j.cumulative();
        assert_eq!((t.observations,t.earned(),t.spent,t.net()),(2,10,164,-154));
        let j2=Journal::decode(&j.encode(),42).unwrap();assert_eq!(j2,j);
        assert_eq!(j2.export_json(),j.export_json());
    }
    #[test]fn cumulative_ignores_duplicate_invalid_and_snapshot_deltas(){
        let mut j=Journal::new(42);
        assert!(j.push(entry(1,Event::Hit)));
        let before=j.clone();
        assert!(!j.push(entry(1,Event::Hit)));
        assert!(!j.push(entry(2,Event::Collect(21))));
        assert_eq!(j,before);
        let mut e=entry(3,Event::Snapshot);e.segment=3;e.coins=9999;
        assert!(j.push(e));assert!(j.push(Entry{segment:3,..entry(4,Event::CollectCooldown)}));
        assert_eq!((j.cumulative().observations,j.cumulative().earned(),j.cumulative().spent),(3,10,0));
    }
    #[test]fn cumulative_rejects_inconsistent_checksummed_totals(){
        let mut j=Journal::new(42);assert!(j.push(entry(1,Event::Hit)));
        let original=encoded_numbers(&j);
        for (index,value) in [(3,0),(3,2),(4,0),(5,1),(6,1),(7,1),(8,1)]{
            let mut v=original.clone();v[index]=value;
            assert!(Journal::decode(&rechecksum(v),42).is_none());
        }
        // A full window allows a prefix, but it must itself be arithmetically possible.
        for id in 2..=128{assert!(j.push(entry(id,Event::Snapshot)));}
        let mut v=encoded_numbers(&j);v[3]=129;v[4]=3;
        assert!(Journal::decode(&rechecksum(v),42).is_none());
    }
    #[test]fn cumulative_overflow_rejects_without_mutation(){
        let mut j=Journal::new(42);
        for id in 1..=128{assert!(j.push(entry(id,Event::Snapshot)));}
        let mut v=encoded_numbers(&j);v[3]=u64::MAX;
        let mut restored=Journal::decode(&rechecksum(v),42).unwrap();
        let before=restored.clone();
        assert!(!restored.push(entry(129,Event::Hit)));assert_eq!(restored,before);
        let huge=Totals{observations:u64::MAX,hits:u64::MAX,..Totals::default()};
        assert!(huge.valid());assert_eq!(huge.earned(),10*u128::from(u64::MAX));
    }
    #[test]fn invalid_storage_and_account(){
        let j=Journal::new(42);let raw=j.encode();
        assert!(Journal::decode(&raw,43).is_none());
        assert!(Journal::decode(&raw.replacen("[3,","[4,",1),42).is_none());
        assert!(Journal::decode(&" ".repeat(MAX_BYTES+1),42).is_none());
        assert!(Event::from_numbers(2,1).is_none());
        assert!(Event::from_numbers(1,0).is_none());
        assert!(Journal::decode(&raw.replacen(",42,",",43,",1),43).is_none());
    }
}
