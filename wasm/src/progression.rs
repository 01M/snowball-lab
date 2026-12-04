//! Bounded, offline multi-level progression model. No host calls, timers,
//! persistence or outgoing actions. The dated catalog is hypothetical input,
//! never evidence for accepting real purchases in Tracker.
use crate::catalog::{self, CAPS, Remaining, RemainingError};
use crate::core::Stats;
use crate::economy::{Shop, GAP, MAX_INTERVAL, OBSERVED_THROW_COOLDOWN};
use crate::history::Quote;

pub const MAX_HORIZON: u32 = 12 * 3600;
pub const MAX_PURCHASES: usize = 30;

/// Alternative hypothetical collection rules. Neither changes real game
/// commands or claims to be an optimal adaptive scheduling policy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CollectPolicy { AnySpace, FullYield }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scenario {
    interval: u32,
    horizon: u32,
    collect_policy: CollectPolicy,
}
impl Scenario {
    /// Seconds, not real elapsed time. All simulated actions consume the
    /// existing assumed gap. Horizon is exclusive; no action at its endpoint.
    pub fn new(interval: u32, horizon: u32) -> Option<Self> {
        if !(OBSERVED_THROW_COOLDOWN..=MAX_INTERVAL).contains(&interval)
            || !(1..=MAX_HORIZON).contains(&horizon) { return None; }
        Some(Self { interval, horizon, collect_policy:CollectPolicy::AnySpace })
    }
    pub fn horizon(self) -> u32 { self.horizon }
    pub fn interval(self) -> u32 { self.interval }
    pub fn collect_policy(self)->CollectPolicy { self.collect_policy }
    pub fn with_collect_policy(mut self,policy:CollectPolicy)->Self{
        self.collect_policy=policy;self
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Start {
    levels: [u32; 4],
    balls: u32,
    coins: u32,
}
impl Start {
    /// Explicit hypothetical starting state, not a restored/live account.
    pub fn hypothetical(levels: [u32;4], balls: u32, coins: u32) -> Option<Self> {
        if (0..4).any(|i| levels[i] > CAPS[i])
            || balls > catalog::reference_effect(0, levels[0])? { return None; }
        Some(Self { levels, balls, coins })
    }
    /// Caller must supply fresh verified stats and only the account's own
    /// saved quotes. Preserve source/unchecked-shovel metadata for the UI.
    pub fn from_observed(s: &Stats, shop: Option<&Shop>, saved: &[Quote])
        -> Result<(Self, Remaining), RemainingError>
    {
        let remaining = catalog::remaining(s, shop, saved)?;
        let levels = s.upgrades.map(|(level,_)| level);
        let start = Self::hypothetical(levels,s.balls,s.coins).ok_or(RemainingError::Effects)?;
        Ok((start, remaining))
    }
    pub fn levels(self) -> [u32;4] { self.levels }
    pub fn balls(self) -> u32 { self.balls }
    pub fn coins(self) -> u32 { self.coins }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlanError {
    TooLong,
    UnknownUpgrade { step: usize },
    AboveCap { step: usize },
}

/// The full path is validated, even if the horizon or balance will stop it
/// early. A plan consists of upgrade indices; each advances exactly one level.
pub(crate) fn validate_plan(start: Start, plan: &[usize]) -> Result<[u32;4], PlanError> {
    if plan.len() > MAX_PURCHASES { return Err(PlanError::TooLong); }
    let mut levels = start.levels;
    for (step,&index) in plan.iter().enumerate() {
        let level = levels.get_mut(index).ok_or(PlanError::UnknownUpgrade { step })?;
        if *level >= CAPS[index] { return Err(PlanError::AboveCap { step }); }
        *level += 1;
    }
    Ok(levels)
}

/// Cost of every unpurchased reference level. Only validated states call this.
pub(crate) fn remaining_cost(levels: [u32;4]) -> u64 {
    (0..4).flat_map(|i| (levels[i]+1..=CAPS[i]).map(move |l|
        u64::from(catalog::reference(i,l).expect("validated level").cost))) .sum()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Outcome {
    pub levels: [u32;4],
    pub balls: u32,
    pub coins: u64,
    pub hits: u32,
    pub misses: u32,
    pub collects: u32,
    pub gathered: u32,
    pub earned: u64,
    pub spent: u64,
    pub purchases: usize,
    /// Timestamp of final purchase, or zero if starting at MAX. None is
    /// right-censored by the horizon, not a numeric completion time.
    pub max_at: Option<u32>,
    pub actions: u32,
}

#[derive(Clone, Debug)]
struct State {
    time: u32,
    throw_at: u32,
    collect_at: u32,
    effects: [u32;4],
    seed: u32,
    out: Outcome,
}
impl State {
    fn new(start: Start, seed: u32) -> Self {
        Self {
            time: 0, throw_at: 0, collect_at: 0, seed,
            effects: std::array::from_fn(|i|
                catalog::reference_effect(i,start.levels[i]).expect("validated start")),
            out: Outcome {
                levels:start.levels, balls:start.balls, coins:u64::from(start.coins),
                hits:0, misses:0, collects:0, gathered:0, earned:0, spent:0,
                purchases:0, max_at:(start.levels==CAPS).then_some(0), actions:0,
            },
        }
    }

    fn buy(&mut self, index: usize, scenario: Scenario) -> bool {
        if self.time >= scenario.horizon { return false; }
        let Some(&level)=self.out.levels.get(index) else { return false; };
        let Some(next)=catalog::reference(index,level+1) else { return false; };
        if self.out.coins < u64::from(next.cost) { return false; }
        self.out.coins -= u64::from(next.cost);
        self.out.spent += u64::from(next.cost);
        self.out.levels[index] = next.level;
        self.effects[index] = next.to;
        self.out.purchases += 1;
        if self.out.levels==CAPS { self.out.max_at=Some(self.time); }
        // Existing deadlines are not retroactively shortened by an upgrade.
        self.time += GAP;
        self.out.actions += 1;
        true
    }

    fn gameplay(&mut self, scenario: Scenario) -> bool {
        let free=self.effects[0]-self.out.balls;
        let threshold=match scenario.collect_policy(){
            CollectPolicy::AnySpace=>1,
            // A shovel can exceed the current capacity (6 vs 5). Waiting
            // for the raw shovel yield would deadlock an empty inventory.
            CollectPolicy::FullYield=>self.effects[1].min(self.effects[0]),
        };
        let c = if free>=threshold { self.time.max(self.collect_at) }
            else { u32::MAX };
        let t = if self.out.balls > 0 { self.time.max(self.throw_at) }
            else { u32::MAX };
        let at = c.min(t);
        if at >= scenario.horizon { return false; }
        // Same scheduling tie-break and RNG sequence as the 2.1 model.
        if t <= c {
            self.out.balls -= 1;
            self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let hit = u64::from(self.seed)*100 < (1u64<<32)*u64::from(self.effects[2]);
            let reward = if hit { self.out.hits += 1; 10 } else { self.out.misses += 1; 3 };
            self.out.coins += reward;
            self.out.earned += reward;
            self.throw_at = at + scenario.interval;
        } else {
            let add = self.effects[1].min(self.effects[0]-self.out.balls);
            self.out.balls += add;
            self.out.gathered += add;
            self.out.collects += 1;
            self.collect_at = at + self.effects[3];
        }
        self.time = at + GAP;
        self.out.actions += 1;
        true
    }

    /// The one scheduler used by both evaluation and paired traces.
    fn advance(&mut self, plan: &[usize], scenario: Scenario) -> bool {
        if self.time >= scenario.horizon { return false; }
        if let Some(&index)=plan.get(self.out.purchases) {
            if self.buy(index,scenario) { return true; }
        }
        self.gameplay(scenario)
    }

    fn next_event(&mut self, plan: &[usize], scenario: Scenario) -> Option<BalanceEvent> {
        let before = self.out.purchases;
        if !self.advance(plan,scenario) { return None; }
        Some(BalanceEvent{at:self.time-GAP,coins:self.out.coins,
            bought:self.out.purchases>before})
    }
}

/// Evaluate a fixed hypothetical purchase sequence. Save for its next level,
/// buy it as soon as affordable, and otherwise follow the selected collection rule.
/// The default rule is the unchanged legacy scheduler.
/// After the sequence is exhausted, continue gameplay without buying.
/// This is an evaluator, not an optimal-policy search. Both initial cooldowns
/// are assumed ready; no actual network traffic or real waits occur.
pub fn simulate(start: Start, plan: &[usize], scenario: Scenario, seed: u32)
    -> Result<Outcome, PlanError>
{
    evaluate(start,plan,scenario,seed).map(|(out,_)| out)
}

/// Same evaluator, plus a search-only funding proxy. Once the entire prefix
/// has been purchased, record the first action-ready instant at which the
/// remaining catalog is affordable as a lump sum. This is NOT a completion
/// time or a guarantee about an extended fixed sequence. Full MAX uses the
/// actual final-purchase timestamp, including the exclusive horizon edge.
pub(crate) fn evaluate(start: Start, plan: &[usize], scenario: Scenario, seed: u32)
    -> Result<(Outcome, Option<u32>), PlanError>
{
    let planned = validate_plan(start,plan)?;
    let needed = remaining_cost(planned);
    let mut funded_at = None;
    let mut state = State::new(start,seed);
    while state.time < scenario.horizon {
        if funded_at.is_none() && state.out.purchases == plan.len()
            && state.out.coins >= needed {
            funded_at = Some(state.time);
        }
        if !state.advance(plan,scenario) { break; }
    }
    Ok((state.out,state.out.max_at.or(funded_at)))
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct BalanceEvent { at:u32, coins:u64, bought:bool }

#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
struct Recovery {
    purchased: Option<u32>,
    first: Option<u32>,
    sustained: Option<u32>,
}
impl Recovery {
    // Call once per timestamp, after both paths' events have been applied.
    fn observe(&mut self, at:u32, bought:bool, delta:i64) {
        if bought { self.purchased=Some(at); }
        if self.purchased.is_none() { return; }
        if delta>=0 {
            self.first.get_or_insert(at);
            self.sustained.get_or_insert(at);
        } else {
            self.sustained=None;
        }
    }
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) struct PaybackRun {
    pub purchased: Option<u32>,
    pub first_recovery: Option<u32>,
    /// Earliest instant of the final nonnegative interval through the
    /// horizon, or None if never purchased or ending delta is negative.
    pub sustained_recovery: Option<u32>,
    pub bought_outcome: Outcome,
    pub baseline_outcome: Outcome,
}

/// Pair a single next-level purchase (save until affordable) with no buying.
/// Share the RNG by throw ordinal, not timestamp. Stream-merge action times
/// without allocating a trace proportional to the horizon. At simultaneous
/// events compare both *post-action* balances, never an arbitrary ordering.
pub(crate) fn payback_run(start:Start,index:usize,scenario:Scenario,seed:u32)
    -> Result<PaybackRun,PlanError>
{
    let plan=[index];
    validate_plan(start,&plan)?;
    let mut buy=State::new(start,seed);
    let mut base=State::new(start,seed);
    let mut a=buy.next_event(&plan,scenario);
    let mut b=base.next_event(&[],scenario);
    let mut balance_a=u64::from(start.coins);
    let mut balance_b=balance_a;
    let mut recovery=Recovery::default();
    while a.is_some() || b.is_some() {
        let at=a.map_or(u32::MAX,|e|e.at).min(b.map_or(u32::MAX,|e|e.at));
        let mut bought=false;
        if let Some(e)=a.filter(|e|e.at==at) {
            balance_a=e.coins;
            bought=e.bought;
            a=buy.next_event(&plan,scenario);
        }
        if let Some(e)=b.filter(|e|e.at==at) {
            balance_b=e.coins;
            b=base.next_event(&[],scenario);
        }
        recovery.observe(at,bought,balance_a as i64-balance_b as i64);
    }
    debug_assert_eq!(balance_a,buy.out.coins);
    debug_assert_eq!(balance_b,base.out.coins);
    Ok(PaybackRun{purchased:recovery.purchased,first_recovery:recovery.first,
        sustained_recovery:recovery.sustained,bought_outcome:buy.out,
        baseline_outcome:base.out})
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::Offer;

    fn start(levels:[u32;4],balls:u32,coins:u32)->Start {
        Start::hypothetical(levels,balls,coins).unwrap()
    }
    fn scenario(interval:u32,horizon:u32)->Scenario {
        Scenario::new(interval,horizon).unwrap()
    }

    #[test]
    fn full_yield_matches_known_hourly_counts_and_legacy_default(){
        let a=start(CAPS,35,0);
        for (interval,legacy_throws,legacy_collects,full_throws,full_collects) in [
            (3,1080,360,1137,189),(4,900,300,900,150),(5,720,360,720,120),
            (10,360,360,360,60),(15,240,240,240,40),(60,60,60,60,10)
        ] {
            let s=scenario(interval,3600);
            assert_eq!(s.collect_policy(),CollectPolicy::AnySpace);
            let x=simulate(a,&[],s,42).unwrap();
            let y=simulate(a,&[],s.with_collect_policy(CollectPolicy::FullYield),42).unwrap();
            assert_eq!(x,simulate(a,&[],s.with_collect_policy(CollectPolicy::AnySpace),42).unwrap());
            assert_eq!((x.hits+x.misses,x.collects),(legacy_throws,legacy_collects));
            assert_eq!((y.hits+y.misses,y.collects),(full_throws,full_collects));
            assert_eq!(y.gathered,6*y.collects);
        }
    }

    #[test]
    fn fixed_effect_policy_matrix_reproduces_audit_counts(){
        // Finite comparison of modeled scheduling at fixed physical
        // effects. Aim level does not affect scheduling without purchases.
        // This is a regression fixture, not a proof of global dominance.
        let (mut cases,mut more_throws,mut fewer_collects)=(0,0,0);
        for pockets in 0..=CAPS[0]{
            let cap=catalog::reference_effect(0,pockets).unwrap();
            for shovel in 0..=CAPS[1]{
                for mittens in 0..=CAPS[3]{
                    for interval in [3,4,5,10,15,30,60]{
                        for horizon in [60,900,3600]{
                            for balls in [0,cap/2,cap]{
                                let a=start([pockets,shovel,0,mittens],balls,0);
                                let s=scenario(interval,horizon);
                                let x=simulate(a,&[],s,42).unwrap();
                                let y=simulate(a,&[],s.with_collect_policy(CollectPolicy::FullYield),42).unwrap();
                                let (xt,yt)=(x.hits+x.misses,y.hits+y.misses);
                                assert!(yt>=xt && y.collects<=x.collects);
                                assert_eq!(balls+y.gathered,y.balls+yt);
                                assert!(y.actions<=horizon.div_ceil(GAP));
                                cases+=1;
                                more_throws+=u32::from(yt>xt);
                                fewer_collects+=u32::from(y.collects<x.collects);
                            }
                        }
                    }
                }
            }
        }
        assert_eq!((cases,more_throws,fewer_collects),(24_948,1_645,12_206));
    }

    #[test]
    fn full_yield_handles_small_capacity_and_live_upgrade_effects(){
        let s=scenario(3,900).with_collect_policy(CollectPolicy::FullYield);
        let a=start([0,5,0,5],5,0);
        let x=simulate(a,&[],s,42).unwrap();
        assert_eq!((x.hits+x.misses,x.collects,x.gathered,x.balls),(282,56,280,3));
        // A pocket upgrade can open enough room immediately; shovel and
        // mitten changes must use the current effects, not original yield.
        let a=start([0,4,0,4],5,8533);
        let plan=[1,0,3,2,0];
        let x=simulate(a,&plan,s,42).unwrap();
        assert_eq!(x.levels,[2,5,1,5]);
        assert_eq!(x.purchases,plan.len());
        assert_eq!(a.balls+x.gathered,x.balls+x.hits+x.misses);
        assert_eq!(u64::from(a.coins)+x.earned,x.coins+x.spent);
        assert!(x.actions<=s.horizon().div_ceil(GAP));
        // At an empty inventory even the oversized shovel can collect.
        let a=start([0,5,0,5],0,0);
        let x=simulate(a,&[],scenario(3,1).with_collect_policy(CollectPolicy::FullYield),42).unwrap();
        assert_eq!((x.collects,x.balls),(1,5));
    }

    #[test]
    fn full_yield_conservation_and_paired_replay(){
        for levels in [[0;4],[0,5,0,5],[5,4,9,3],[9,4,9,4],CAPS]{
            let cap=catalog::reference_effect(0,levels[0]).unwrap();
            let plan:Vec<_>=(0..4).flat_map(|i|std::iter::repeat_n(i,(CAPS[i]-levels[i]) as usize)).collect();
            for balls in [0,cap/2,cap]{
                let a=start(levels,balls,100);
                for interval in [3,5,15,60]{
                    let s=scenario(interval,3600).with_collect_policy(CollectPolicy::FullYield);
                    for seed in [0,42,u32::MAX]{
                        let x=simulate(a,&plan,s,seed).unwrap();
                        assert_eq!(x,simulate(a,&plan,s,seed).unwrap());
                        assert_eq!(a.balls+x.gathered,x.balls+x.hits+x.misses);
                        assert_eq!(u64::from(a.coins)+x.earned,x.coins+x.spent);
                        assert_eq!(x.actions,x.hits+x.misses+x.collects+x.purchases as u32);
                        assert!(x.actions<=s.horizon().div_ceil(GAP));
                    }
                }
            }
        }
        let a=start([0;4],5,100);
        for seed in [0,42,u32::MAX]{
            let (mut purchased,mut first,mut sustained)=(None,None,None);
            for h in 1..=240{
                let s=scenario(3,h).with_collect_policy(CollectPolicy::FullYield);
                let x=simulate(a,&[1],s,seed).unwrap();
                let y=simulate(a,&[],s,seed).unwrap();
                if x.purchases>0{purchased.get_or_insert(h-1);}
                if purchased.is_some(){
                    if x.coins>=y.coins{first.get_or_insert(h-1);sustained.get_or_insert(h-1);}
                    else{sustained=None;}
                }
                let actual=payback_run(a,1,s,seed).unwrap();
                assert_eq!((actual.purchased,actual.first_recovery,actual.sustained_recovery),(purchased,first,sustained));
                assert_eq!((actual.bought_outcome,actual.baseline_outcome),(x,y));
            }
        }
    }

    #[test]
    fn rejects_invalid_start_and_scenario_bounds() {
        assert!(Start::hypothetical([11,0,0,0],0,0).is_none());
        assert!(Start::hypothetical([0,6,0,0],0,0).is_none());
        assert!(Start::hypothetical([0,0,0,u32::MAX],0,0).is_none());
        assert!(Start::hypothetical([0;4],6,0).is_none());
        for (i,h) in [(0,1),(2,1),(61,1),(3,0),(3,MAX_HORIZON+1),(u32::MAX,u32::MAX)] {
            assert!(Scenario::new(i,h).is_none());
        }
        assert!(Scenario::new(3,1).is_some());
        assert!(Scenario::new(60,MAX_HORIZON).is_some());
    }

    #[test]
    fn observed_start_preserves_catalog_conflicts_and_source_metadata() {
        let s=Stats{balls:18,capacity:20,coins:6301,hits:462,misses:193,times_hit:55,
            collected:670,chance:86,cooldown:18,upgrades:[(5,10),(5,5),(9,10),(3,5)]};
        let (a,r)=Start::from_observed(&s,None,&[]).unwrap();
        assert_eq!(a.levels(),[5,5,9,3]);
        assert_eq!(a.balls(),18);
        assert_eq!(a.coins(),6301);
        assert!(!r.shovel_checked);
        let mut q=Shop{coins:s.coins,levels:s.upgrades,current:[20,6,86,18],
            offers:vec![Offer{index:0,value:23,cost:152},Offer{index:2,value:90,cost:1718},
                        Offer{index:3,value:14,cost:274}]};
        assert!(Start::from_observed(&s,Some(&q),&[]).unwrap().1.shovel_checked);
        q.offers[0].cost=160;
        assert_eq!(Start::from_observed(&s,Some(&q),&[]),
            Err(RemainingError::RemainingConflict{index:0,level:6}));
    }

    #[test]
    fn validates_entire_plan_before_simulating() {
        let a=start([9,0,0,0],0,0);
        let s=scenario(3,1);
        assert_eq!(simulate(a,&[0,0],s,0),Err(PlanError::AboveCap{step:1}));
        assert_eq!(simulate(a,&[0,usize::MAX],s,0),Err(PlanError::UnknownUpgrade{step:1}));
        assert_eq!(simulate(a,&[0;31],s,0),Err(PlanError::TooLong));
        assert_eq!(simulate(start(CAPS,0,0),&[1],s,0),Err(PlanError::AboveCap{step:0}));
    }

    #[test]
    fn repeated_levels_use_incremental_prices_and_exclusive_horizon() {
        let a=start([0;4],0,1000);
        let short=simulate(a,&[0,0,0],scenario(3,4),42).unwrap();
        assert_eq!((short.levels,short.purchases,short.spent,short.coins),([2,0,0,0],2,50,950));
        let full=simulate(a,&[0,0,0],scenario(3,5),42).unwrap();
        assert_eq!((full.levels,full.purchases,full.spent,full.coins),([3,0,0,0],3,95,905));
        assert_eq!((full.actions,full.hits,full.misses,full.collects),(3,0,0,0));
    }

    #[test]
    fn full_purchase_chain_matches_reference_total_and_max_time() {
        let plan:Vec<_>=(0..4).flat_map(|i|std::iter::repeat_n(i,CAPS[i] as usize)).collect();
        let a=start([0;4],0,8533);
        let r=simulate(a,&plan,scenario(3,60),0).unwrap();
        assert_eq!((r.levels,r.spent,r.coins,r.purchases,r.max_at),(CAPS,8533,0,30,Some(58)));
        let r=simulate(a,&plan,scenario(3,58),0).unwrap();
        assert_eq!((r.purchases,r.max_at),(29,None));
        let r=simulate(start(CAPS,0,0),&[],scenario(3,1),0).unwrap();
        assert_eq!(r.max_at,Some(0));
        assert_eq!(r.purchases,0);
    }

    #[test]
    fn unaffordable_purchase_waits_and_does_not_skip_to_later_offer() {
        let a=start([0;4],0,20);
        let r=simulate(a,&[3,0],scenario(3,1),0).unwrap();
        assert_eq!((r.levels,r.purchases,r.spent,r.coins,r.balls),([0;4],0,0,20,1));
        assert_eq!(r.max_at,None);
    }

    #[test]
    fn mitten_purchase_does_not_retroactively_shorten_collect_deadline() {
        let a=start([0;4],0,37);
        let r=simulate(a,&[3],scenario(3,30),0).unwrap();
        assert_eq!((r.purchases,r.collects,r.hits+r.misses,r.levels[3]),(1,1,1,1));
        let r=simulate(a,&[3],scenario(3,31),0).unwrap();
        assert_eq!((r.collects,r.balls),(2,1));
    }

    #[test]
    fn deterministic_conservation_and_bounded_work() {
        let a=start([0;4],5,0);
        let plan:Vec<_>=(0..4).flat_map(|i|std::iter::repeat_n(i,CAPS[i] as usize)).collect();
        for interval in [3,5,10,15,60] {
            for horizon in [1,60,3600,MAX_HORIZON] {
                for seed in [0,1,42,u32::MAX] {
                    let s=scenario(interval,horizon);
                    let r=simulate(a,&plan,s,seed).unwrap();
                    assert_eq!(simulate(a,&plan,s,seed).unwrap(),r);
                    assert_eq!(u64::from(a.coins)+r.earned,r.coins+r.spent);
                    assert_eq!(a.balls+r.gathered,r.balls+r.hits+r.misses);
                    assert_eq!(r.earned,u64::from(r.hits)*10+u64::from(r.misses)*3);
                    assert_eq!(r.actions,r.collects+r.hits+r.misses+r.purchases as u32);
                    assert!(r.actions<=horizon.div_ceil(GAP));
                    assert!(r.balls<=catalog::reference_effect(0,r.levels[0]).unwrap());
                    assert!(r.purchases<=plan.len());
                    assert_eq!(r.max_at.is_some(),r.levels==CAPS);
                    assert!(r.max_at.is_none_or(|t|t<horizon));
                }
            }
        }
    }

    #[test]
    fn funding_proxy_is_separate_from_completion_and_requires_entire_prefix() {
        let a=start([9,5,10,5],0,769);
        let (r,f)=evaluate(a,&[],scenario(3,1),42).unwrap();
        assert_eq!((r.max_at,f),(None,Some(0)));
        let (r,f)=evaluate(a,&[0],scenario(3,1),42).unwrap();
        assert_eq!((r.max_at,f),(Some(0),Some(0)));
        let (r,f)=evaluate(start([9,5,10,5],0,768),&[0],scenario(3,1),42).unwrap();
        assert_eq!((r.max_at,f),(None,None));
        let (r,f)=evaluate(start(CAPS,0,0),&[],scenario(3,1),42).unwrap();
        assert_eq!((r.max_at,f),(Some(0),Some(0)));
    }

    #[test]
    fn recovery_ignores_pre_purchase_ties_and_resets_after_a_loss() {
        let mut r=Recovery::default();
        r.observe(0,false,0);
        assert_eq!(r,Recovery::default());
        r.observe(2,true,-30);
        r.observe(10,false,0);
        r.observe(12,false,-3);
        assert_eq!((r.purchased,r.first,r.sustained),(Some(2),Some(10),None));
        r.observe(14,false,3);
        r.observe(16,false,10);
        assert_eq!((r.first,r.sustained),(Some(10),Some(14)));
    }

    #[test]
    fn paired_trace_matches_independent_prefix_replay_at_each_second() {
        // Independent oracle: replay both fixed plans at every exclusive
        // horizon; the result at h is the post-action balance at h-1.
        for (a,i,interval,limit) in [
            (start([0;4],0,0),1,5,220),
            (start([0;4],0,100),1,5,200),
            (start([9,5,10,5],35-3,769),0,3,80),
            (start([0;4],5,0),2,3,70),
        ] {
            for seed in [0,42,u32::MAX] {
                let mut purchase=None; let mut first=None; let mut sustained=None;
                for h in 1..=limit {
                    let s=scenario(interval,h);
                    let x=simulate(a,&[i],s,seed).unwrap();
                    let y=simulate(a,&[],s,seed).unwrap();
                    if x.purchases>0 { purchase.get_or_insert(h-1); }
                    if purchase.is_some() {
                        if x.coins>=y.coins {
                            first.get_or_insert(h-1); sustained.get_or_insert(h-1);
                        } else { sustained=None; }
                    }
                    let actual=payback_run(a,i,s,seed).unwrap();
                    assert_eq!((actual.purchased,actual.first_recovery,actual.sustained_recovery),
                        (purchase,first,sustained));
                    assert_eq!((actual.bought_outcome,actual.baseline_outcome),(x,y));
                }
            }
        }
    }

    #[test]
    fn payback_respects_purchase_horizon_and_invalid_indices() {
        let a=start([9,5,10,5],0,769);
        let s=scenario(3,1);
        let r=payback_run(a,0,s,42).unwrap();
        assert_eq!((r.purchased,r.first_recovery,r.sustained_recovery),(Some(0),None,None));
        assert_eq!(r.bought_outcome.coins,0);
        assert_eq!(r.baseline_outcome.coins,769);
        let a=start([9,5,10,5],0,768);
        let r=payback_run(a,0,s,42).unwrap();
        assert_eq!((r.purchased,r.first_recovery,r.sustained_recovery),(None,None,None));
        assert_eq!(r.bought_outcome,r.baseline_outcome);
        assert_eq!(payback_run(a,1,s,42),Err(PlanError::AboveCap{step:0}));
        assert_eq!(payback_run(a,usize::MAX,s,42),Err(PlanError::UnknownUpgrade{step:0}));
    }

    #[test]
    fn endgame_horizons_and_large_start_balance() {
        let a=start(CAPS,0,u32::MAX);
        for (interval,throws) in [(3,1080),(5,720),(10,360),(15,240)] {
            let r=simulate(a,&[],scenario(interval,3600),42).unwrap();
            assert_eq!(r.hits+r.misses,throws);
            assert_eq!(r.coins,u64::from(u32::MAX)+r.earned);
            assert_eq!(r.spent,0);
        }
        let r=simulate(a,&[],scenario(5,MAX_HORIZON),42).unwrap();
        assert_eq!(r.hits+r.misses,8640);
        assert_eq!(r.max_at,Some(0));
    }
}
