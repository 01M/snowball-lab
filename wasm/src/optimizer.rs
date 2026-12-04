//! Bounded offline fixed-plan search. No host calls, storage or real purchases.
//! A beam preserves ordered prefixes, never merges equal level tuples, and
//! evaluates the option to stop investing at every visited prefix.
//! Training selects a plan; held-out seeds evaluate it without reselection.
use crate::catalog::CAPS;
use crate::economy::GAP;
use crate::progression::{self, Outcome, Scenario, Start};
use std::cmp::Ordering;

const TRAIN: [u32;4] = [0x243f6a88,0x85a308d3,0x13198a2e,0x03707344];
const HOLDOUT: [u32;16] = [
    0xa4093822,0x299f31d0,0x082efa98,0xec4e6c89,
    0x452821e6,0x38d01377,0xbe5466cf,0x34e90c6c,
    0xc0ac29b7,0xc97c50dd,0x3f84d5b5,0xb5470917,
    0x9216d5d9,0x8979fb1b,0xd1310ba6,0x98dfb5ac,
];
const MAX_BEAM: usize = 8;
const EXACT_REMAINING: usize = 4;
/// Upper bound per objective, excluding two fixed held-out evaluations.
/// This bounds simulated actions, not wall-clock or host latency.
pub const TRAIN_ACTION_BUDGET: u64 = 24_000_000;
/// Provisional synchronous ceiling including both held-out evaluations.
pub const INTERACTIVE_ACTION_LIMIT:u64=8_000_000;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Objective { Hits, Coins, FastestMax }

/// Integer sums, not means. Divide by samples only for presentation.
/// Censored time sums substitute the exclusive horizon for non-completion;
/// they are ranking statistics, NOT unconditional mean completion times.
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct Aggregate {
    pub samples: u32,
    pub hits: u64,
    pub coins: u64,
    pub completed: u32,
    pub censored_max_seconds: u64,
    pub remaining_cost: u64,
    pub deficit: u64,
    pub actions: u64,
    // Prefix-ranking proxy only; never display as MAX time.
    funded: u32,
    censored_funding_seconds: u64,
}
impl Aggregate {
    fn add(&mut self, out: Outcome, funding: Option<u32>, horizon: u32) {
        self.samples += 1;
        self.hits += u64::from(out.hits);
        self.coins += out.coins;
        self.completed += u32::from(out.max_at.is_some());
        self.censored_max_seconds += u64::from(out.max_at.unwrap_or(horizon));
        let cost = progression::remaining_cost(out.levels);
        self.remaining_cost += cost;
        self.deficit += cost.saturating_sub(out.coins);
        self.actions += u64::from(out.actions);
        self.funded += u32::from(funding.is_some());
        self.censored_funding_seconds += u64::from(funding.unwrap_or(horizon));
    }
}

#[derive(Clone,Debug,PartialEq,Eq)]
pub struct SearchResult {
    pub objective: Objective,
    /// Fixed purchase sequence, not a live action policy.
    pub plan: Vec<usize>,
    pub training: Aggregate,
    pub training_baseline: Aggregate,
    pub held_out: Aggregate,
    pub held_out_baseline: Aggregate,
    /// Exact only over fixed valid sequences and the finite TRAIN sample.
    pub exhaustive_training: bool,
    /// A narrower beam and/or fewer training seeds than the original search.
    pub reduced_search: bool,
    pub beam_width: usize,
    pub candidates: u32,
    pub training_actions: u64,
}

fn measure(start: Start, plan: &[usize], scenario: Scenario, seeds: &[u32]) -> Aggregate {
    let mut sum = Aggregate::default();
    for &seed in seeds {
        let (out,funding) = progression::evaluate(start,plan,scenario,seed)
            .expect("search constructs valid prefixes");
        sum.add(out,funding,scenario.horizon());
    }
    sum
}

#[derive(Clone,Debug)]
struct Candidate {
    plan: Vec<usize>,
    levels: [u32;4],
    score: Aggregate,
}

fn final_score(a: &Aggregate, b: &Aggregate, objective: Objective) -> Ordering {
    match objective {
        Objective::Hits => a.hits.cmp(&b.hits).then_with(|| a.coins.cmp(&b.coins)),
        Objective::Coins => a.coins.cmp(&b.coins).then_with(|| a.hits.cmp(&b.hits)),
        Objective::FastestMax => a.completed.cmp(&b.completed)
            .then_with(|| b.censored_max_seconds.cmp(&a.censored_max_seconds))
            .then_with(|| b.deficit.cmp(&a.deficit))
            .then_with(|| b.remaining_cost.cmp(&a.remaining_cost))
            .then_with(|| a.hits.cmp(&b.hits))
            .then_with(|| a.coins.cmp(&b.coins)),
    }
}

// Greater is better. Equal scores prefer shorter, then lexicographically
// smaller plans; deterministic ties are independent of iteration order.
fn compare(a: &Candidate, b: &Candidate, objective: Objective, prefix: bool) -> Ordering {
    let score = if prefix && objective == Objective::FastestMax {
        a.score.completed.cmp(&b.score.completed)
            .then_with(|| a.score.funded.cmp(&b.score.funded))
            .then_with(|| b.score.censored_funding_seconds.cmp(&a.score.censored_funding_seconds))
            .then_with(|| final_score(&a.score,&b.score,objective))
    } else {
        final_score(&a.score,&b.score,objective)
    };
    score.then_with(|| b.plan.len().cmp(&a.plan.len()))
        .then_with(|| b.plan.cmp(&a.plan))
}

fn remaining_levels(levels: [u32;4]) -> usize {
    (0..4).map(|i| (CAPS[i]-levels[i]) as usize).sum()
}

fn width_for(remaining: usize, scenario: Scenario) -> (usize,bool) {
    // At most 4! = 24 distinct valid prefixes at any depth when <=4
    // purchases remain, hence at most 1+4+12+24+24=65 candidates.
    if remaining <= EXACT_REMAINING { return (24,true); }
    let per_candidate = u64::from(scenario.horizon().div_ceil(GAP))*TRAIN.len() as u64;
    let available = TRAIN_ACTION_BUDGET/per_candidate;
    // 1 root + at most 4*width*remaining children. Even width=1
    // fits at the maximum supported horizon and 30 remaining levels.
    let width = ((available.saturating_sub(1)/(4*remaining as u64)) as usize)
        .clamp(1,MAX_BEAM);
    (width,false)
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct SearchProfile {
    pub beam_width:usize,
    pub training_samples:usize,
    pub reduced:bool,
    pub action_bound:u64,
    exact:bool,
}

/// Each throw consumes one ball, each collect adds at least one, and
/// purchases never add balls. The inventory is bounded by reference MAX.
/// Neither a purchase nor a collect shortens an existing throw deadline;
/// a collect deadline is set using at least the minimum reference cooldown.
/// All actions also obey GAP, so take the tighter of these independent bounds.
fn per_run_bound(n:usize,scenario:Scenario)->u64 {
    let h=scenario.horizon();
    let capacity=crate::catalog::reference_effect(0,CAPS[0]).expect("reference capacity");
    let cooldown=crate::catalog::reference_effect(3,CAPS[3]).expect("reference cooldown");
    let throws=h.div_ceil(scenario.interval());
    let collects=h.div_ceil(cooldown).min(throws+capacity);
    u64::from(h.div_ceil(GAP)).min(u64::from(throws)+u64::from(collects)+n as u64)
}

fn candidate_bound(n:usize,width:usize,exact:bool)->u64 {
    if exact {
        // Treat each remaining purchase as distinct, an upper bound on
        // all valid ordered prefixes even when upgrade types repeat.
        let (mut count,mut layer)=(1u64,1u64);
        for i in 0..n {layer*=(n-i) as u64;count+=layer;}
        count
    }else{
        // At depth d each surviving prefix has at most min(4,n-d)
        // children. Root also fits this bound although its width is one.
        1+width as u64*(0..n).map(|d|4.min(n-d) as u64).sum::<u64>()
    }
}

fn profile_for(n:usize,scenario:Scenario)->Option<SearchProfile> {
    let (original,exact)=width_for(n,scenario);
    let per_run=per_run_bound(n,scenario);
    // Keep every original search that fits the tighter bound. Otherwise
    // prefer all four training seeds at a smaller width. Only if width
    // one cannot fit, use the first three fixed training seeds. All
    // candidates still run through the entire requested horizon.
    for samples in [TRAIN.len(),TRAIN.len()-1] {
        let minimum=if exact{original}else{1};
        for width in (minimum..=original).rev() {
            if exact&&samples!=TRAIN.len(){continue;}
            let bound=(candidate_bound(n,width,exact)*samples as u64+
                2*HOLDOUT.len() as u64)*per_run;
            if bound<=INTERACTIVE_ACTION_LIMIT {
                return Some(SearchProfile{beam_width:width,training_samples:samples,
                    reduced:width!=original||samples!=TRAIN.len(),action_bound:bound,exact});
            }
        }
    }
    None
}

pub fn interactive_profile(start:Start,scenario:Scenario)->Option<SearchProfile>{
    profile_for(remaining_levels(start.levels()),scenario)
}
/// Bound for the selected deterministic interactive profile, including
/// both full held-out evaluations. A future unsupported combination fails closed.
pub fn action_bound(start:Start,scenario:Scenario)->u64 {
    interactive_profile(start,scenario).map_or(u64::MAX,|p|p.action_bound)
}

/// Preserve the original noninteractive reference search for regression
/// comparisons; interactive execution reuses it whenever no reduction is needed.
/// Search the model's fixed save-for-next purchase sequences, not arbitrary
/// adaptive gameplay. For FastestMax, prefer more completed training runs,
/// then lower censored time. If none complete, the fallback minimizes the
/// remaining funding deficit then remaining cost; report zero completions,
/// never a promised completion time. Held-out results may underperform the
/// baseline: do not silently select again using those same held-out seeds.
pub fn search(start: Start, scenario: Scenario, objective: Objective) -> SearchResult {
    let (width,exact) = width_for(remaining_levels(start.levels()),scenario);
    search_configured(start,scenario,objective,width,exact,&TRAIN,false)
}

pub fn search_interactive(start:Start,scenario:Scenario,objective:Objective)->Option<SearchResult>{
    let p=interactive_profile(start,scenario)?;
    let result=if p.reduced{
        search_configured(start,scenario,objective,p.beam_width,p.exact,
            &TRAIN[..p.training_samples],true)
    }else{search(start,scenario,objective)};
    let actual=result.training_actions+result.held_out_baseline.actions+
        if result.plan.is_empty(){0}else{result.held_out.actions};
    debug_assert!(actual<=p.action_bound);
    Some(result)
}

fn search_configured(start:Start,scenario:Scenario,objective:Objective,
    width:usize,exact:bool,seeds:&[u32],reduced:bool)->SearchResult
{
    let baseline = measure(start,&[],scenario,seeds);
    let mut actions = baseline.actions;
    let mut candidates = 1u32;
    let root = Candidate{plan:Vec::new(),levels:start.levels(),score:baseline};
    let mut best = root.clone();
    let mut beam = vec![root];
    while !beam.is_empty() {
        let mut next = Vec::with_capacity(beam.len()*4);
        for parent in &beam {
            for i in 0..4 {
                if parent.levels[i] >= CAPS[i] { continue; }
                let mut plan = parent.plan.clone();
                plan.push(i);
                let mut levels = parent.levels;
                levels[i] += 1;
                let score = measure(start,&plan,scenario,seeds);
                actions += score.actions;
                candidates += 1;
                let candidate = Candidate{plan,levels,score};
                // All prefixes, including the root, are eligible final plans.
                if compare(&candidate,&best,objective,false).is_gt() {
                    best = candidate.clone();
                }
                next.push(candidate);
            }
        }
        next.sort_by(|a,b| compare(b,a,objective,true));
        next.truncate(width);
        beam = next;
    }
    debug_assert!(actions <= TRAIN_ACTION_BUDGET);
    let held_out_baseline = measure(start,&[],scenario,&HOLDOUT);
    let held_out = if best.plan.is_empty() { held_out_baseline }
        else { measure(start,&best.plan,scenario,&HOLDOUT) };
    SearchResult{objective,plan:best.plan,training:best.score,
        training_baseline:baseline,held_out,held_out_baseline,
        exhaustive_training:exact,reduced_search:reduced,beam_width:width,candidates,training_actions:actions}
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::progression::simulate;
    fn start(levels:[u32;4],balls:u32,coins:u32)->Start {
        Start::hypothetical(levels,balls,coins).unwrap()
    }
    fn scenario(interval:u32,horizon:u32)->Scenario {
        Scenario::new(interval,horizon).unwrap()
    }
    const OBJECTIVES:[Objective;3]=[Objective::Hits,Objective::Coins,Objective::FastestMax];

    // Independent DFS enumerates every possible stopping prefix; independent
    // tuple scoring uses the public evaluator, not the beam/funding comparator.
    fn brute(start:Start,s:Scenario,o:Objective)->(Vec<usize>,u32) {
        fn key(start:Start,s:Scenario,o:Objective,p:&[usize])->[i64;6] {
            let (mut h,mut c,mut done,mut t,mut d,mut r)=(0,0,0,0,0,0);
            for seed in TRAIN {
                let x=simulate(start,p,s,seed).unwrap();
                h+=i64::from(x.hits); c+=x.coins as i64;
                done+=i64::from(x.max_at.is_some());
                t+=i64::from(x.max_at.unwrap_or(s.horizon()));
                let cost=progression::remaining_cost(x.levels);
                d+=cost.saturating_sub(x.coins) as i64;
                r+=cost as i64;
            }
            match o {
                Objective::Hits=>[h,c,0,0,0,0],
                Objective::Coins=>[c,h,0,0,0,0],
                Objective::FastestMax=>[done,-t,-d,-r,h,c],
            }
        }
        fn visit(start:Start,s:Scenario,o:Objective,levels:[u32;4],p:&mut Vec<usize>,
                 best:&mut Vec<usize>,best_key:&mut [i64;6],count:&mut u32) {
            *count+=1;
            let k=key(start,s,o,p);
            if k>*best_key || (k==*best_key &&
                (p.len(),p.as_slice())<(best.len(),best.as_slice())) {
                *best_key=k; *best=p.clone();
            }
            for i in 0..4 {
                if levels[i]==CAPS[i] { continue; }
                let mut next=levels; next[i]+=1; p.push(i);
                visit(start,s,o,next,p,best,best_key,count); p.pop();
            }
        }
        let mut best=Vec::new(); let mut k=key(start,s,o,&[]); let mut n=0;
        visit(start,s,o,start.levels(),&mut Vec::new(),&mut best,&mut k,&mut n);
        (best,n)
    }

    #[test]
    fn exact_small_search_matches_independent_dfs_and_stop_options() {
        for (a,s) in [
            (start([9,4,9,4],10,0),scenario(5,3600)),
            (start([9,4,9,4],0,5000),scenario(3,60)),
            (start([8,5,8,5],0,700),scenario(15,120)),
            (start([10,5,9,5],0,0),scenario(3,1)),
        ] {
            for o in OBJECTIVES {
                let r=search(a,s,o);
                assert!(r.exhaustive_training);
                assert_eq!((r.plan,r.candidates),brute(a,s,o));
            }
        }
        let a=start([9,4,9,4],0,5000);
        let s=scenario(3,1);
        assert!(search(a,s,Objective::Coins).plan.is_empty());
        assert_eq!(search(a,scenario(3,60),Objective::FastestMax)
            .training.censored_max_seconds,6*TRAIN.len() as u64);
    }

    #[test]
    fn maxed_and_censored_are_not_confused() {
        let s=scenario(3,1);
        let r=search(start(CAPS,0,0),s,Objective::FastestMax);
        assert!(r.plan.is_empty());
        assert_eq!((r.candidates,r.held_out.completed,r.held_out.censored_max_seconds),
            (1,HOLDOUT.len() as u32,0));
        assert_eq!(r.held_out,r.held_out_baseline);
        let r=search(start([9,5,10,5],0,0),s,Objective::FastestMax);
        assert_eq!(r.held_out.completed,0);
        assert_eq!(r.held_out.censored_max_seconds,HOLDOUT.len() as u64);
    }

    #[test]
    fn bounded_beam_is_reproducible_and_reports_independent_validation() {
        assert!(TRAIN.iter().all(|s| !HOLDOUT.contains(s)));
        let forecast=&crate::forecast::SEEDS;
        assert!(forecast.iter().all(|s| !TRAIN.contains(s) && !HOLDOUT.contains(s)));
        assert!(forecast.iter().enumerate().all(|(i,s)| !forecast[..i].contains(s)));
        let a=start([0;4],0,0);
        let s=scenario(5,600);
        for o in OBJECTIVES {
            let r=search(a,s,o);
            assert!(!r.exhaustive_training);
            assert_eq!(r,search(a,s,o));
            assert!(!final_score(&r.training,&r.training_baseline,o).is_lt());
            assert_eq!(r.training.samples,TRAIN.len() as u32);
            assert_eq!(r.held_out.samples,HOLDOUT.len() as u32);
            assert_eq!(r.held_out,measure(a,&r.plan,s,&HOLDOUT));
            assert_eq!(r.held_out_baseline,measure(a,&[],s,&HOLDOUT));
            assert!(r.plan.len()<=30 && r.candidates<=1+4*MAX_BEAM as u32*30);
            assert!(r.training_actions<=TRAIN_ACTION_BUDGET);
        }
    }

    #[test]
    fn action_bound_covers_all_supported_horizons_and_depths() {
        // Width is nonincreasing with horizon. Check every allowed horizon,
        // including boundaries; exact small cases never exceed 65 prefixes.
        for h in 1..=progression::MAX_HORIZON {
            let s=scenario(3,h);
            for n in 0..=30 {
                let (w,exact)=width_for(n,s);
                let candidates=if exact {65} else {1+4*w*n};
                let bound=candidates as u64*TRAIN.len() as u64*u64::from(h.div_ceil(GAP));
                assert!(bound<=TRAIN_ACTION_BUDGET);
            }
        }
    }

    #[test]
    fn interactive_profiles_cover_every_depth_and_preset_without_relaxing_budget(){
        for n in 0..=30 {
            for interval in 3..=60 {
                for h in [1,899,900,1800,3600,10800,21600,43200] {
                    let s=scenario(interval,h);
                    let p=profile_for(n,s).expect("all supported inputs fit");
                    let (old,exact)=width_for(n,s);
                    assert!(p.action_bound<=INTERACTIVE_ACTION_LIMIT);
                    assert!(p.beam_width<=old);
                    assert!((3..=4).contains(&p.training_samples));
                    assert_eq!(p.exact,exact);
                    let old_bound=(candidate_bound(n,old,exact)*4+32)*per_run_bound(n,s);
                    if old_bound<=INTERACTIVE_ACTION_LIMIT{
                        assert!(!p.reduced);
                        assert_eq!((p.beam_width,p.training_samples),(old,4));
                    }
                    if exact{assert!(!p.reduced);}
                }
            }
        }
        let p=profile_for(30,scenario(3,43200)).unwrap();
        assert_eq!((p.beam_width,p.training_samples,p.action_bound),(1,3,7_068_750));
        let p=profile_for(30,scenario(5,43200)).unwrap();
        assert_eq!((p.beam_width,p.training_samples,p.action_bound),(1,4,6_391_080));
        let p=profile_for(30,scenario(60,43200)).unwrap();
        assert_eq!((p.beam_width,p.training_samples,p.reduced),(2,4,false));
    }

    #[test]
    fn interactive_long_search_replays_full_horizon_and_keeps_holdout(){
        let a=start([0;4],0,0);
        let s=scenario(3,43200);
        let p=interactive_profile(a,s).unwrap();
        let r=search_interactive(a,s,Objective::FastestMax).unwrap();
        assert!(r.reduced_search);
        assert_eq!(r.beam_width,p.beam_width);
        assert_eq!(r.training.samples,3);
        assert_eq!(r.training,measure(a,&r.plan,s,&TRAIN[..3]));
        assert_eq!(r.training_baseline,measure(a,&[],s,&TRAIN[..3]));
        assert!(!final_score(&r.training,&r.training_baseline,r.objective).is_lt());
        assert_eq!(r.held_out.samples,16);
        assert_eq!(r.held_out,measure(a,&r.plan,s,&HOLDOUT));
        assert_eq!(r.held_out_baseline,measure(a,&[],s,&HOLDOUT));
        assert_eq!(r.held_out.completed,16);
        assert!(r.training_actions+r.held_out.actions+r.held_out_baseline.actions<=p.action_bound);
        assert_eq!(r,search_interactive(a,s,r.objective).unwrap());
    }

    #[test]
    fn unchanged_profiles_retain_original_search_results(){
        for (a,s) in [
            (start([0;4],0,0),scenario(60,43200)),
            (start([9,4,9,4],10,0),scenario(3,43200)),
            (start([0;4],0,0),scenario(5,900)),
        ] {
            assert!(!interactive_profile(a,s).unwrap().reduced);
            for o in OBJECTIVES{
                let r=search_interactive(a,s,o).unwrap();
                assert_eq!(r,search(a,s,o));
                let actual=r.training_actions+r.held_out_baseline.actions+
                    if r.plan.is_empty(){0}else{r.held_out.actions};
                assert!(actual<=action_bound(a,s));
            }
        }
    }

    #[test]
    fn full_yield_search_keeps_budget_and_independent_replay(){
        use crate::progression::CollectPolicy;
        for (a,s) in [
            (start([0,5,0,5],5,100),scenario(3,900)),
            (start([9,4,9,4],10,0),scenario(5,3600)),
            (start([0;4],0,0),scenario(3,43200)),
        ]{
            let full=s.with_collect_policy(CollectPolicy::FullYield);
            assert_eq!(interactive_profile(a,s),interactive_profile(a,full));
            let r=search_interactive(a,full,Objective::FastestMax).unwrap();
            assert_eq!(r.held_out,measure(a,&r.plan,full,&HOLDOUT));
            assert_eq!(r.held_out_baseline,measure(a,&[],full,&HOLDOUT));
            assert_eq!(r.training,measure(a,&r.plan,full,&TRAIN[..r.training.samples as usize]));
            assert!(r.training_actions+r.held_out_baseline.actions+
                if r.plan.is_empty(){0}else{r.held_out.actions}<=action_bound(a,full));
            if r.exhaustive_training{assert_eq!((r.plan,r.candidates),brute(a,full,Objective::FastestMax));}
        }
    }

    #[test]
    fn fastest_prefix_uses_funding_but_final_ranking_never_does() {
        let a=Candidate{plan:vec![0],levels:[1,0,0,0],
            score:Aggregate{funded:4,censored_funding_seconds:40,deficit:0,
                remaining_cost:100,..Aggregate::default()}};
        let b=Candidate{plan:vec![1],levels:[0,1,0,0],
            score:Aggregate{funded:4,censored_funding_seconds:80,deficit:0,
                remaining_cost:50,..Aggregate::default()}};
        assert!(compare(&a,&b,Objective::FastestMax,true).is_gt());
        assert!(compare(&a,&b,Objective::FastestMax,false).is_lt());
    }
}
