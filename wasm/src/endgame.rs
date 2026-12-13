//! Reference MAX projection and optional retained receipt-span comparison.
//! No host calls, storage changes, inferred history, or outgoing actions.
use crate::catalog::{self,CAPS,RemainingError};
use crate::core::Tracker;
use crate::economy::{Shop,OBSERVED_THROW_COOLDOWN,MAX_INTERVAL};
use crate::history::Quote;
use crate::journal::{Journal,Entry,Event,LIMIT};
use crate::progression::{self,CollectPolicy,Start,Scenario};

/// Reference-only local controls, never persisted or linked to account
/// inventory. A user can explicitly copy a compatible current inventory.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Settings {
    interval:u32,
    horizon_index:usize,
    balls:u32,
    collect_policy:CollectPolicy,
}
impl Settings {
    pub const HORIZONS:[u32;6]=[900,1800,3600,10800,21600,43200];
    pub const DEFAULT:Self=Self{interval:5,horizon_index:2,balls:35,collect_policy:CollectPolicy::AnySpace};
    pub fn interval(self)->u32{self.interval}
    pub fn horizon(self)->u32{Self::HORIZONS[self.horizon_index]}
    pub fn balls(self)->u32{self.balls}
    pub fn adjust_interval(&mut self,delta:i32){
        self.interval=self.interval.saturating_add_signed(delta)
            .clamp(OBSERVED_THROW_COOLDOWN,MAX_INTERVAL);
    }
    pub fn select_horizon(&mut self,seconds:u32){
        if let Ok(index)=Self::HORIZONS.binary_search(&seconds){self.horizon_index=index;}
    }
    pub fn adjust_horizon(&mut self,delta:i32){
        self.horizon_index=self.horizon_index.saturating_add_signed(delta as isize)
            .min(Self::HORIZONS.len()-1);
    }
    pub fn adjust_balls(&mut self,delta:i32){
        self.balls=self.balls.saturating_add_signed(delta)
            .min(catalog::reference_effect(0,CAPS[0]).expect("reference capacity"));
    }
    pub fn copy_inventory(&mut self,balls:u32)->bool{
        if balls>catalog::reference_effect(0,CAPS[0]).expect("reference capacity"){return false;}
        self.balls=balls;true
    }
    pub fn collect_policy(self)->CollectPolicy{self.collect_policy}
    pub fn set_collect_policy(&mut self,policy:CollectPolicy){self.collect_policy=policy;}
    pub fn project(self)->Projection{
        reference_max_with_policy(self.balls(),self.interval(),self.horizon(),self.collect_policy)
            .expect("validated controls")
    }
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Projection {
    pub horizon:u32,
    pub interval:u32,
    pub starting_balls:u32,
    pub collect_policy:CollectPolicy,
    pub throws:u32,
    pub collects:u32,
    pub gathered:u32,
    pub ending_balls:u32,
    /// Expected counts/coins in hundredths, not an actual RNG outcome.
    pub expected_hits_x100:u64,
    pub expected_coins_x100:u64,
    pub actions:u32,
}

impl Projection {
    /// Normalize using this projection's own modeled duration, not a
    /// receipt window rounded differently or the user's selected horizon.
    pub fn throws_per_hour(self)->f64{f64::from(self.throws)*3600.0/f64::from(self.horizon)}
    pub fn hits_per_hour(self)->f64{self.expected_hits_x100 as f64*36.0/f64::from(self.horizon)}
    pub fn coins_per_hour(self)->f64{self.expected_coins_x100 as f64*36.0/f64::from(self.horizon)}
}

/// Available independently of any account, history, or current shop.
/// Validated reference MAX effects and the existing shared scheduler.
/// With no purchases, throw count is independent of RNG/coins; one run
/// gives exact action counts within the model and expected rewards.
#[cfg(test)]
pub fn reference_max(balls:u32,interval:u32,horizon:u32)->Option<Projection> {
    reference_max_with_policy(balls,interval,horizon,CollectPolicy::AnySpace)
}
pub fn reference_max_with_policy(balls:u32,interval:u32,horizon:u32,policy:CollectPolicy)->Option<Projection> {
    let start=Start::hypothetical(CAPS,balls,0)?;
    let scenario=Scenario::new(interval,horizon)?.with_collect_policy(policy);
    let out=progression::simulate(start,&[],scenario,0).ok()?;
    let throws=out.hits+out.misses;
    let chance=u64::from(catalog::reference_effect(2,CAPS[2])?);
    Some(Projection{horizon,interval,starting_balls:balls,collect_policy:policy,throws,
        collects:out.collects,gathered:out.gathered,ending_balls:out.balls,
        expected_hits_x100:u64::from(throws)*chance,
        expected_coins_x100:u64::from(throws)*(300+7*chance),
        actions:out.actions})
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ObservationError {
    NoFreshStats,
    NotMax,
    ReferenceConflict(RemainingError),
    NoJournal,
    WrongAccount,
    InconsistentJournal,
    JournalGap,
    InsufficientSample,
    InvalidInterval,
}
/// In-memory only: a known failed retention in the current live segment
/// cannot be forgotten by the next successful append. New verified
/// segments are independent. This cannot detect unseen gateway events.
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct Coverage { lost_segment:Option<u64> }
impl Coverage {
    pub const fn new()->Self{Self{lost_segment:None}}
    pub fn record(&mut self,segment:u64,retained:bool){
        if segment!=0&&!retained{self.lost_segment=Some(segment);}
    }
    pub fn check(self,segment:u64)->Result<(),ObservationError>{
        if self.lost_segment==Some(segment){Err(ObservationError::JournalGap)}else{Ok(())}
    }
}
pub const MAX_WINDOW_MS:u64=3_600_000;
pub const MIN_SPAN_MS:u64=60_000;
pub const MIN_THROWS:u32=10;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Observed {
    pub first_ms:u64,
    pub last_ms:u64,
    pub span_ms:u64,
    /// The anchor supplies post-event state, not another counted action.
    pub starting_balls:u32,
    pub ending_balls:u32,
    pub events:u32,
    pub hits:u32,
    pub misses:u32,
    pub earned:u64,
    pub collects:u32,
    pub gathered:u32,
    pub collect_cooldowns:u32,
    pub throw_cooldowns:u32,
    pub empty:u32,
    /// Largest gap between adjacent retained receipts, not proven idle time.
    pub longest_receipt_gap_ms:u64,
    /// False when the current matching shop did not check shovel yield.
    pub shovel_checked:bool,
}
impl Observed {
    pub fn throws(self)->u32 { self.hits+self.misses }
    pub fn hits_per_hour(self)->f64 { f64::from(self.hits)*3_600_000.0/self.span_ms as f64 }
    pub fn coins_per_hour(self)->f64 { self.earned as f64*3_600_000.0/self.span_ms as f64 }
    pub fn throws_per_hour(self)->f64 { f64::from(self.throws())*3_600_000.0/self.span_ms as f64 }
    pub fn hit_rate_pct(self)->f64 { 100.0*f64::from(self.hits)/f64::from(self.throws()) }
}

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Comparison {
    pub observed:Observed,
    /// Same initial inventory, selected interval and rounded-up observed
    /// receipt span. Initial model cooldowns are assumed ready.
    pub reference:Projection,
    /// Ratios of hourly rates; may exceed 100%. Never label as a hard cap.
    pub throw_rate_pct:f64,
    pub hit_rate_pct_of_model:f64,
    pub coin_rate_pct:f64,
}

fn entry_compatible(e:&Entry,capacity:u32,chance:u32)->bool {
    e.time>0 && e.segment>0 && e.message>=e.segment &&
        e.capacity==capacity && e.chance==chance && e.balls<=capacity
}

/// Use only the latest retained suffix of the live verified segment,
/// after its last purchase and after the last clock rollback, bounded by
/// the last receipt (not now). The anchor is excluded from counts. Gaps
/// inside this span remain in the denominator; do not infer active time.
/// A retained suffix is not a full historical session or a lifetime rate.
pub fn observe_max(account:u64,t:&Tracker,journal:Option<&Journal>,
    shop:Option<&Shop>,saved:&[Quote])->Result<Observed,ObservationError>
{
    use ObservationError::*;
    let s=t.state.as_ref().filter(|_|t.stale.is_none() && t.segment!=0)
        .ok_or(NoFreshStats)?;
    if s.upgrades.iter().any(|(level,cap)|level!=cap) { return Err(NotMax); }
    let (_,source)=Start::from_observed(s,shop,saved).map_err(ReferenceConflict)?;
    let j=journal.ok_or(NoJournal)?;
    if account==0 || j.account!=account { return Err(WrongAccount); }
    if j.entries.len()>LIMIT { return Err(InconsistentJournal); }
    let last=j.entries.last().ok_or(InsufficientSample)?;
    if last.segment!=t.segment || last.coins!=s.coins || last.balls!=s.balls ||
        !entry_compatible(last,s.capacity,s.chance) {
        return Err(InconsistentJournal);
    }
    let cutoff=last.time.saturating_sub(MAX_WINDOW_MS);
    // Keep the most recent monotonic, same-segment rows in the window.
    // Last purchase itself may serve as a post-purchase anchor.
    let mut at=j.entries.len()-1;
    while at>0 {
        let cur=&j.entries[at];
        let prev=&j.entries[at-1];
        if matches!(cur.event,Event::Purchase{..}) || prev.segment!=t.segment ||
            prev.time>cur.time || prev.time<cutoff { break; }
        at-=1;
    }
    let rows=&j.entries[at..];
    let first=&rows[0];
    if !entry_compatible(first,s.capacity,s.chance) { return Err(InconsistentJournal); }
    let span=last.time-first.time;
    let mut out=Observed{first_ms:first.time,last_ms:last.time,span_ms:span,
        starting_balls:first.balls,ending_balls:last.balls,events:0,hits:0,misses:0,
        earned:0,collects:0,gathered:0,collect_cooldowns:0,throw_cooldowns:0,empty:0,
        longest_receipt_gap_ms:0,shovel_checked:source.shovel_checked};
    let yield_max=catalog::reference_effect(1,CAPS[1]).expect("reference cap");
    for w in rows.windows(2) {
        let (a,b)=(&w[0],&w[1]);
        if !entry_compatible(b,s.capacity,s.chance) || b.message<=a.message ||
            b.segment!=t.segment || b.time<a.time { return Err(InconsistentJournal); }
        let (balls,coins)=match b.event {
            Event::Hit|Event::Miss=>{
                let hit=b.event==Event::Hit;
                let reward=if hit {10} else {3};
                out.hits+=u32::from(hit);out.misses+=u32::from(!hit);
                out.earned+=u64::from(reward);
                (a.balls.checked_sub(1),a.coins.checked_add(reward))
            }
            Event::Collect(n)=>{
                if n==0 || n>yield_max { return Err(InconsistentJournal); }
                out.collects+=1;out.gathered+=n;
                (a.balls.checked_add(n),Some(a.coins))
            }
            Event::CollectCooldown=>{out.collect_cooldowns+=1;(Some(a.balls),Some(a.coins))}
            Event::ThrowCooldown=>{out.throw_cooldowns+=1;(Some(a.balls),Some(a.coins))}
            Event::Empty=>{
                if a.balls!=0 { return Err(InconsistentJournal); }
                out.empty+=1;(Some(a.balls),Some(a.coins))
            }
            Event::Snapshot=>(Some(a.balls),Some(a.coins)),
            Event::Purchase{..}=>return Err(InconsistentJournal),
        };
        if (balls,coins)!=(Some(b.balls),Some(b.coins)) { return Err(InconsistentJournal); }
        out.events+=1;
        out.longest_receipt_gap_ms=out.longest_receipt_gap_ms.max(b.time-a.time);
    }
    // Reject a journal that claims more than the live segment counters.
    if out.hits>t.review.hits || out.misses>t.review.misses ||
        out.collects>t.review.collections || out.gathered>t.review.collected ||
        out.earned>u64::from(t.review.coins) { return Err(InconsistentJournal); }
    if span<MIN_SPAN_MS || out.throws()<MIN_THROWS { return Err(InsufficientSample); }
    Ok(out)
}

/// Host entry: separate reference conflict and known journal retention
/// failure from an ordinary insufficient sample. No disk durability claim.
pub fn observe_with_evidence(account:u64,t:&Tracker,journal:Option<&Journal>,
    shop:Option<&Shop>,saved:&[Quote],evidence:catalog::ShopEvidence,coverage:Coverage)
    ->Result<Observed,ObservationError>
{
    if t.state.is_none()||t.stale.is_some()||t.segment==0{return Err(ObservationError::NoFreshStats);}
    evidence.check().map_err(ObservationError::ReferenceConflict)?;
    coverage.check(t.segment)?;
    observe_max(account,t,journal,shop,saved)
}
#[cfg(test)]
pub fn compare(observed:Observed,interval:u32)->Result<Comparison,ObservationError> {
    compare_with_policy(observed,interval,CollectPolicy::AnySpace)
}
pub fn compare_with_policy(observed:Observed,interval:u32,policy:CollectPolicy)->Result<Comparison,ObservationError> {
    use ObservationError::*;
    if !(OBSERVED_THROW_COOLDOWN..=MAX_INTERVAL).contains(&interval) {
        return Err(InvalidInterval);
    }
    // Validate denominator even if a future caller constructs a raw fixture.
    if observed.span_ms<MIN_SPAN_MS || observed.span_ms>MAX_WINDOW_MS ||
        observed.throws()<MIN_THROWS { return Err(InsufficientSample); }
    let seconds=observed.span_ms.div_ceil(1000) as u32;
    let reference=reference_max_with_policy(observed.starting_balls,interval,seconds,policy)
        .ok_or(InconsistentJournal)?;
    if reference.throws==0 || reference.expected_hits_x100==0 ||
        reference.expected_coins_x100==0 { return Err(InsufficientSample); }
    let scale=f64::from(seconds)*1000.0/observed.span_ms as f64;
    let throws=100.0*scale*f64::from(observed.throws())/f64::from(reference.throws);
    let hits=10_000.0*scale*f64::from(observed.hits)/reference.expected_hits_x100 as f64;
    let coins=10_000.0*scale*observed.earned as f64/reference.expected_coins_x100 as f64;
    Ok(Comparison{observed,reference,throw_rate_pct:throws,
        hit_rate_pct_of_model:hits,coin_rate_pct:coins})
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{Stats,Response};
    use crate::economy::GAP;

    fn stats()->Stats {
        Stats{balls:35,capacity:35,coins:1000,hits:0,misses:0,times_hit:0,collected:0,
            chance:90,cooldown:10,upgrades:[(10,10),(5,5),(10,10),(5,5)]}
    }
    fn fixture()->(Tracker,Journal) {
        let mut t=Tracker::default(); let mut j=Journal::new(42);
        let outcome=t.apply(1,1,Response::Stats(stats()));
        assert!(j.push(Entry::accepted(&t,Event::Snapshot,outcome,1,1000).unwrap()));
        for i in 0..12u64 {
            let id=i+2;
            let hit=i<10;
            let r=Response::Throw{hit,reward:if hit{10}else{3},left:34-i as u32};
            let outcome=t.apply(id,id,r);
            assert!(j.push(Entry::accepted(&t,if hit{Event::Hit}else{Event::Miss},
                outcome,id,1000+(i+1)*6000).unwrap()));
        }
        (t,j)
    }

    #[test]
    fn known_neutral_receipt_loss_is_not_hidden_by_later_success(){
        let (mut t,j)=fixture();
        let mut coverage=Coverage::new();
        let evidence=catalog::ShopEvidence::new();
        assert!(observe_with_evidence(42,&t,Some(&j),None,&[],evidence,coverage).is_ok());
        // A missing state-neutral receipt need not affect inventory/balance.
        coverage.record(t.segment,false);
        coverage.record(t.segment,true);
        assert!(observe_max(42,&t,Some(&j),None,&[]).is_ok());
        assert_eq!(observe_with_evidence(42,&t,Some(&j),None,&[],evidence,coverage),
            Err(ObservationError::JournalGap));
        let old=t.segment;let mut next=t.state.clone().unwrap();next.coins+=1;
        t.apply(14,14,Response::Stats(next));
        assert_ne!(t.segment,old);
        assert_eq!(coverage.check(t.segment),Ok(()));
        assert_eq!(coverage.check(old),Err(ObservationError::JournalGap));
        assert_eq!(Coverage::new().check(old),Ok(()));
        assert!(reference_max(35,5,3600).is_some());
    }

    #[test]
    fn known_shop_mismatch_blocks_personal_not_hypothetical_projection(){
        let (t,j)=fixture();
        let mut evidence=catalog::ShopEvidence::new();
        let s=t.state.as_ref().unwrap();
        let mut q=Shop{coins:s.coins,levels:s.upgrades,current:[35,7,90,10],offers:vec![]};
        evidence.observe(Some(s),&q);
        assert_eq!(observe_with_evidence(42,&t,Some(&j),None,&[],evidence,Coverage::new()),
            Err(ObservationError::ReferenceConflict(RemainingError::Effects)));
        assert!(reference_max(35,5,3600).is_some());
        q.current[1]=6;evidence.observe(Some(s),&q);
        assert!(observe_with_evidence(42,&t,Some(&j),Some(&q),&[],evidence,Coverage::new()).is_ok());
    }

    #[test]
    fn endgame_policy_is_explicit_and_personal_comparison_uses_same_rule(){
        let mut s=Settings::DEFAULT;
        s.adjust_interval(-2);
        let old=s.project();
        s.set_collect_policy(CollectPolicy::FullYield);
        let full=s.project();
        assert_eq!((old.throws,old.collects),(1080,360));
        assert_eq!((full.throws,full.collects),(1137,189));
        assert_eq!(full.expected_coins_x100,1_057_410);
        assert_eq!(full.collect_policy,CollectPolicy::FullYield);
        let (t,j)=fixture();
        let observed=observe_max(42,&t,Some(&j),None,&[]).unwrap();
        let c=compare_with_policy(observed,3,s.collect_policy()).unwrap();
        assert_eq!(c.observed,observed);
        assert_eq!(c.reference,reference_max_with_policy(observed.starting_balls,3,
            observed.span_ms.div_ceil(1000) as u32,CollectPolicy::FullYield).unwrap());
        assert_eq!(Settings::DEFAULT.collect_policy(),CollectPolicy::AnySpace);
    }

    #[test]
    fn controls_are_bounded_and_reference_independent(){
        let mut s=Settings::DEFAULT;
        assert_eq!((s.interval(),s.horizon(),s.balls()),(5,3600,35));
        assert_eq!(s.project(),reference_max(35,5,3600).unwrap());
        s.adjust_interval(i32::MIN);s.adjust_horizon(i32::MIN);s.adjust_balls(i32::MIN);
        assert_eq!((s.interval(),s.horizon(),s.balls()),(3,900,0));
        s.adjust_interval(i32::MAX);s.adjust_horizon(i32::MAX);s.adjust_balls(i32::MAX);
        assert_eq!((s.interval(),s.horizon(),s.balls()),(60,43200,35));
        assert!(!s.copy_inventory(36));assert_eq!(s.balls(),35);
        assert!(s.copy_inventory(17));assert_eq!(s.balls(),17);
        let p=s.project();assert_eq!(p.starting_balls,17);
        assert!(p.actions<=p.horizon.div_ceil(crate::economy::GAP));
    }

    #[test]
    fn rates_use_own_span_and_comparison_is_not_clamped(){
        let p=reference_max(35,5,3600).unwrap();
        assert_eq!((p.throws_per_hour(),p.hits_per_hour(),p.coins_per_hour()),(720.0,648.0,6696.0));
        let (t,mut j)=fixture();
        // Non-integer receipt span, model horizon rounded up.
        j.entries.last_mut().unwrap().time+=501;
        let observed=observe_max(42,&t,Some(&j),None,&[]).unwrap();
        let c=compare(observed,15).unwrap();
        assert_eq!(c.reference.horizon,73);
        assert_eq!(c.reference.starting_balls,observed.starting_balls);
        assert!(c.throw_rate_pct>100.0);
        for (ratio,actual,model) in [
            (c.throw_rate_pct,observed.throws_per_hour(),c.reference.throws_per_hour()),
            (c.hit_rate_pct_of_model,observed.hits_per_hour(),c.reference.hits_per_hour()),
            (c.coin_rate_pct,observed.coins_per_hour(),c.reference.coins_per_hour()),
        ]{assert!((ratio-100.0*actual/model).abs()<1e-8);}
        assert!((observed.hit_rate_pct()-100.0*10.0/12.0).abs()<1e-8);
    }

    #[test]
    fn known_max_hour_and_expected_rewards() {
        for (interval,throws) in [(3,1080),(5,720),(10,360),(15,240)] {
            let p=reference_max(35,interval,3600).unwrap();
            assert_eq!(p.throws,throws);
            assert_eq!(p.expected_hits_x100,u64::from(throws)*90);
            assert_eq!(p.expected_coins_x100,u64::from(throws)*930);
            assert_eq!(35+p.gathered-p.throws,p.ending_balls);
            assert_eq!(p.actions,p.throws+p.collects);
        }
    }

    #[test]
    fn max_projection_bounds_and_seed_independence() {
        assert!(reference_max(36,5,3600).is_none());
        assert!(reference_max(35,2,3600).is_none());
        assert!(reference_max(35,61,3600).is_none());
        assert!(reference_max(35,5,0).is_none());
        assert!(reference_max(35,5,progression::MAX_HORIZON+1).is_none());
        assert_eq!(reference_max(0,3,1).unwrap().throws,0);
        assert_eq!(reference_max(1,3,1).unwrap().throws,1);
        for balls in [0,1,6,35] {
            for interval in [3,5,10,15,60] {
                let p=reference_max(balls,interval,3600).unwrap();
                for seed in [42,u32::MAX] {
                    let x=progression::simulate(Start::hypothetical(CAPS,balls,0).unwrap(),
                        &[],Scenario::new(interval,3600).unwrap(),seed).unwrap();
                    assert_eq!((p.throws,p.collects,p.gathered,p.ending_balls),
                        (x.hits+x.misses,x.collects,x.gathered,x.balls));
                }
                assert!(p.actions<=3600u32.div_ceil(GAP));
            }
        }
    }

    #[test]
    fn observation_uses_anchor_and_elapsed_time_not_lifetime() {
        let (t,j)=fixture();
        let r=observe_max(42,&t,Some(&j),None,&[]).unwrap();
        assert_eq!((r.span_ms,r.hits,r.misses,r.earned,r.events),(72_000,10,2,106,12));
        assert_eq!((r.starting_balls,r.ending_balls,r.longest_receipt_gap_ms),(35,23,6000));
        assert!(!r.shovel_checked);
        assert_eq!(r.hits_per_hour(),500.0);
        assert_eq!(r.coins_per_hour(),5300.0);
        assert_eq!(r.throws_per_hour(),600.0);
        let c=compare(r,5).unwrap();
        assert_eq!(c.reference.horizon,72);
        assert!(c.throw_rate_pct>0.0 && c.coin_rate_pct>0.0);
        assert_eq!(compare(r,2),Err(ObservationError::InvalidInterval));
        // Last purchase is an anchor, never counted in observed earnings.
        let mut j=j;
        j.entries[2].event=Event::Purchase{index:3,cost:521};
        let r=observe_max(42,&t,Some(&j),None,&[]).unwrap();
        assert_eq!((r.span_ms,r.hits,r.misses,r.earned),(60_000,8,2,86));
    }

    #[test]
    fn observation_unavailable_independently_of_reference() {
        let (mut t,j)=fixture();
        assert_eq!(observe_max(42,&t,None,None,&[]),Err(ObservationError::NoJournal));
        assert_eq!(observe_max(99,&t,Some(&j),None,&[]),Err(ObservationError::WrongAccount));
        t.stale=Some("test");
        assert_eq!(observe_max(42,&t,Some(&j),None,&[]),Err(ObservationError::NoFreshStats));
        t.stale=None;
        t.state.as_mut().unwrap().upgrades[1].0=4;
        assert_eq!(observe_max(42,&t,Some(&j),None,&[]),Err(ObservationError::NotMax));
        t.state.as_mut().unwrap().upgrades[1].0=5;
        t.state.as_mut().unwrap().cooldown=11;
        assert_eq!(observe_max(42,&t,Some(&j),None,&[]),
            Err(ObservationError::ReferenceConflict(RemainingError::Effects)));
        assert!(reference_max(0,5,3600).is_some());
    }

    #[test]
    fn receipt_clock_boundaries_and_small_samples() {
        let (t,mut j)=fixture();
        // Rollback cuts off the prior history. The remaining span is short.
        j.entries[9].time=100;
        assert_eq!(observe_max(42,&t,Some(&j),None,&[]),Err(ObservationError::InsufficientSample));
        let (t,mut j)=fixture();
        // A retained gap is not deleted or called active time.
        for e in &mut j.entries[6..] { e.time+=120_000; }
        let r=observe_max(42,&t,Some(&j),None,&[]).unwrap();
        assert_eq!((r.span_ms,r.longest_receipt_gap_ms),(192_000,126_000));
        let (t,mut j)=fixture();
        for e in &mut j.entries[3..] { e.time+=MAX_WINDOW_MS; }
        assert_eq!(observe_max(42,&t,Some(&j),None,&[]),Err(ObservationError::InsufficientSample));
    }

    #[test]
    fn rejects_discontinuous_transitions_and_unmatched_tail() {
        let (t,mut j)=fixture();
        j.entries.remove(5);
        assert_eq!(observe_max(42,&t,Some(&j),None,&[]),Err(ObservationError::InconsistentJournal));
        let (t,mut j)=fixture();
        j.entries.pop();
        assert_eq!(observe_max(42,&t,Some(&j),None,&[]),Err(ObservationError::InconsistentJournal));
        let (t,mut j)=fixture();
        j.entries[5].chance=86;
        assert_eq!(observe_max(42,&t,Some(&j),None,&[]),Err(ObservationError::InconsistentJournal));
    }

    #[test]
    fn actual_last_upgrade_and_segment_reset_bound_observations() {
        use crate::core::Purchase;
        use crate::economy::Offer;
        let mut t=Tracker::default(); let mut j=Journal::new(42);
        let mut initial=stats();
        initial.upgrades[3].0=4;initial.cooldown=14;
        let outcome=t.apply(1,1,Response::Stats(initial.clone()));
        assert!(j.push(Entry::accepted(&t,Event::Snapshot,outcome,1,1000).unwrap()));
        // This throw must not enter the MAX sample.
        let outcome=t.apply(2,2,Response::Throw{hit:true,reward:10,left:34});
        assert!(j.push(Entry::accepted(&t,Event::Hit,outcome,2,7000).unwrap()));
        let current=t.state.as_ref().unwrap();
        let shop=Shop{coins:current.coins,levels:current.upgrades,current:[35,6,90,14],
            offers:vec![Offer{index:3,value:10,cost:521}]};
        let outcome=t.apply_with_shop(3,3,Response::Purchase(Purchase{
            index:3,level:5,from:14,to:10,balance:489}),Some(&shop));
        assert!(j.push(Entry::accepted(&t,Event::Purchase{index:3,cost:521},
            outcome,3,13000).unwrap()));
        for i in 0..10u64 {
            let id=i+4;
            let outcome=t.apply(id,id,Response::Throw{hit:true,reward:10,left:33-i as u32});
            assert!(j.push(Entry::accepted(&t,Event::Hit,outcome,id,19000+i*6000).unwrap()));
        }
        let r=observe_max(42,&t,Some(&j),None,&[]).unwrap();
        assert_eq!((r.first_ms,r.span_ms,r.hits,r.earned,r.starting_balls),
            (13000,60000,10,100,34));
        // A new differing verified snapshot starts another segment. Old MAX
        // receipts are not reused to satisfy the new segment's minimum sample.
        let mut next=t.state.clone().unwrap();next.coins+=1;
        let outcome=t.apply(14,14,Response::Stats(next));
        assert!(j.push(Entry::accepted(&t,Event::Snapshot,outcome,14,79000).unwrap()));
        assert_eq!(observe_max(42,&t,Some(&j),None,&[]),Err(ObservationError::InsufficientSample));
    }

    #[test]
    fn reference_match_shop_and_retained_anchor_with_same_time() {
        let (t,mut j)=fixture();
        let q=Shop{coins:t.state.as_ref().unwrap().coins,levels:stats().upgrades,
            current:[35,6,90,10],offers:vec![]};
        assert!(observe_max(42,&t,Some(&j),Some(&q),&[]).unwrap().shovel_checked);
        let mut bad=q;bad.current[1]=7;
        assert_eq!(observe_max(42,&t,Some(&j),Some(&bad),&[]),
            Err(ObservationError::ReferenceConflict(RemainingError::Effects)));
        j.entries[1].time=j.entries[0].time;
        assert_eq!(observe_max(42,&t,Some(&j),None,&[]).unwrap().hits,10);
        j.entries.remove(0);
        let r=observe_max(42,&t,Some(&j),None,&[]).unwrap();
        assert_eq!((r.hits,r.misses,r.earned),(9,2,96));
    }
}
