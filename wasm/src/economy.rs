//! Offline-only finite horizon model. No host calls, timers or outgoing actions.
use crate::core::{Stats,NAMES};
/// Manual observation, not an official server specification.
pub const OBSERVED_THROW_COOLDOWN:u32=3;
pub const HORIZON:u32=3600;
pub const GAP:u32=2;
pub const MAX_INTERVAL:u32=60;

// Both the observed-offer model and reference progression use these same
// action/deadline and probability rules. The two input contracts remain separate.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) enum GameplayAction{Throw(u32),Collect(u32)}
pub(crate) fn next_gameplay(time:u32,throw_at:u32,collect_at:u32,balls:u32,capacity:u32,collect_threshold:u32,horizon:u32)->Option<GameplayAction>{
    let c=if capacity.saturating_sub(balls)>=collect_threshold{time.max(collect_at)}else{u32::MAX};
    let t=if balls>0{time.max(throw_at)}else{u32::MAX};
    let at=c.min(t);
    if at>=horizon{None}else if t<=c{Some(GameplayAction::Throw(at))}else{Some(GameplayAction::Collect(at))}
}
pub(crate) fn roll_hit(seed:&mut u32,chance:u32)->bool{
    *seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
    u64::from(*seed)*100<(1u64<<32)*u64::from(chance)
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Timing { intervals:[u32;3] }
impl Timing {
    pub const DEFAULT:Self=Self{intervals:[5,10,15]};
    pub fn intervals(self)->[u32;3]{self.intervals}
    pub fn adjust(&mut self,index:usize,delta:i32){
        if let Some(value)=self.intervals.get_mut(index){
            *value=value.saturating_add_signed(delta).clamp(OBSERVED_THROW_COOLDOWN,MAX_INTERVAL);
        }
    }
    pub fn scenarios(self)->[Scenario;3]{
        self.intervals.map(|interval|Scenario{interval,horizon:HORIZON,gap:GAP})
    }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Scenario{interval:u32,horizon:u32,gap:u32}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Offer{pub index:usize,pub value:u32,pub cost:u32}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Shop{pub coins:u32,pub levels:[(u32,u32);4],pub current:[u32;4],pub offers:Vec<Offer>}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Input{pub current:[u32;4],pub balls:u32,pub coins:u32,pub offers:Vec<Offer>}
fn plain(s:&str)->String{s.replace("**","").replace(['\u{fe0e}','\u{fe0f}'],"")}
fn num(s:&str)->Option<u32>{let s=s.trim();if s.is_empty()||!s.bytes().all(|b|b.is_ascii_digit()){return None;}s.parse().ok()}
pub fn effect(i:usize,v:u32)->String{
    match i{0=>format!("{v} max snowballs"),1=>format!("{v} per collect"),2=>format!("{v}% hit chance"),_=>format!("{v}s collect cooldown")}
}
pub(crate) fn value(i:usize,s:&str)->Option<u32>{
    let s=s.trim();let suffix=[" max snowballs"," per collect","% hit chance","s collect cooldown"][i];
    let n=num(s.strip_suffix(suffix)?)?;
    (n<=100_000&&(if i==2{n<=100}else{n>0})).then_some(n)
}
pub fn parse_shop(fields:&[(String,String)],footer:&str)->Option<Shop>{
    if fields.len()!=4||footer.len()>2048{return None;}
    let footer=plain(footer);let coins=num(footer.trim().strip_prefix("You have ")?.split_once(" coins")?.0)?;
    let mut shop=Shop{coins,levels:[(0,0);4],current:[0;4],offers:Vec::new()};
    for (i,name) in NAMES.iter().enumerate(){
        let mut f=fields.iter().filter(|(k,_)|k.contains(*name));
        let (key,body)=f.next()?;if f.next().is_some()||key.len()>512||body.len()>2048{return None;}
        let key=plain(key);let tail=key.split_once(*name)?.1.trim().strip_prefix("(Lv")?.trim().strip_suffix(')')?;
        let (a,b)=tail.split_once('/')?;let (n,m)=(num(a)?,num(b)?);
        if m==0||m>10||n>m{return None;}
        shop.levels[i]=(n,m);
        let body=plain(body);let mut now=body.lines().filter_map(|l|l.trim().strip_prefix("Now:"));
        let a=value(i,now.next()?)?;if now.next().is_some(){return None;}shop.current[i]=a;
        let mut next=body.lines().filter_map(|l|l.trim().strip_prefix("Next:"));
        if n==m{if next.next().is_some(){return None;}continue;}
        let (v,c)=next.next()?.trim().rsplit_once(" for ")?;
        if next.next().is_some(){return None;}
        let v=value(i,v)?;let cost=num(c.trim().strip_suffix('🪙')?)?;
        if cost==0||(if i==3{v>=a}else{v<=a}){return None;}
        shop.offers.push(Offer{index:i,value:v,cost});
    }
    Some(shop)
}
impl Shop{
    pub fn input(&self,s:&Stats)->Option<Input>{
        if self.levels!=s.upgrades||self.current[0]!=s.capacity||self.current[2]!=s.chance||self.current[3]!=s.cooldown||s.balls>s.capacity{return None;}
        Some(Input{current:self.current,balls:s.balls,coins:s.coins,offers:self.offers.clone()})
    }
}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Projection{pub throws:u32,pub hits:f64,pub earned:f64}
pub fn project(p:[u32;4],mut balls:u32,scenario:Scenario)->Projection{
    let (mut time,mut collect_at,mut throw_at,mut throws)=(0,0,0,0);
    while time<scenario.horizon{
        match next_gameplay(time,throw_at,collect_at,balls,p[0],1,scenario.horizon){
            Some(GameplayAction::Throw(at))=>{balls-=1;throws+=1;throw_at=at+scenario.interval;time=at+scenario.gap;}
            Some(GameplayAction::Collect(at))=>{balls+=p[1].min(p[0]-balls);collect_at=at+p[3];time=at+scenario.gap;}
            None=>break,
        }
    }
    let chance=f64::from(p[2])/100.0;
    Projection{throws,hits:f64::from(throws)*chance,earned:f64::from(throws)*(3.0+7.0*chance)}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Trial{pub hits:u32,pub misses:u32,pub coins:u64,pub purchases:usize,pub balls:u32,pub earned:u64,pub spent:u64,pub gathered:u32}
fn trial(input:&Input,seq:&[Offer],scenario:Scenario,mut seed:u32)->Trial{
    let mut p=input.current;let (mut time,mut collect_at,mut throw_at)=(0,0,0);
    let mut r=Trial{hits:0,misses:0,coins:u64::from(input.coins),purchases:0,balls:input.balls,earned:0,spent:0,gathered:0};
    while time<scenario.horizon{
        if let Some(o)=seq.get(r.purchases).filter(|o|r.coins>=u64::from(o.cost)){
            r.coins-=u64::from(o.cost);r.spent+=u64::from(o.cost);p[o.index]=o.value;
            r.purchases+=1;time+=scenario.gap;continue;
        }
        match next_gameplay(time,throw_at,collect_at,r.balls,p[0],1,scenario.horizon){
            Some(GameplayAction::Throw(at))=>{
                r.balls-=1;
                let reward=if roll_hit(&mut seed,p[2]){r.hits+=1;10}else{r.misses+=1;3};
                r.coins+=reward;r.earned+=reward;throw_at=at+scenario.interval;time=at+scenario.gap;
            }
            Some(GameplayAction::Collect(at))=>{
                let add=p[1].min(p[0]-r.balls);r.balls+=add;r.gathered+=add;collect_at=at+p[3];time=at+scenario.gap;
            }
            None=>break,
        }
    }
    r
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Sample{pub hits:u64,pub coins:u64,pub p10:u32,pub p90:u32,pub completed:u32,pub count:u32}
impl Sample{
    pub fn mean_hits(&self)->f64{self.hits as f64/f64::from(self.count)}
    pub fn mean_coins(&self)->f64{self.coins as f64/f64::from(self.count)}
}
fn samples(i:&Input,seq:&[Offer],scenario:Scenario,count:u32,offset:u32)->Sample{
    let mut s=Sample{hits:0,coins:0,p10:0,p90:0,completed:0,count};
    let mut hits=Vec::with_capacity(count as usize);
    for j in 0..count{
        let r=trial(i,seq,scenario,(offset+j+1).wrapping_mul(2654435761));
        s.hits+=u64::from(r.hits);s.coins+=r.coins;hits.push(r.hits);
        s.completed+=u32::from(r.purchases==seq.len());
    }
    hits.sort_unstable();s.p10=hits[((count-1)/10) as usize];s.p90=hits[((count-1)*9/10) as usize];s
}
fn orders(offers:&[Offer])->Vec<Vec<Offer>>{
    fn visit(prefix:&mut Vec<Offer>,remaining:&[Offer],out:&mut Vec<Vec<Offer>>){
        for j in 0..remaining.len(){
            prefix.push(remaining[j]);out.push(prefix.clone());
            let rest:Vec<_>=remaining.iter().enumerate().filter(|(k,_)|*k!=j).map(|(_,x)|*x).collect();
            visit(prefix,&rest,out);prefix.pop();
        }
    }
    let mut out=vec![vec![]];visit(&mut Vec::new(),offers,&mut out);out
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Multi{pub sequence:Vec<Offer>,pub baseline:Sample,pub result:Sample}
fn evaluate_scenario(i:&Input,sequences:&[Vec<Offer>],scenario:Scenario)->Multi{
    let mut best=&sequences[0];let mut score=samples(i,best,scenario,16,0);
    for seq in &sequences[1..]{
        let s=samples(i,seq,scenario,16,0);
        if (s.hits,s.coins,std::cmp::Reverse(seq.len()))>(score.hits,score.coins,std::cmp::Reverse(best.len())){best=seq;score=s;}
    }
    Multi{sequence:best.clone(),baseline:samples(i,&[],scenario,64,100000),result:samples(i,best,scenario,64,100000)}
}
pub fn multi(i:&Input,timing:Timing)->[Multi;3]{
    let sequences=orders(&i.offers);
    timing.scenarios().map(|scenario|evaluate_scenario(i,&sequences,scenario))
}
/// Bounded cache: exactly one validated model input and the latest three
/// scenarios. Reuse by complete Scenario equality, never by column alone.
#[derive(Clone,Debug)]
pub struct ModelCache{input:Input,scenarios:[Scenario;3],results:[Multi;3]}
impl ModelCache{
    pub fn evaluate(cache:&mut Option<Self>,i:&Input,timing:Timing)->[Multi;3]{
        let scenarios=timing.scenarios();
        if let Some(old)=cache.as_ref().filter(|old|old.input==*i){
            if old.scenarios==scenarios{return old.results.clone();}
            let mut sequences=None;
            let results=std::array::from_fn(|j|{
                if let Some(index)=old.scenarios.iter().position(|s|*s==scenarios[j]){
                    old.results[index].clone()
                }else{
                    evaluate_scenario(i,sequences.get_or_insert_with(||orders(&i.offers)),scenarios[j])
                }
            });
            *cache=Some(Self{input:i.clone(),scenarios,results:results.clone()});
            results
        }else{
            let results=multi(i,timing);
            *cache=Some(Self{input:i.clone(),scenarios,results:results.clone()});
            results
        }
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    fn fields()->Vec<(String,String)>{
        [("🎒 Bigger Pockets (Lv 5/10)","Carry\nNow: 20 max snowballs\nNext: 23 max snowballs for **152** 🪙"),
         ("🪣 Snow Shovel (Lv 3/5)","Scoop\nNow: 4 per collect\nNext: 5 per collect for **175** 🪙"),
         ("🎯 Aim Training (Lv 1/10)","Hit\nNow: 54% hit chance\nNext: 58% hit chance for **40** 🪙"),
         ("🧤 Warm Mittens (Lv 0/5)","Collect\nNow: 30s collect cooldown\nNext: 26s collect cooldown for **40** 🪙")]
        .into_iter().map(|(k,v)|(k.into(),v.into())).collect()
    }
    fn stats()->Stats{Stats{balls:8,capacity:20,coins:216,hits:53,misses:52,times_hit:2,collected:110,chance:54,cooldown:30,upgrades:[(5,10),(3,5),(1,10),(0,5)]}}
    fn shop()->Shop{parse_shop(&fields(),"You have 216 coins · Buy with /upgrade item:...").unwrap()}
    fn input()->Input{shop().input(&stats()).unwrap()}
    #[test]fn quote_and_presentation_helpers(){
        use crate::core::{Outcome,Response,Tracker};
        let mut t=Tracker::default();
        assert_eq!(t.apply(1,1,Response::Stats(stats())),Outcome::StatsAccepted);
        let q=Response::ShopQuote(shop());
        assert_eq!(t.apply(2,2,q.clone()),Outcome::ShopObserved);
        assert_eq!(t.apply(2,2,q),Outcome::Duplicate);
        assert_eq!(t.duplicates,1);assert!(t.stale.is_none());
        assert_eq!(t.state,Some(stats()));
        assert_eq!(effect(0,20),"20 max snowballs");
        assert_eq!(effect(1,4),"4 per collect");
        assert_eq!(effect(2,54),"54% hit chance");
        assert_eq!(effect(3,30),"30s collect cooldown");
        let sample=Sample{hits:20,coins:100,p10:0,p90:0,completed:2,count:2};
        assert_eq!(sample.mean_hits(),10.0);assert_eq!(sample.mean_coins(),50.0);
    }
    #[test]fn shared_scheduler_preserves_boundaries_and_original_probability(){
        use GameplayAction::*;
        assert_eq!(next_gameplay(0,0,0,1,5,1,10),Some(Throw(0)));
        assert_eq!(next_gameplay(0,0,0,0,5,1,10),Some(Collect(0)));
        assert_eq!(next_gameplay(2,6,3,4,5,4,10),Some(Throw(6)));
        assert_eq!(next_gameplay(2,6,3,4,5,1,10),Some(Collect(3)));
        assert_eq!(next_gameplay(10,0,0,1,5,1,10),None);
        // Exhaust the only potentially different RNG points: the integer
        // seed immediately around each percent threshold, plus endpoints.
        for chance in 0..=100{
            let edge=((1u64<<32)*u64::from(chance))/100;
            for x in [0,u64::from(u32::MAX),edge.saturating_sub(1),edge,edge.saturating_add(1)]{
                let Ok(next)=u32::try_from(x) else{continue;};
                // Modular inverse of the odd LCG multiplier.
                let mut seed=next.wrapping_sub(1013904223).wrapping_mul(4276115653);
                let old=f64::from(next)/4294967296.0<f64::from(chance)/100.0;
                let hit=roll_hit(&mut seed,chance);
                assert_eq!(seed,next);assert_eq!(hit,old);
            }
        }
        let mut i=input();i.offers[0].cost=1;i.offers[0].value=27;
        let r=trial(&i,&i.offers[..1],Timing::DEFAULT.scenarios()[0],42);
        assert_eq!(r.purchases,1);assert_eq!(r.spent,1);
        assert_eq!(i.balls+r.gathered,r.balls+r.hits+r.misses);
    }
    #[test]fn shop_fixture(){let s=shop();assert_eq!(s.current,[20,4,54,30]);assert_eq!(s.offers.len(),4);assert_eq!(s.coins,216);}
    #[test]fn invalid_shop(){let mut f=fields();f[3].1=f[3].1.replace("26s","35s");assert!(parse_shop(&f,"You have 216 coins").is_none());let mut f=fields();f[0].1=f[0].1.replace("152","0");assert!(parse_shop(&f,"You have 216 coins").is_none());}
    #[test]fn mismatch(){let mut s=stats();s.capacity=23;assert!(shop().input(&s).is_none());s=stats();s.coins=250;assert_eq!(shop().input(&s).unwrap().coins,250);}
    #[test]fn maxed(){let mut f=fields();f[0]=("Bigger Pockets (Lv 10/10)".into(),"Now: 35 max snowballs\nMAX".into());assert_eq!(parse_shop(&f,"You have 216 coins").unwrap().offers.len(),3);}
    #[test]fn order_count(){let i=input();assert_eq!(orders(&i.offers).len(),65);assert_eq!(orders(&[]).len(),1);}
    #[test]fn js_projection(){let i=input();let r=Timing::DEFAULT.scenarios().map(|t|project(i.current,i.balls,t));assert_eq!(r.map(|p|p.throws),[488,360,240]);assert!((r[0].earned-3308.64).abs()<1e-8);}
    #[test]fn js_monte_carlo(){let r=multi(&input(),Timing::DEFAULT);assert_eq!(r[0].sequence.iter().map(|o|o.index).collect::<Vec<_>>(),vec![1,2,0,3]);assert_eq!(r[1].sequence[0].index,2);assert_eq!(r[2].sequence[0].index,2);
        assert_eq!(r.each_ref().map(|x|x.result.hits),[25647,13331,8903]);
        assert_eq!(r.each_ref().map(|x|x.baseline.hits),[16812,12389,8263]);
        assert_eq!(r.each_ref().map(|x|x.result.coins),[300376,173701,119665]);
        assert_eq!(r.each_ref().map(|x|(x.result.p10,x.result.p90)),[(384,416),(197,218),(128,149)]);
        assert!(r.iter().all(|x|x.result.completed==64));
    }
    #[test]fn deterministic_probability_endpoints_match_projection(){
        let mut i=input();i.offers.clear();
        for chance in [0,100]{
            i.current[2]=chance;
            for scenario in Timing::DEFAULT.scenarios(){
                let p=project(i.current,i.balls,scenario);
                let r=trial(&i,&[],scenario,42);
                assert_eq!(r.hits+r.misses,p.throws);
                assert_eq!(f64::from(r.hits),p.hits);
                assert_eq!(r.earned as f64,p.earned);
                assert_eq!(r.coins,u64::from(i.coins)+r.earned);
            }
        }
    }
    #[test]fn conservation(){let i=input();for seq in orders(&i.offers){for scenario in Timing::DEFAULT.scenarios(){for seed in [0,1,42,u32::MAX]{let r=trial(&i,&seq,scenario,seed);assert_eq!(u64::from(i.coins)+r.earned,r.coins+r.spent);assert_eq!(i.balls+r.gathered,r.balls+r.hits+r.misses);assert!(r.purchases<=seq.len());}}}}
    #[test]fn timing_bounds_and_independent_columns(){
        let mut timing=Timing::DEFAULT;
        timing.adjust(0,i32::MIN);timing.adjust(2,i32::MAX);timing.adjust(3,1);
        assert_eq!(timing.intervals(),[3,10,60]);
        timing.adjust(1,1);assert_eq!(timing.intervals(),[3,11,60]);
        assert_eq!(Timing::DEFAULT.intervals(),[5,10,15]);
    }
    #[test]fn custom_timing_shared_by_both_models(){
        let mut i=input();i.offers.clear();let mut timing=Timing::DEFAULT;
        timing.adjust(0,2);timing.adjust(1,1);timing.adjust(2,5);
        let results=multi(&i,timing);
        for (j,scenario) in timing.scenarios().into_iter().enumerate(){
            let expected=project(i.current,i.balls,scenario).throws;
            for seed in [0,42,u32::MAX]{
                let r=trial(&i,&[],scenario,seed);
                assert_eq!(expected,r.hits+r.misses);
                assert_eq!(i.balls+r.gathered,r.balls+r.hits+r.misses);
            }
            assert_eq!(results[j].baseline,samples(&i,&[],scenario,64,100000));
            assert_eq!(results[j].baseline,results[j].result);
        }
    }
    #[test]fn cache_matches_uncached_after_interval_and_input_changes(){
        let mut i=input();let mut cache=None;let mut timing=Timing::DEFAULT;
        let first=ModelCache::evaluate(&mut cache,&i,timing);
        assert_eq!(first,multi(&i,timing));
        assert_eq!(ModelCache::evaluate(&mut cache,&i,timing),first);
        timing.adjust(0,1);
        let changed=ModelCache::evaluate(&mut cache,&i,timing);
        assert_eq!(changed,multi(&i,timing));
        assert_eq!((&changed[1],&changed[2]),(&first[1],&first[2]));
        i.coins+=100;
        assert_eq!(ModelCache::evaluate(&mut cache,&i,timing),multi(&i,timing));
        i.balls-=1;
        assert_eq!(ModelCache::evaluate(&mut cache,&i,timing),multi(&i,timing));
    }
    #[test]fn cache_reuses_complete_scenario_not_column_position(){
        let i=input();let mut cache=None;
        let first=ModelCache::evaluate(&mut cache,&i,Timing::DEFAULT);
        let mut timing=Timing::DEFAULT;timing.adjust(0,5);timing.adjust(1,-5);
        let changed=ModelCache::evaluate(&mut cache,&i,timing);
        assert_eq!(changed,[first[1].clone(),first[0].clone(),first[2].clone()]);
        assert_eq!(cache.as_ref().unwrap().scenarios,timing.scenarios());
    }
    #[test]fn multi_level_evaluator_matches_original_for_single_level_sequences(){
        use crate::progression::{Start,Scenario as ProgressionScenario,simulate};
        let i=input();
        let start=Start::hypothetical([5,3,1,0],i.balls,i.coins).unwrap();
        for seq in orders(&i.offers) {
            let plan:Vec<_>=seq.iter().map(|o|o.index).collect();
            for scenario in Timing::DEFAULT.scenarios() {
                let s=ProgressionScenario::new(scenario.interval,scenario.horizon).unwrap();
                for seed in [0,1,42,u32::MAX] {
                    let old=trial(&i,&seq,scenario,seed);
                    let new=simulate(start,&plan,s,seed).unwrap();
                    assert_eq!((new.hits,new.misses,new.coins,new.purchases,new.balls,new.earned,new.spent,new.gathered),
                        (old.hits,old.misses,old.coins,old.purchases,old.balls,old.earned,old.spent,old.gathered));
                }
            }
        }
    }
    #[test]fn empty_offers(){let mut i=input();i.offers.clear();for r in multi(&i,Timing::DEFAULT){assert!(r.sequence.is_empty());assert_eq!(r.baseline,r.result);}}
}
