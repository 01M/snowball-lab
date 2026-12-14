//! Bounded journal and cumulative totals of accepted incoming observations.
use crate::core::{Outcome,Response,Tracker};
pub const LIMIT:usize=1024;
const V3_LIMIT:usize=128;
const V3_MAX_BYTES:usize=32_768;
pub const SCHEMA:u64=4;
const WIDTH:usize=9;
const TOTAL_WIDTH:usize=6;
// 114 bytes/row is a conservative legal decimal-field bound, plus header/checksum.
const MAX_BYTES:usize=128*1024;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Event{Snapshot,Collect(u32),Hit,Miss,CollectCooldown,ThrowCooldown,Empty,Purchase{index:u8,cost:u32}}
/// Presentation-only filters: include unsuccessful attempts in Throws/Collects.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum EventFilter{All,Throws,Collects,Purchases,Stats}
impl EventFilter{
    pub fn matches(self,event:Event)->bool{
        match self{
            Self::All=>true,
            Self::Throws=>matches!(event,Event::Hit|Event::Miss|Event::ThrowCooldown|Event::Empty),
            Self::Collects=>matches!(event,Event::Collect(_)|Event::CollectCooldown),
            Self::Purchases=>matches!(event,Event::Purchase{..}),
            Self::Stats=>event==Event::Snapshot,
        }
    }
}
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
    fn outcome(self)->Outcome{
        match self{
            Self::Snapshot=>Outcome::StatsAccepted,
            Self::Collect(_)|Self::Hit|Self::Miss|Self::Purchase{..}=>Outcome::EventAccepted,
            Self::CollectCooldown|Self::ThrowCooldown=>Outcome::Cooldown,
            Self::Empty=>Outcome::Empty,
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
    pub fn accepted(t:&Tracker,event:Event,outcome:Outcome,message:u64,time:u64)->Option<Self>{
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
use crate::board::{PlotSize,tile_path};
/// Receipt-time plot of the newest nondecreasing clock suffix. Never connect
/// distinct observation segments; points and lines are display-only.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum BalanceWindow{All,Minutes15,Hour1,Current(u64)}
/// Two explicit x-axis meanings over exactly the same retained scope.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum BalanceAxis{Time,Observations}
impl BalanceWindow{
    /// Time windows end at the last retained receipt, not the wall clock.
    /// Filter the latest monotonic suffix before applying time/segment scope.
    fn rows(self,entries:&[Entry])->&[Entry]{
        let start=entries.windows(2).rposition(|w|w[1].time<w[0].time).map_or(0,|i|i+1);
        let rows=&entries[start..];
        let Some(last)=rows.last()else{return rows;};
        match self{
            Self::All=>rows,
            Self::Minutes15|Self::Hour1=>{
                let duration=if self==Self::Minutes15{900_000}else{3_600_000};
                let cutoff=last.time.saturating_sub(duration);
                &rows[rows.partition_point(|e|e.time<cutoff)..]
            }
            Self::Current(segment)=>{
                if segment==0||last.segment!=segment{return &rows[rows.len()..];}
                &rows[rows.partition_point(|e|e.segment<segment)..]
            }
        }
    }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum BalanceCoverage{Empty,SameReceiptTime,Plot}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct BalancePlot{
    pub first:u64,pub last:u64,pub min:u32,pub max:u32,pub count:usize,
    pub runs:Vec<Vec<(u32,u32)>>,
    pub size:PlotSize,
}
impl BalancePlot{
    /// Number of observation segments represented in the plotted clock range,
    /// not the whole retained journal.
    pub fn segment_count(&self)->usize{self.runs.len()}
    pub fn tile(&self,col:u32,row:u32)->String{
        use std::fmt::Write as _;
        let mut svg=String::new();
        if col>=self.size.columns()||row>=self.size.rows(){return svg;}
        let left=col*24;let top=row*24;
        for run in &self.runs{
            let path=tile_path(run,self.size,col,row);
            if !path.is_empty(){let _=write!(svg,r#"<path d="{path}" stroke="currentColor" stroke-width="2" stroke-linecap="round" fill="none"/>"#);}
            for (i,&(x,y)) in run.iter().enumerate(){
                // Larger boundary markers distinguish actual segment ends,
                // including a one-point segment. Interior observations stay small.
                let radius=if i==0||i+1==run.len(){2}else{1};
                // Include overlapping marker edges on both sides of tile seams.
                if x.saturating_add(radius)>=left&&x<=left+24+radius&&y.saturating_add(radius)>=top&&y<=top+24+radius{
                    let cx=i64::from(x)-i64::from(left);let cy=i64::from(y)-i64::from(top);
                    let _=write!(svg,r#"<circle cx="{cx}" cy="{cy}" r="{radius}" fill="currentColor"/>"#);
                }
            }
        }
        svg
    }
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Journal{pub account:u64,pub entries:Vec<Entry>,totals:Totals}
use crate::storage_codec::{checksum,encode_numbers,decode_numbers};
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
    pub fn balance_plot(&self,size:PlotSize)->Option<BalancePlot>{
        self.balance_plot_window(size,BalanceWindow::All)
    }
    pub fn balance_coverage(&self,window:BalanceWindow)->BalanceCoverage{
        let rows=window.rows(&self.entries);
        match (rows.first(),rows.last()){
            (Some(first),Some(last)) if first.time!=last.time=>BalanceCoverage::Plot,
            (Some(_),Some(_))=>BalanceCoverage::SameReceiptTime,
            _=>BalanceCoverage::Empty,
        }
    }
    pub fn balance_plot_window(&self,size:PlotSize,window:BalanceWindow)->Option<BalancePlot>{
        self.balance_plot_axis(size,window,BalanceAxis::Time)
    }
    pub fn balance_plot_axis(&self,size:PlotSize,window:BalanceWindow,axis:BalanceAxis)->Option<BalancePlot>{
        let rows=window.rows(&self.entries);
        let first=rows.first()?.time;let last=rows.last()?.time;
        let duration=last.checked_sub(first)?;
        let extent=match axis{
            BalanceAxis::Time=>u128::from(duration),
            BalanceAxis::Observations=>rows.len().saturating_sub(1) as u128,
        };
        if extent==0{return None;}
        let min=rows.iter().map(|e|e.coins).min()?;
        let max=rows.iter().map(|e|e.coins).max()?;
        let span=u64::from(max-min);
        let mut runs:Vec<Vec<(u32,u32)>>=vec![];let mut previous=None;
        for (i,e) in rows.iter().enumerate(){
            if previous!=Some(e.segment){runs.push(vec![]);previous=Some(e.segment);}
            let offset=match axis{BalanceAxis::Time=>u128::from(e.time-first),BalanceAxis::Observations=>i as u128};
            let x=(offset*u128::from(size.width())/extent) as u32;
            let y=size.y(u64::from(e.coins-min),span);
            let run=runs.last_mut().expect("segment started");
            if run.last()!=Some(&(x,y)){run.push((x,y));}
        }
        Some(BalancePlot{first,last,min,max,count:rows.len(),runs,size})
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
        let mut v=Vec::with_capacity(3+TOTAL_WIDTH+self.entries.len()*WIDTH);
        v.extend([SCHEMA,self.account,self.entries.len() as u64]);
        v.extend(self.totals.numbers());
        for e in &self.entries{
            let (kind,amount)=e.event.numbers();
            v.extend([e.message,e.time,e.segment,kind,amount,u64::from(e.balls),u64::from(e.capacity),u64::from(e.coins),u64::from(e.chance)]);
        }
        encode_numbers(&v)
    }
    pub fn decode(raw:&str,account:u64)->Option<Self>{
        if raw.len()>MAX_BYTES||account==0{return None;}
        let mut v=decode_numbers(raw,4+TOTAL_WIDTH+WIDTH*LIMIT)?;
        let h=v.pop()?;if v.len()<3||v[1]!=account||checksum(&v)!=h{return None;}
        let schema=v[0];
        let limit=match schema{3 if raw.len()<=V3_MAX_BYTES=>V3_LIMIT,SCHEMA=>LIMIT,_=>return None};
        let n=usize::try_from(v[2]).ok()?;
        let header=3+TOTAL_WIDTH;
        if n>limit||v.len()!=header+WIDTH*n{return None;}
        let mut j=Self::new(account);
        // Rebuild retained contributions to validate the stored cumulative totals.
        for x in v[header..].chunks_exact(WIDTH){
            let e=Entry{message:x[0],time:x[1],segment:x[2],event:Event::from_numbers(x[3],x[4])?,
                balls:u32::try_from(x[5]).ok()?,capacity:u32::try_from(x[6]).ok()?,coins:u32::try_from(x[7]).ok()?,chance:u32::try_from(x[8]).ok()?};
            if !j.push(e){return None;}
        }
        let totals=Totals::from_numbers(&v[3..header])?;
        let prefix=totals.without(j.totals)?;
        // A v3 prefix requires the old full window. In v4 an already-evicted
        // v3 journal can grow from 128 to 1024 without losing cumulative totals.
        // Neither format can legitimately have evicted rows with <128 retained.
        if prefix.observations>0&&(n<V3_LIMIT||(schema==3&&n!=V3_LIMIT)){return None;}
        j.totals=totals;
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
    #[test]fn event_filters_partition_all_observations(){
        let cases=[(Event::Snapshot,EventFilter::Stats),(Event::Collect(4),EventFilter::Collects),
            (Event::Hit,EventFilter::Throws),(Event::Miss,EventFilter::Throws),
            (Event::CollectCooldown,EventFilter::Collects),(Event::ThrowCooldown,EventFilter::Throws),
            (Event::Empty,EventFilter::Throws),(Event::Purchase{index:2,cost:40},EventFilter::Purchases)];
        for (event,expected) in cases{
            assert!(EventFilter::All.matches(event));
            for f in [EventFilter::Throws,EventFilter::Collects,EventFilter::Purchases,EventFilter::Stats]{
                assert_eq!(f.matches(event),f==expected);
            }
        }
        let mut j=Journal::new(42);
        for id in 1..=35{assert!(j.push(entry(id,if id%2==0{Event::Hit}else{Event::Snapshot})));}
        let before=j.encode();
        let f=EventFilter::Throws;
        let p=crate::ui_state::HistoryPage::new(j.entries.iter().filter(|r|f.matches(r.event)).count(),1);
        let ids=p.newest_matching(&j.entries,|r|f.matches(r.event)).map(|r|r.message).collect::<Vec<_>>();
        assert_eq!(ids,vec![14,12,10,8,6,4,2]);
        assert_eq!(j.encode(),before);
        assert_eq!(j.export_json().matches("\"receipt_ms\":").count(),35);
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
    #[test]fn new_refusals_do_not_enter_journal_or_change_totals(){
        let mut t=Tracker::default();let mut j=Journal::new(42);
        let mut s=stats();s.balls=s.capacity;s.upgrades[1]=(5,5);
        assert!(apply(&mut t,&mut j,1,"stats",Response::Stats(s)));
        let before=j.encode();
        for (i,(command,r)) in [
            ("throw",Response::SelfTarget),("throw",Response::ImmuneTarget),
            ("collect",Response::InventoryFull{balls:20,capacity:20}),
            ("upgrade",Response::UpgradeMaxed{index:1}),
            ("upgrade",Response::InsufficientCoins{index:2,cost:500,balance:486,missing:14}),
        ].into_iter().enumerate(){
            assert!(Event::from_response(&r,command).is_none());
            assert!(!apply(&mut t,&mut j,i as u64+2,command,r));
            assert!(t.stale.is_none());
        }
        assert_eq!(j.encode(),before);
        assert_eq!(j.entries.len(),1);
    }
    #[test]fn bounded_and_ordered(){
        let mut j=Journal::new(42);
        for message in 1..=LIMIT as u64+72{assert!(j.push(Entry{message,time:message,segment:1,event:Event::Snapshot,balls:0,capacity:5,coins:0,chance:50}));}
        assert_eq!(j.entries.len(),LIMIT);assert_eq!(j.entries[0].message,73);
        assert!(!j.push(j.entries[0].clone()));
        assert_eq!(Journal::decode(&j.encode(),42),Some(j));
    }
    #[test]fn purchase_archive_roundtrip(){
        let mut j=Journal::new(42);
        assert!(j.push(Entry{message:1,time:1000,segment:1,event:Event::Snapshot,balls:18,capacity:20,coins:506,chance:54}));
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
        assert_eq!(j.balance_plot(PlotSize::Compact).unwrap().runs.len(),2);
    }
    #[test]fn balance_plot_breaks_and_clock_rollback(){
        let mut j=Journal::new(42);
        for (message,time,segment,coins) in [(1,1000,1,100),(2,2000,1,200),(3,3000,3,250),(4,500,3,300),(5,1000,3,350),(6,1500,6,350)]{
            assert!(j.push(Entry{message,time,segment,event:Event::Snapshot,balls:0,capacity:5,coins,chance:50}));
        }
        let p=j.balance_plot(PlotSize::Compact).unwrap();
        assert_eq!((p.first,p.last,p.min,p.max,p.count),(500,1500,300,350,3));
        assert_eq!(p.runs,vec![vec![(0,21),(144,3)],vec![(288,3)]]);
        assert!(p.tile(11,0).contains("circle"));assert!(p.tile(12,0).is_empty());
        assert_eq!(j.summary().observations,6);
        let empty=Journal::new(42);assert!(empty.balance_plot(PlotSize::Compact).is_none());assert_eq!(empty.summary(),Summary::default());
    }
    #[test]fn observation_axis_preserves_scope_ranges_and_segment_breaks(){
        let mut j=Journal::new(42);
        for (message,time,segment,coins) in [(1,1000,1,100),(2,1001,1,120),(3,1001,1,140),(4,3600000,4,150)]{
            assert!(j.push(Entry{message,time,segment,event:Event::Snapshot,balls:0,capacity:5,coins,chance:50}));
        }
        let time=j.balance_plot(PlotSize::Compact).unwrap();
        let ordinal=j.balance_plot_axis(PlotSize::Compact,BalanceWindow::All,BalanceAxis::Observations).unwrap();
        assert_eq!((ordinal.first,ordinal.last,ordinal.min,ordinal.max,ordinal.count,ordinal.segment_count()),
            (time.first,time.last,time.min,time.max,time.count,time.segment_count()));
        assert_eq!(time.runs[0].iter().map(|p|p.0).collect::<Vec<_>>(),vec![0,0,0]);
        assert_eq!(ordinal.runs[0].iter().map(|p|p.0).collect::<Vec<_>>(),vec![0,96,192]);
        assert_eq!(ordinal.runs[1][0].0,288);
        assert!(j.balance_plot_axis(PlotSize::Compact,BalanceWindow::Minutes15,BalanceAxis::Observations).is_none());
        assert_eq!(j.summary().observations,4);
    }
    #[test]fn observation_axis_handles_same_time_and_clock_reversal(){
        let mut j=Journal::new(42);
        for (message,time,segment,coins) in [(1,1000,1,100),(2,500,2,120),(3,500,2,150)]{
            assert!(j.push(Entry{message,time,segment,event:Event::Snapshot,balls:0,capacity:5,coins,chance:50}));
        }
        assert!(j.balance_plot(PlotSize::Compact).is_none());
        let p=j.balance_plot_axis(PlotSize::Compact,BalanceWindow::Current(2),BalanceAxis::Observations).unwrap();
        assert_eq!((p.first,p.last,p.min,p.max,p.count,p.segment_count()),(500,500,120,150,2,1));
        assert_eq!((p.runs[0][0].0,p.runs[0][1].0),(0,288));
        assert!(j.balance_plot_axis(PlotSize::Compact,BalanceWindow::Current(1),BalanceAxis::Observations).is_none());
    }
    #[test]fn balance_windows_include_cutoff_and_preserve_scope(){
        let mut j=Journal::new(42);
        for (message,time,segment,coins) in [(1,100,1,100),(2,900_000,1,200),(3,2_700_000,3,300),(4,3_600_000,3,400),(5,3_600_001,5,500)]{
            assert!(j.push(Entry{message,time,segment,event:Event::Snapshot,balls:0,capacity:5,coins,chance:50}));
        }
        let p=j.balance_plot_window(PlotSize::Wide,BalanceWindow::Minutes15).unwrap();
        assert_eq!((p.first,p.last,p.min,p.max,p.count,p.segment_count()),(3_600_000,3_600_001,400,500,2,2));
        let p=j.balance_plot_window(PlotSize::Wide,BalanceWindow::Hour1).unwrap();
        assert_eq!((p.first,p.count),(100,5));
        assert_eq!(j.balance_coverage(BalanceWindow::Current(5)),BalanceCoverage::SameReceiptTime);
        assert_eq!(j.balance_coverage(BalanceWindow::Current(3)),BalanceCoverage::Empty);
        assert_eq!(j.balance_coverage(BalanceWindow::Current(0)),BalanceCoverage::Empty);
        assert_eq!(j.summary().observations,5);
    }
    #[test]fn balance_windows_after_clock_reversal_and_current_segment(){
        let mut j=Journal::new(42);
        for (message,time,segment,coins) in [(1,10_000,1,100),(2,20_000,1,200),(3,500,3,300),(4,600,3,310),(5,600,3,320)]{
            assert!(j.push(Entry{message,time,segment,event:Event::Snapshot,balls:0,capacity:5,coins,chance:50}));
        }
        for scope in [BalanceWindow::All,BalanceWindow::Hour1,BalanceWindow::Current(3)]{
            let p=j.balance_plot_window(PlotSize::Compact,scope).unwrap();
            assert_eq!((p.first,p.last,p.min,p.max,p.count,p.segment_count()),(500,600,300,320,3,1));
            assert_eq!(p.runs[0][1].0,p.runs[0][2].0);
        }
        assert_eq!(j.balance_coverage(BalanceWindow::Current(4)),BalanceCoverage::Empty);
    }
    #[test]fn balance_window_includes_exact_cutoff(){
        let mut j=Journal::new(42);
        for (message,time) in [(1,99),(2,100),(3,900_100)]{
            assert!(j.push(Entry{message,time,segment:1,event:Event::Snapshot,balls:0,capacity:5,coins:100,chance:50}));
        }
        let p=j.balance_plot_window(PlotSize::Compact,BalanceWindow::Minutes15).unwrap();
        assert_eq!((p.first,p.last,p.count),(100,900_100,2));
        assert_eq!(j.balance_coverage(BalanceWindow::Minutes15),BalanceCoverage::Plot);
    }
    #[test]fn balance_marks_segment_boundaries_without_bridging_gaps(){
        let p=BalancePlot{first:100,last:200,min:10,max:20,count:4,
            runs:vec![vec![(0,10),(12,10),(24,10)],vec![(72,10)]],size:PlotSize::Wide};
        assert_eq!(p.segment_count(),2);
        let first=p.tile(0,0);
        assert!(first.contains(r#"cx="0" cy="10" r="2""#));
        assert!(first.contains(r#"cx="12" cy="10" r="1""#));
        assert!(first.contains(r#"cx="24" cy="10" r="2""#));
        let next=p.tile(1,0);
        assert!(!next.contains("<path"));assert!(next.contains(r#"cx="0" cy="10" r="2""#));
        assert!(!p.tile(2,0).contains("<path"));
        assert!(p.tile(3,0).contains(r#"cx="0" cy="10" r="2""#));
        assert!(!p.tile(3,0).contains("<path"));
    }
    #[test]fn wide_balance_preserves_gaps_and_same_time_changes(){
        let mut j=Journal::new(42);
        for (message,time,segment,coins) in [(1,1000,1,100),(2,1000,1,200),(3,2000,1,200),(4,3000,4,100)]{
            assert!(j.push(Entry{message,time,segment,event:Event::Snapshot,balls:0,capacity:5,coins,chance:50}));
        }
        let p=j.balance_plot(PlotSize::Wide).unwrap();
        assert_eq!(p.runs,vec![vec![(0,45),(0,3),(216,3)],vec![(432,45)]]);
        assert!(p.tile(0,0).contains("M0.00 24.00 L0.00 3.00"));
        assert!(!p.tile(17,1).contains("<path"));
        assert!(p.tile(17,1).contains("circle"));
        assert!(p.tile(18,1).is_empty());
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
            r#"{"schema_version":1,"scope":"retained_journal","retained_limit":1024,"events":["#,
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
        assert_eq!(j.export_json(),r#"{"schema_version":1,"scope":"retained_journal","retained_limit":1024,"events":[]}"#);
        assert_eq!(j.export_csv().lines().count(),1);
        let count=LIMIT as u64+72;
        for message in 1..=count{
            assert!(j.push(Entry{message,time:count+1-message,segment:message,event:Event::Snapshot,balls:0,capacity:5,coins:0,chance:50}));
        }
        let rows:Vec<_>=j.export_rows().collect();
        assert_eq!(rows.len(),LIMIT);
        assert_eq!((rows[0].0,rows[0].1.time),(1,LIMIT as u64));
        assert_eq!((rows[LIMIT-1].0,rows[LIMIT-1].1.time),(LIMIT as u32,1));
        assert_eq!(j.export_csv().lines().count(),LIMIT+1);
        assert!(j.export_csv().lines().all(|l|l.split(',').count()==12));
        assert_eq!(j.export_json().matches("\"receipt_ms\":").count(),LIMIT);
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
        for id in 1..=1100{
            let event=match id%5{
                0=>Event::Hit,1=>Event::Miss,2=>Event::Collect(4),
                3=>Event::Purchase{index:2,cost:164},_=>Event::Snapshot,
            };
            assert!(j.push(entry(id,event)));
        }
        let t=j.cumulative();
        assert_eq!((t.observations,t.hits,t.misses,t.purchases,t.earned(),t.spent,t.collected,t.net()),
            (1100,220,220,220,2860,36080,880,-33220));
        assert_eq!(j.summary().observations,LIMIT);
        let mut restored=Journal::decode(&j.encode(),42).unwrap();
        assert_eq!(restored,j);
        assert!(restored.push(entry(1101,Event::Hit)));
        assert_eq!(restored.cumulative().earned(),2870);
        assert_eq!(restored.cumulative().observations,1101);
        assert_eq!(restored.entries.len(),LIMIT);
    }
    #[test]fn fresh_journal_rejects_legacy_and_starts_empty(){
        let a=[1,42,1,1,1000,1,2,0,18,20,506,54];
        let b=[2,42,2,1,1000,1,2,0,18,20,506,54,2,2000,1,9,164,18,20,342,54];
        assert!(Journal::decode(&rechecksum(a.to_vec()),42).is_none());
        assert!(Journal::decode(&rechecksum(b.to_vec()),42).is_none());
        let mut j=Journal::new(42);
        assert_eq!(j.cumulative(),Totals::default());assert!(j.entries.is_empty());
        assert_eq!(Journal::decode(&j.encode(),42),Some(j.clone()));
        assert!(j.push(entry(1,Event::Hit)));
        assert_eq!((j.cumulative().observations,j.cumulative().earned()),(1,10));
        assert_eq!(Journal::decode(&j.encode(),42),Some(j));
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
        // An expanded window can retain a migrated prefix; that prefix must be feasible.
        for id in 2..=V3_LIMIT as u64{assert!(j.push(entry(id,Event::Snapshot)));}
        let mut v=encoded_numbers(&j);v[3]=129;v[4]=3;
        assert!(Journal::decode(&rechecksum(v),42).is_none());
    }
    #[test]fn cumulative_overflow_rejects_without_mutation(){
        let mut j=Journal::new(42);
        for id in 1..=LIMIT as u64{assert!(j.push(entry(id,Event::Snapshot)));}
        let mut v=encoded_numbers(&j);v[3]=u64::MAX;
        let mut restored=Journal::decode(&rechecksum(v),42).unwrap();
        let before=restored.clone();
        assert!(!restored.push(entry(LIMIT as u64+1,Event::Hit)));assert_eq!(restored,before);
        let huge=Totals{observations:u64::MAX,hits:u64::MAX,..Totals::default()};
        assert!(huge.valid());assert_eq!(huge.earned(),10*u128::from(u64::MAX));
    }
    #[test]fn v3_migration_preserves_evicted_prefix_and_grows(){
        let mut old=Journal::new(42);
        for id in 1..=200{assert!(old.push(entry(id,if id%2==0{Event::Hit}else{Event::Miss})));}
        old.entries.drain(..72);
        let mut raw=encoded_numbers(&old);raw[0]=3;
        let mut restored=Journal::decode(&rechecksum(raw),42).unwrap();
        assert_eq!(restored,old);
        assert!(restored.push(entry(201,Event::Hit)));
        assert_eq!(restored.entries.len(),129);
        assert_eq!(restored.cumulative().observations,201);
        assert_eq!((restored.cumulative().hits,restored.cumulative().misses),(101,100));
        assert_eq!(Journal::decode(&restored.encode(),42),Some(restored.clone()));
        let mut wrong_schema=encoded_numbers(&restored);wrong_schema[0]=3;
        assert!(Journal::decode(&rechecksum(wrong_schema),42).is_none());
        for id in 202..=LIMIT as u64+73{assert!(restored.push(entry(id,Event::Snapshot)));}
        assert_eq!(restored.entries.len(),LIMIT);
        assert_eq!(restored.entries[0].message,74);
        assert_eq!(restored.cumulative().observations-restored.entries.len() as u64,73);
        assert_eq!(Journal::decode(&restored.encode(),42),Some(restored));
    }
    #[test]fn v3_partial_and_invalid_prefix(){
        let mut old=Journal::new(42);
        for id in 1..=117{assert!(old.push(entry(id,Event::Snapshot)));}
        let mut raw=encoded_numbers(&old);raw[0]=3;
        assert_eq!(Journal::decode(&rechecksum(raw.clone()),42),Some(old));
        raw[3]+=1;
        assert!(Journal::decode(&rechecksum(raw.clone()),42).is_none());
        raw[0]=SCHEMA;
        assert!(Journal::decode(&rechecksum(raw),42).is_none());
    }
    #[test]fn maximum_width_expanded_journal_roundtrip(){
        let mut j=Journal::new(u64::MAX);
        for i in 0..LIMIT as u64{
            let id=u64::MAX-LIMIT as u64+i;
            assert!(j.push(Entry{message:id,time:u64::MAX-i,segment:id,event:Event::Purchase{index:3,cost:u32::MAX},balls:u32::MAX,capacity:u32::MAX,coins:u32::MAX,chance:100}));
        }
        let raw=j.encode();
        assert!(raw.len()>V3_MAX_BYTES&&raw.len()<=MAX_BYTES);
        assert_eq!(Journal::decode(&raw,u64::MAX),Some(j));
    }
    #[test]fn invalid_storage_and_account(){
        let j=Journal::new(42);let raw=j.encode();
        assert!(Journal::decode(&raw,43).is_none());
        assert!(Journal::decode(&raw.replacen("[4,","[5,",1),42).is_none());
        assert!(Journal::decode(&" ".repeat(MAX_BYTES+1),42).is_none());
        assert!(Event::from_numbers(2,1).is_none());
        assert!(Event::from_numbers(1,0).is_none());
        assert!(Journal::decode(&raw.replacen(",42,",",43,",1),43).is_none());
    }
}
