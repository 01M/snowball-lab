//! Bounded local archive, independent of host API. Numeric JSON, schema v1.
//! The checksum detects accidental corruption, not deliberate tampering.
use crate::core::{Stats,Tracker};
pub const LIMIT:usize=256;
const WIDTH:usize=24;
// 214 bytes/row is a conservative legal decimal-field bound.
const MAX_BYTES:usize=64*1024;
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Record {
    pub segment:u64,pub message:u64,pub time:u64,pub stats:Stats,
    pub hits:u32,pub misses:u32,pub earned:u32,pub matched:bool,
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Archive {pub account:u64,pub records:Vec<Record>}
use crate::storage_codec::{checksum,encode_numbers};
impl Record{
    /// v1 archives can establish successful throws, not absence of other activity.
    pub fn has_throws(&self)->bool{self.hits!=0||self.misses!=0}
    pub fn from_tracker(t:&Tracker,message:u64,time:u64)->Option<Self>{
        if t.stale.is_some(){return None;}
        let r=Self{segment:t.segment,message,time,stats:t.state.clone()?,
            hits:t.review.hits,misses:t.review.misses,earned:t.review.coins,
            matched:t.reconciliation=="matched"};
        r.valid().then_some(r)
    }
    fn valid(&self)->bool{
        let s=&self.stats;
        self.segment>0&&self.message>=self.segment&&self.time>0&&
        s.capacity>0&&s.balls<=s.capacity&&s.chance<=100&&s.cooldown>0&&
        s.hits.checked_add(s.misses).is_some()&&
        s.upgrades.iter().all(|&(n,m)|m>0&&m<=10&&n<=m)&&
        self.hits<=s.hits&&self.misses<=s.misses&&
        u64::from(self.earned)==10*u64::from(self.hits)+3*u64::from(self.misses)
    }
    fn encode(&self,v:&mut Vec<u64>){
        let s=&self.stats;
        v.extend([self.segment,self.message,self.time]);
        v.extend([s.balls,s.capacity,s.coins,s.hits,s.misses,s.times_hit,s.collected,s.chance,s.cooldown].map(u64::from));
        for (n,m) in s.upgrades{v.extend([u64::from(n),u64::from(m)]);}
        v.extend([u64::from(self.hits),u64::from(self.misses),u64::from(self.earned),u64::from(self.matched)]);
    }
    fn decode(v:&[u64])->Option<Self>{
        if v.len()!=WIDTH{return None;}
        let n=|i:usize|u32::try_from(v[i]).ok();
        let r=Self{segment:v[0],message:v[1],time:v[2],
            stats:Stats{balls:n(3)?,capacity:n(4)?,coins:n(5)?,hits:n(6)?,misses:n(7)?,times_hit:n(8)?,collected:n(9)?,chance:n(10)?,cooldown:n(11)?,
            upgrades:[(n(12)?,n(13)?),(n(14)?,n(15)?),(n(16)?,n(17)?),(n(18)?,n(19)?)]},
            hits:n(20)?,misses:n(21)?,earned:n(22)?,matched:match v[23]{0=>false,1=>true,_=>return None}};
        r.valid().then_some(r)
    }
}
impl Archive{
    pub fn new(account:u64)->Self{Self{account,records:Vec::new()}}
    pub fn last(&self)->Option<&Record>{self.records.last()}
    pub fn push(&mut self,r:Record)->bool{
        if self.account==0||!r.valid(){return false;}
        if let Some(last)=self.last(){
            if r.message<=last.message||r.segment<last.segment{return false;}
            if r.segment==last.segment{
                if r.hits<last.hits||r.misses<last.misses||r.earned<last.earned{return false;}
                *self.records.last_mut().expect("nonempty")=r;return true;
            }
            if r.segment<=last.message{return false;}
        }
        if self.records.len()==LIMIT{self.records.remove(0);}
        self.records.push(r);true
    }
    pub fn encode(&self)->String{
        let mut v=Vec::with_capacity(3+self.records.len()*WIDTH);
        v.extend([1,self.account,self.records.len() as u64]);
        for r in &self.records{r.encode(&mut v);}
        encode_numbers(&v)
    }
    pub fn decode(raw:&str,account:u64)->Option<Self>{
        if raw.len()>MAX_BYTES||account==0{return None;}
        let s=raw.trim().strip_prefix('[')?.strip_suffix(']')?;
        let mut v=Vec::new();
        for token in s.split(','){
            if v.len()>=4+LIMIT*WIDTH{return None;}
            let token=token.trim();
            if token.is_empty()||!token.bytes().all(|b|b.is_ascii_digit()){return None;}
            v.push(token.parse::<u64>().ok()?);
        }
        let h=v.pop()?;
        if checksum(&v)!=h||v.len()<3||v[0]!=1||v[1]!=account{return None;}
        let count=usize::try_from(v[2]).ok()?;
        if count>LIMIT||v.len()!=3+count*WIDTH{return None;}
        let mut out=Self::new(account);
        for row in v[3..].chunks_exact(WIDTH){
            let r=Record::decode(row)?;
            if out.last().is_some_and(|last|r.segment<=last.message){return None;}
            if !out.push(r){return None;}
        }
        Some(out)
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use crate::core::Response;
    fn stats()->Stats{Stats{balls:8,capacity:20,coins:216,hits:53,misses:52,times_hit:2,collected:110,chance:54,cooldown:30,upgrades:[(5,10),(3,5),(1,10),(0,5)]}}
    fn record(id:u64)->Record{
        Record{segment:id,message:id,time:123456,stats:stats(),hits:0,misses:0,earned:0,matched:false}
    }
    #[test]fn throws_filter_does_not_infer_idle(){
        let mut r=record(1);assert!(!r.has_throws());
        r.misses=1;r.earned=3;assert!(r.has_throws());
        r.misses=0;r.hits=1;r.earned=10;assert!(r.has_throws());
    }
    #[test]fn roundtrip(){let mut a=Archive::new(42);assert!(a.push(record(1)));assert_eq!(Archive::decode(&a.encode(),42),Some(a));}
    #[test]fn wrong_account(){let a=Archive::new(42);assert!(Archive::decode(&a.encode(),43).is_none());}
    #[test]fn corrupted(){let mut a=Archive::new(42);a.push(record(1));assert!(Archive::decode(&a.encode().replace(",216,",",217,"),42).is_none());assert!(Archive::decode("garbage",42).is_none());}
    #[test]fn bounded(){let mut a=Archive::new(42);for id in 1..=LIMIT as u64+68{assert!(a.push(record(id)));}assert_eq!(a.records.len(),LIMIT);assert_eq!(a.records[0].segment,69);assert_eq!(Archive::decode(&a.encode(),42),Some(a));}
    #[test]fn replace_segment(){let mut a=Archive::new(42);a.push(record(1));let mut r=record(1);r.message=2;r.hits=1;r.earned=10;r.stats.hits+=1;r.stats.coins+=10;r.stats.balls-=1;assert!(a.push(r.clone()));assert_eq!(a.records,vec![r]);assert!(!a.push(record(1)));assert!(!a.push(record(2)));assert!(a.push(record(3)));assert_eq!(a.records.len(),2);}
    #[test]fn invalid_record(){let mut a=Archive::new(42);let mut r=record(1);r.earned=100;assert!(!a.push(r));let mut r=record(1);r.stats.balls=21;assert!(!a.push(r));}
    #[test]fn historical_not_live(){let mut a=Archive::new(42);a.push(record(5));let restored=Archive::decode(&a.encode(),42).unwrap();let mut t=Tracker::default();assert!(t.state.is_none());assert_eq!(restored.last().unwrap().stats.coins,216);t.apply(6,6,Response::Stats(stats()));assert_eq!(t.segment,6);assert!(a.push(Record::from_tracker(&t,6,123456).unwrap()));assert_eq!(a.records.len(),2);}
    #[test]fn replay_actual_session(){
        let mut t=Tracker::default();t.apply(10,10,Response::Stats(stats()));
        let mut a=Archive::new(42);a.push(Record::from_tracker(&t,10,123456).unwrap());
        t.apply(11,11,Response::Collect{gained:4,left:12,capacity:20});
        for (i,hit) in [true,false,true,false,false].into_iter().enumerate(){
            let id=12+i as u64;t.apply(id,id,Response::Throw{hit,reward:if hit{10}else{3},left:11-i as u32});
            assert!(a.push(Record::from_tracker(&t,id,123456).unwrap()));
        }
        let s=t.state.clone().unwrap();assert_eq!((s.coins,s.balls,s.hits,s.misses,s.collected),(245,7,55,55,114));
        t.apply(17,17,Response::Stats(s));assert_eq!(t.reconciliation,"matched");
        assert!(a.push(Record::from_tracker(&t,17,123456).unwrap()));assert_eq!(a.records.len(),1);
        let b=Archive::decode(&a.encode(),42).unwrap();let r=b.last().unwrap();assert_eq!((r.hits,r.misses,r.earned,r.matched),(2,3,29,true));
        t.apply(18,18,Response::Invalid("unknown"));assert!(Record::from_tracker(&t,18,123456).is_none());
        t.apply(19,19,Response::Stats(stats()));assert_eq!(t.segment,19);
        assert!(a.push(Record::from_tracker(&t,19,123456).unwrap()));assert_eq!(a.records.len(),2);
    }
    #[test]fn old_archive_grows_without_losing_rows(){
        let mut old=Archive::new(42);
        for id in 1..=32{assert!(old.push(record(id)));}
        let mut restored=Archive::decode(&old.encode(),42).unwrap();
        for id in 33..=LIMIT as u64{assert!(restored.push(record(id)));}
        assert_eq!(&restored.records[..32],&old.records[..]);
        assert_eq!(Archive::decode(&restored.encode(),42),Some(restored));
    }
    #[test]fn maximum_width_expanded_archive_roundtrip(){
        let mut a=Archive::new(u64::MAX);
        for i in 0..LIMIT as u64{
            let mut r=record(u64::MAX-LIMIT as u64+i);
            r.time=u64::MAX-i;
            r.stats=Stats{balls:u32::MAX,capacity:u32::MAX,coins:u32::MAX,hits:u32::MAX,misses:0,times_hit:u32::MAX,collected:u32::MAX,chance:100,cooldown:u32::MAX,upgrades:[(10,10);4]};
            r.hits=429_496_729;r.earned=4_294_967_290;r.matched=true;
            assert!(a.push(r));
        }
        let raw=a.encode();
        assert!(raw.len()>32768&&raw.len()<=MAX_BYTES);
        assert_eq!(Archive::decode(&raw,u64::MAX),Some(a));
    }
    #[test]fn schema_and_length(){let a=Archive::new(42);assert!(Archive::decode(&a.encode().replacen("[1,","[2,",1),42).is_none());assert!(Archive::decode(&" ".repeat(MAX_BYTES+1),42).is_none());}
}
