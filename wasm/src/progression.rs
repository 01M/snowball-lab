//! Bounded, offline multi-level progression model. No host calls, timers,
//! persistence or outgoing actions. The dated catalog is hypothetical input,
//! never evidence for accepting real purchases in Tracker.
use crate::catalog::{self, CAPS, Remaining, RemainingError};
use crate::core::Stats;
use crate::economy::{Shop, GAP, MAX_INTERVAL, OBSERVED_THROW_COOLDOWN};
use crate::history::Quote;

pub const MAX_HORIZON: u32 = 12 * 3600;
pub const MAX_PURCHASES: usize = 30;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scenario {
    interval: u32,
    horizon: u32,
}
impl Scenario {
    /// Seconds, not real elapsed time. All simulated actions consume the
    /// existing assumed gap. Horizon is exclusive; no action at its endpoint.
    pub fn new(interval: u32, horizon: u32) -> Option<Self> {
        if !(OBSERVED_THROW_COOLDOWN..=MAX_INTERVAL).contains(&interval)
            || !(1..=MAX_HORIZON).contains(&horizon) { return None; }
        Some(Self { interval, horizon })
    }
    pub fn horizon(self) -> u32 { self.horizon }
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
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlanError {
    TooLong,
    UnknownUpgrade { step: usize },
    AboveCap { step: usize },
}

/// The full path is validated, even if the horizon or balance will stop it
/// early. A plan consists of upgrade indices; each advances exactly one level.
fn validate_plan(start: Start, plan: &[usize]) -> Result<[u32;4], PlanError> {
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
        let c = if self.out.balls < self.effects[0] { self.time.max(self.collect_at) }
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
}

/// Evaluate a fixed hypothetical purchase sequence. Save for its next level,
/// buy it as soon as affordable, and otherwise follow the existing scheduler.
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
        if let Some(&index)=plan.get(state.out.purchases) {
            if state.buy(index,scenario) { continue; }
        }
        if !state.gameplay(scenario) { break; }
    }
    Ok((state.out,state.out.max_at.or(funded_at)))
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
        assert_eq!(a.balls,18);
        assert_eq!(a.coins,6301);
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
