//! Bounded journal of accepted incoming observations.
use crate::core::{Response,Tracker};
pub const LIMIT:usize=128;
const WIDTH:usize=9;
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
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Journal{pub account:u64,pub entries:Vec<Entry>}
fn checksum(ns:&[u64])->u64{
    let mut h=0xcbf29ce484222325_u64;
    for n in ns{for b in n.to_le_bytes(){h=(h^u64::from(b)).wrapping_mul(0x100000001b3);}}h
}
impl Journal{
    pub fn new(account:u64)->Self{Self{account,entries:vec![]}}
    pub fn push(&mut self,e:Entry)->bool{
        if !e.valid()||self.entries.last().is_some_and(|p|e.message<=p.message||e.segment<p.segment){return false;}
        if self.entries.len()>=LIMIT{self.entries.remove(0);}
        self.entries.push(e);true
    }
    pub fn encode(&self)->String{
        let mut v=vec![2,self.account,self.entries.len() as u64];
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
            if v.len()>=4+WIDTH*LIMIT{return None;}
            let t=token.trim();if t.is_empty()||!t.bytes().all(|b|b.is_ascii_digit()){return None;}
            v.push(t.parse::<u64>().ok()?);
        }
        let h=v.pop()?;if v.len()<3||!matches!(v[0],1|2)||v[1]!=account||checksum(&v)!=h{return None;}
        let n=usize::try_from(v[2]).ok()?;
        if n>LIMIT||v.len()!=3+WIDTH*n{return None;}
        let mut j=Self::new(account);
        for x in v[3..].chunks_exact(WIDTH){
            if v[0]==1&&x[3]>6{return None;}
            let e=Entry{message:x[0],time:x[1],segment:x[2],event:Event::from_numbers(x[3],x[4])?,
                balls:u32::try_from(x[5]).ok()?,capacity:u32::try_from(x[6]).ok()?,coins:u32::try_from(x[7]).ok()?,chance:u32::try_from(x[8]).ok()?};
            if !j.push(e){return None;}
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
    #[test]fn invalid_storage_and_account(){
        let j=Journal::new(42);let raw=j.encode();
        assert!(Journal::decode(&raw,43).is_none());
        assert!(Journal::decode(&raw.replacen("[2,","[3,",1),42).is_none());
        assert!(Journal::decode(&" ".repeat(MAX_BYTES+1),42).is_none());
        assert!(Event::from_numbers(2,1).is_none());
        assert!(Event::from_numbers(1,0).is_none());
        assert!(Journal::decode(&raw.replacen(",42,",",43,",1),43).is_none());
    }
}
