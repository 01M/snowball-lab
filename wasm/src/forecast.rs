//! Offline forecasts for an already selected plan and paired next-level
//! payback. No reselection, host calls, timers, storage or outgoing actions.
use crate::catalog::{self,CAPS,Level};
use crate::progression::{self,PlanError,Scenario,Start};

/// Fixed forecast sample, distinct from dev.4 training and held-out seeds.
/// Generated once by a bijective 32-bit avalanche of unique counters, not
/// selected using results. Small model sample, not a population guarantee.
pub(crate) const SEEDS:[u32;64]=[
    0xc4718db0,0x1e0c89a3,0x9a78ed90,0x1f16cf16,
    0x957f7218,0x167a6416,0x8c38e94c,0xe29bc56e,
    0xc2a8371a,0xe660df9a,0x5147547c,0xc7d9508c,
    0x4fbcbd2d,0xd75f2474,0x5f343182,0x5636df82,
    0x63c3ca42,0x70b9596b,0x0681eb73,0x582ea2f5,
    0x0863b2bb,0xf81f5aa7,0x71e35abc,0xfcd4b6bc,
    0xa31e9a99,0x505e91d0,0xdb3f9cc3,0xc0eff23c,
    0x85fddc2a,0xaa69993d,0xa44b73d9,0x16aa8b1a,
    0x2074e0ca,0x6653165f,0xd3c96222,0xbb186d8e,
    0x846b3c73,0x340dcc64,0x5806b48d,0xb5c273aa,
    0xe3f71703,0xc1f6b712,0x0fbd0e67,0xd402f624,
    0x10251941,0x8d3e53cd,0x5e16d68d,0x823b7c76,
    0x7a14d429,0x8e90abbe,0x0455aec1,0x9843f3b5,
    0x886aa6b5,0x8a5d20b0,0x0a20e4ae,0x94375ba2,
    0x62ba79f3,0xadd60996,0x72cf0655,0xdda140a0,
    0x6623d384,0x0e5e18e9,0x052a9ebf,0x392fbd52,
];
pub const SAMPLE_COUNT:usize=SEEDS.len();

/// Nearest-rank empirical outcome quantiles over ALL runs, not only
/// completions. A None quantile is unresolved at the common exclusive
/// horizon. A structurally impossible plan is flagged separately.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct TimingDistribution {
    pub samples:u32,
    pub reached:u32,
    pub p10:Option<u32>,
    pub median:Option<u32>,
    pub p90:Option<u32>,
}
fn distribution(times:&mut [Option<u32>])->TimingDistribution {
    // Option's native order puts None first; explicitly place censoring last.
    times.sort_unstable_by_key(|t|(t.is_none(),t.unwrap_or(0)));
    let n=times.len();
    let reached=times.iter().filter(|x|x.is_some()).count() as u32;
    let quantile=|percent:usize| {
        if n==0 { None } else { times[(n*percent).div_ceil(100)-1] }
    };
    TimingDistribution{samples:n as u32,reached,p10:quantile(10),
        median:quantile(50),p90:quantile(90)}
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct MaxForecast {
    pub horizon:u32,
    /// False if the plan does not include every remaining level.
    pub plan_can_reach_max:bool,
    pub timing:TimingDistribution,
    pub actions:u64,
}

/// Evaluate exactly the supplied fixed plan (for example the optimizer
/// winner). Do not extend a partial plan or choose another based on SEEDS.
pub fn time_to_max(start:Start,plan:&[usize],scenario:Scenario)
    -> Result<MaxForecast,PlanError>
{
    let planned=progression::validate_plan(start,plan)?;
    let mut times=[None;SAMPLE_COUNT];
    let mut actions=0u64;
    for (slot,seed) in times.iter_mut().zip(SEEDS) {
        let out=progression::simulate(start,plan,scenario,seed)?;
        *slot=out.max_at;
        actions+=u64::from(out.actions);
    }
    Ok(MaxForecast{horizon:scenario.horizon(),plan_can_reach_max:planned==CAPS,
        timing:distribution(&mut times),actions})
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct PaybackForecast {
    pub horizon:u32,
    pub upgrade:Level,
    /// All three distributions measure elapsed seconds from scenario start
    /// over all runs, including those in which the purchase never happened.
    pub purchase:TimingDistribution,
    pub first_recovery:TimingDistribution,
    pub sustained_recovery:TimingDistribution,
    /// Conditional duration sums: divide only by the corresponding reached
    /// count, never by all samples. None/zero completions means no estimate.
    pub first_after_purchase_sum:u64,
    pub sustained_after_purchase_sum:u64,
    pub ending_delta_sum:i64,
    pub hits_delta_sum:i64,
    pub profitable:u32,
    pub tied:u32,
    pub unprofitable:u32,
    pub actions:u64,
}

/// Payback of one next-level upgrade in isolation, relative to no purchase.
/// Net balance includes price and time spent purchasing; time spent saving
/// is included in elapsed distributions. Not marginal attribution inside a
/// multi-upgrade plan, nor a guarantee that recovery persists after horizon.
pub fn upgrade_payback(start:Start,index:usize,scenario:Scenario)
    -> Result<PaybackForecast,PlanError>
{
    progression::validate_plan(start,&[index])?;
    let upgrade=catalog::reference(index,start.levels()[index]+1)
        .expect("validated next level");
    let mut purchase=[None;SAMPLE_COUNT];
    let mut first=[None;SAMPLE_COUNT];
    let mut sustained=[None;SAMPLE_COUNT];
    let (mut first_sum,mut sustained_sum,mut actions)=(0u64,0u64,0u64);
    let (mut ending_delta,mut hits_delta)=(0i64,0i64);
    let (mut profitable,mut tied,mut unprofitable)=(0u32,0u32,0u32);
    for (i,seed) in SEEDS.into_iter().enumerate() {
        let r=progression::payback_run(start,index,scenario,seed)?;
        purchase[i]=r.purchased; first[i]=r.first_recovery; sustained[i]=r.sustained_recovery;
        if let Some(at)=r.purchased {
            if let Some(t)=r.first_recovery { first_sum+=u64::from(t-at); }
            if let Some(t)=r.sustained_recovery { sustained_sum+=u64::from(t-at); }
        }
        let delta=r.bought_outcome.coins as i64-r.baseline_outcome.coins as i64;
        ending_delta+=delta;
        hits_delta+=i64::from(r.bought_outcome.hits)-i64::from(r.baseline_outcome.hits);
        match delta.cmp(&0) {
            std::cmp::Ordering::Greater=>profitable+=1,
            std::cmp::Ordering::Equal=>tied+=1,
            std::cmp::Ordering::Less=>unprofitable+=1,
        }
        actions+=u64::from(r.bought_outcome.actions)+u64::from(r.baseline_outcome.actions);
    }
    Ok(PaybackForecast{horizon:scenario.horizon(),upgrade,
        purchase:distribution(&mut purchase),first_recovery:distribution(&mut first),
        sustained_recovery:distribution(&mut sustained),
        first_after_purchase_sum:first_sum,sustained_after_purchase_sum:sustained_sum,
        ending_delta_sum:ending_delta,hits_delta_sum:hits_delta,profitable,tied,unprofitable,actions})
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::GAP;
    use crate::optimizer::{self,Objective};
    fn start(levels:[u32;4],balls:u32,coins:u32)->Start {
        Start::hypothetical(levels,balls,coins).unwrap()
    }
    fn scenario(interval:u32,horizon:u32)->Scenario {
        Scenario::new(interval,horizon).unwrap()
    }

    #[test]
    fn nearest_rank_keeps_noncompletions_in_the_denominator() {
        let mut t=[Some(8),None,Some(3),None,Some(1),None,Some(7),None,Some(2),Some(6)];
        let r=distribution(&mut t);
        assert_eq!((r.samples,r.reached,r.p10,r.median,r.p90),
            (10,6,Some(1),Some(7),None));
        let r=distribution(&mut [None;10]);
        assert_eq!((r.reached,r.p10,r.median,r.p90),(0,None,None,None));
        let r=distribution(&mut [Some(0);10]);
        assert_eq!((r.reached,r.p10,r.median,r.p90),(10,Some(0),Some(0),Some(0)));
    }

    #[test]
    fn max_forecast_distinguishes_partial_censored_and_already_max() {
        let a=start([9,5,10,5],0,769); let s=scenario(5,1);
        let partial=time_to_max(a,&[],s).unwrap();
        assert!(!partial.plan_can_reach_max);
        assert_eq!((partial.timing.reached,partial.timing.median),(0,None));
        let censored=time_to_max(start([9,5,10,5],0,0),&[0],s).unwrap();
        assert!(censored.plan_can_reach_max);
        assert_eq!((censored.timing.reached,censored.timing.median),(0,None));
        for (a,p) in [(a,vec![0]),(start(CAPS,0,0),vec![])] {
            let r=time_to_max(a,&p,s).unwrap();
            assert!(r.plan_can_reach_max);
            assert_eq!(r.timing.reached,SAMPLE_COUNT as u32);
            assert_eq!((r.timing.p10,r.timing.median,r.timing.p90),(Some(0),Some(0),Some(0)));
        }
        assert_eq!(time_to_max(a,&[0,0],s),Err(PlanError::AboveCap{step:1}));
    }

    #[test]
    fn max_forecast_replays_selected_plan_without_reselection() {
        let a=start([9,4,9,4],10,0);
        let s=scenario(5,3600);
        let selected=optimizer::search(a,s,Objective::FastestMax);
        let actual=time_to_max(a,&selected.plan,s).unwrap();
        let mut expected:Vec<_>=SEEDS.iter().map(|seed|
            progression::simulate(a,&selected.plan,s,*seed).unwrap().max_at).collect();
        assert_eq!(actual.timing,distribution(&mut expected));
        assert_eq!(actual,time_to_max(a,&selected.plan,s).unwrap());
        assert_eq!(selected.plan.len(),4);
        assert!(actual.actions<=SAMPLE_COUNT as u64*u64::from(s.horizon().div_ceil(GAP)));
    }

    #[test]
    fn payback_distinguishes_no_purchase_loss_and_recovery() {
        let s=scenario(3,1);
        let r=upgrade_payback(start([0;4],0,0),1,s).unwrap();
        assert_eq!((r.purchase.reached,r.first_recovery.reached,r.sustained_recovery.reached),
            (0,0,0));
        assert_eq!((r.ending_delta_sum,r.tied),(0,SAMPLE_COUNT as u32));
        let r=upgrade_payback(start([0;4],0,30),1,s).unwrap();
        assert_eq!(r.purchase.median,Some(0));
        assert_eq!((r.first_recovery.reached,r.sustained_recovery.reached),(0,0));
        assert_eq!(r.ending_delta_sum,-30*SAMPLE_COUNT as i64);
        assert_eq!(r.unprofitable,SAMPLE_COUNT as u32);
        let r=upgrade_payback(start([0;4],0,30),1,scenario(5,3600)).unwrap();
        assert_eq!(r.sustained_recovery.reached,SAMPLE_COUNT as u32);
        assert_eq!(r.profitable,SAMPLE_COUNT as u32);
        assert_eq!(upgrade_payback(start(CAPS,0,0),0,s),Err(PlanError::AboveCap{step:0}));
        assert_eq!(upgrade_payback(start([0;4],0,0),99,s),Err(PlanError::UnknownUpgrade{step:0}));
    }

    #[test]
    fn payback_aggregates_match_public_evaluator_and_bound_work() {
        let a=start([2,2,2,2],5,80); let s=scenario(5,1800);
        for index in 0..4 {
            let r=upgrade_payback(a,index,s).unwrap();
            let mut delta=0i64; let mut hits=0i64;
            for seed in SEEDS {
                let x=progression::simulate(a,&[index],s,seed).unwrap();
                let y=progression::simulate(a,&[],s,seed).unwrap();
                delta+=x.coins as i64-y.coins as i64;
                hits+=i64::from(x.hits)-i64::from(y.hits);
            }
            assert_eq!((r.ending_delta_sum,r.hits_delta_sum),(delta,hits));
            assert_eq!(r.profitable+r.tied+r.unprofitable,SAMPLE_COUNT as u32);
            assert!(r.sustained_recovery.reached<=r.first_recovery.reached);
            assert!(r.first_recovery.reached<=r.purchase.reached);
            assert!(r.actions<=2*SAMPLE_COUNT as u64*u64::from(s.horizon().div_ceil(GAP)));
            assert_eq!(r,upgrade_payback(a,index,s).unwrap());
        }
    }
}
