//! Account-scoped historical observations. No inferred offers or other players' identifiers.
use crate::board::Personal;
use crate::economy::Shop;

pub const RANK_LIMIT:usize=128;
pub const QUOTE_LIMIT:usize=40;
const MAX_BYTES:usize=32_768;
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Quote {pub index:usize,pub level:u32,pub from:u32,pub to:u32,pub cost:u32,pub message:u64,pub time:u64}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Rank {pub message:u64,pub time:u64,pub rank:u32,pub hits:u32}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct History {pub account:u64,pub quotes:Vec<Quote>,pub ranks:Vec<Rank>}
impl Quote{
    fn valid(&self)->bool{
        self.index<4 && (1..=10).contains(&self.level) && self.cost>0 && self.message>0 && self.time>0
        && self.from<=100_000 && self.to<=100_000
        && match self.index {2=>self.from<self.to&&self.to<=100,3=>self.to>0&&self.to<self.from,_=>self.from>0&&self.to>self.from}
    }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct RankSummary{pub last:u32,pub best:u32,pub worst:u32,pub change:Option<i64>}
/// Ordered by accepted observation/message order, not wall-clock time.
/// Positive change means improved rank; no continuous rank inferred.
pub fn rank_summary(rows:&[Rank])->Option<RankSummary>{
    let last=rows.last()?.rank;
    Some(RankSummary{last,best:rows.iter().map(|r|r.rank).min()?,worst:rows.iter().map(|r|r.rank).max()?,
        change:rows.iter().rev().nth(1).map(|r|i64::from(r.rank)-i64::from(last))})
}
impl Rank{fn valid(&self)->bool{self.message>0&&self.time>0&&self.rank>0}}
/// A saved record is never promoted to live evidence, even if its message
/// happens to equal the latest restored public snapshot.
pub fn display_rank<'a>(live:Option<&'a Rank>,saved:Option<&'a Rank>,latest:Option<u64>)->Option<(&'a Rank,bool)>{
    if let Some(live)=live{
        if saved.is_none_or(|saved|saved.message<=live.message){
            return Some((live,latest==Some(live.message)));
        }
    }
    saved.map(|rank|(rank,false))
}
/// Invalidate only the exact contradicted live response, not a newer one.
pub fn clear_exact_live(slot:&mut Option<Rank>,message:u64)->bool{
    if slot.as_ref().is_some_and(|r|r.message==message){*slot=None;true}else{false}
}
use crate::storage_codec::{checksum,encode_numbers};
impl History{
    pub fn new(account:u64)->Self{Self{account,quotes:vec![],ranks:vec![]}}
    fn quote(&mut self,q:Quote)->bool{
        if !q.valid(){return false;}
        let key=(q.index,q.level);
        match self.quotes.binary_search_by_key(&key,|x|(x.index,x.level)){
            Ok(i)=>{if q.message<=self.quotes[i].message{return false;}self.quotes[i]=q;true}
            Err(i)=>{if self.quotes.len()>=QUOTE_LIMIT{return false;}self.quotes.insert(i,q);true}
        }
    }
    pub fn observe_shop(&mut self,s:&Shop,message:u64,time:u64)->bool{
        let mut changed=false;
        for o in &s.offers{
            let Some(&(level,max))=s.levels.get(o.index) else{continue;};
            if level>=max||max>10{continue;}
            changed|=self.quote(Quote{index:o.index,level:level+1,from:s.current[o.index],to:o.value,cost:o.cost,message,time});
        }
        changed
    }
    fn rank(&mut self,mut r:Rank)->bool{
        if !r.valid(){return false;}
        if let Some(last)=self.ranks.last_mut(){
            if r.message<last.message{return false;}
            if r.message==last.message{
                if r.rank==last.rank&&r.hits==last.hits{return false;}
                r.time=last.time;*last=r;return true;
            }
        }
        if self.ranks.len()>=RANK_LIMIT{self.ranks.remove(0);}
        self.ranks.push(r);true
    }
    pub fn observe_rank(&mut self,p:&Personal,message:u64,time:u64)->bool{
        self.rank(Rank{message,time,rank:p.rank,hits:p.hits})
    }
    /// An edited response no longer supports this rank. Remove only its exact
    /// record, including when a newer own observation has already been saved.
    pub fn invalidate_rank(&mut self,message:u64)->bool{
        let Ok(i)=self.ranks.binary_search_by_key(&message,|r|r.message) else{return false;};
        self.ranks.remove(i);true
    }
    pub fn encode(&self)->String{
        let mut v=Vec::with_capacity(4+7*self.quotes.len()+4*self.ranks.len());
        v.extend([1,self.account,self.quotes.len() as u64,self.ranks.len() as u64]);
        for q in &self.quotes{v.extend([q.index as u64,u64::from(q.level),u64::from(q.from),u64::from(q.to),u64::from(q.cost),q.message,q.time]);}
        for r in &self.ranks{v.extend([r.message,r.time,u64::from(r.rank),u64::from(r.hits)]);}
        encode_numbers(&v)
    }
    pub fn decode(raw:&str,account:u64)->Option<Self>{
        if raw.len()>MAX_BYTES||account==0{return None;}
        let mut v=Vec::new();
        for token in raw.trim().strip_prefix('[')?.strip_suffix(']')?.split(','){
            if v.len()>=5+7*QUOTE_LIMIT+4*RANK_LIMIT{return None;}
            let t=token.trim();if t.is_empty()||!t.bytes().all(|b|b.is_ascii_digit()){return None;}
            v.push(t.parse::<u64>().ok()?);
        }
        let h=v.pop()?;if v.len()<4||v[0]!=1||v[1]!=account||checksum(&v)!=h{return None;}
        let q=usize::try_from(v[2]).ok()?;let r=usize::try_from(v[3]).ok()?;
        if q>QUOTE_LIMIT||r>RANK_LIMIT||v.len()!=4+7*q+4*r{return None;}
        let mut out=Self::new(account);
        for x in v[4..4+7*q].chunks_exact(7){
            let item=Quote{index:usize::try_from(x[0]).ok()?,level:u32::try_from(x[1]).ok()?,from:u32::try_from(x[2]).ok()?,to:u32::try_from(x[3]).ok()?,cost:u32::try_from(x[4]).ok()?,message:x[5],time:x[6]};
            if out.quotes.last().is_some_and(|p|(p.index,p.level)>=(item.index,item.level))||!out.quote(item){return None;}
        }
        for x in v[4+7*q..].chunks_exact(4){
            let item=Rank{message:x[0],time:x[1],rank:u32::try_from(x[2]).ok()?,hits:u32::try_from(x[3]).ok()?};
            if out.ranks.last().is_some_and(|p|p.message>=item.message)||!out.rank(item){return None;}
        }
        Some(out)
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use crate::economy::Offer;
    fn shop()->Shop{Shop{coins:486,levels:[(5,10),(3,5),(1,10),(0,5)],current:[20,4,54,30],offers:vec![Offer{index:0,value:23,cost:152},Offer{index:1,value:5,cost:175},Offer{index:2,value:58,cost:40},Offer{index:3,value:26,cost:40}]}}
    #[test]fn rank_summary_is_retained_and_ordered(){
        let mut rows=vec![];
        assert_eq!(rank_summary(&rows),None);
        for (message,time,rank) in [(1,100,25),(2,200,60),(3,150,24),(4,160,25)]{
            rows.push(Rank{message,time,rank,hits:100});
            if message==1{assert_eq!(rank_summary(&rows).unwrap().change,None);}
        }
        assert_eq!(rank_summary(&rows),Some(RankSummary{last:25,best:24,worst:60,change:Some(-1)}));
        assert_eq!(rank_summary(&rows[..3]).unwrap().change,Some(36));
    }
    #[test]fn catalog_and_rank_roundtrip(){
        let mut h=History::new(42);assert!(h.observe_shop(&shop(),10,100));
        assert_eq!(h.quotes.len(),4);assert_eq!((h.quotes[0].level,h.quotes[0].cost),(6,152));
        assert!(h.observe_rank(&Personal{rank:47,hits:74},11,101));
        assert_eq!(History::decode(&h.encode(),42),Some(h));
    }
    #[test]fn repeat_and_old_quotes(){
        let mut h=History::new(42);let mut s=shop();assert!(h.observe_shop(&s,10,100));
        assert!(!h.observe_shop(&s,10,100));s.offers[0].cost=153;assert!(!h.observe_shop(&s,9,101));
        assert!(h.observe_shop(&s,11,102));assert_eq!(h.quotes[0].cost,153);
        s.levels[0].0=6;s.current[0]=23;s.offers[0].value=26;assert!(h.observe_shop(&s,12,103));assert_eq!(h.quotes.len(),5);
    }
    #[test]fn ranks_bounded_and_edits(){
        let mut h=History::new(42);for id in 1..=200{assert!(h.observe_rank(&Personal{rank:47,hits:74},id,id));}
        assert_eq!(h.ranks.len(),128);assert_eq!(h.ranks[0].message,73);
        assert!(!h.observe_rank(&Personal{rank:47,hits:74},200,201));
        assert!(h.observe_rank(&Personal{rank:48,hits:74},200,201));assert_eq!(h.ranks.last().unwrap().time,200);
        assert!(!h.observe_rank(&Personal{rank:45,hits:77},199,202));
        assert_eq!(History::decode(&h.encode(),42),Some(h));
    }
    #[test]fn contradicted_rank_cannot_remain_current(){
        let old=Rank{message:10,time:100,rank:42,hits:118};
        let newer=Rank{message:11,time:200,rank:40,hits:120};
        let mut live=Some(newer.clone());
        assert!(!clear_exact_live(&mut live,10));assert_eq!(live,Some(newer.clone()));
        assert!(clear_exact_live(&mut live,11));assert_eq!(live,None);
        assert_eq!(display_rank(live.as_ref(),Some(&old),Some(11)),Some((&old,false)));
        assert!(!clear_exact_live(&mut live,11));
    }
    #[test]fn restored_rank_never_becomes_live(){
        let r=Rank{message:10,time:100,rank:42,hits:118};
        assert_eq!(display_rank(None,Some(&r),Some(10)),Some((&r,false)));
        assert_eq!(display_rank(None,Some(&r),None),Some((&r,false)));
        assert_eq!(display_rank(None,None,Some(10)),None);
    }
    #[test]fn rank_display_prefers_latest_evidence_without_false_currency(){
        let old=Rank{message:10,time:100,rank:42,hits:118};
        let new=Rank{message:11,time:200,rank:40,hits:120};
        assert_eq!(display_rank(Some(&new),Some(&old),Some(11)),Some((&new,true)));
        assert_eq!(display_rank(Some(&new),Some(&old),Some(12)),Some((&new,false)));
        assert_eq!(display_rank(Some(&old),Some(&new),Some(11)),Some((&new,false)));
        assert_eq!(display_rank(Some(&new),None,None),Some((&new,false)));
    }
    #[test]fn invalidate_only_exact_rank_preserves_other_history(){
        let mut h=History::new(42);assert!(h.observe_shop(&shop(),10,100));
        for id in 11..=13{assert!(h.observe_rank(&Personal{rank:47,hits:74},id,id));}
        assert!(!h.invalidate_rank(10));assert!(h.invalidate_rank(12));assert!(!h.invalidate_rank(12));
        assert_eq!(h.ranks.iter().map(|r|r.message).collect::<Vec<_>>(),vec![11,13]);
        assert_eq!(h.quotes.len(),4);assert_eq!(History::decode(&h.encode(),42),Some(h));
    }
    #[test]fn invalid_archive_and_scope(){
        let mut h=History::new(42);h.observe_shop(&shop(),10,100);let raw=h.encode();
        assert!(History::decode(&raw,43).is_none());
        assert!(History::decode(&raw.replacen(",152,",",153,",1),42).is_none());
        assert!(History::decode(&raw.replacen("[1,","[2,",1),42).is_none());
        assert!(History::decode(&" ".repeat(MAX_BYTES+1),42).is_none());
        assert!(!h.quote(Quote{index:0,level:6,from:20,to:19,cost:152,message:12,time:101}));
        assert!(!h.observe_rank(&Personal{rank:0,hits:74},11,101));
    }
}
