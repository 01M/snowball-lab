//! UI-independent, explicit-request economy workspace. Redraw/read paths
//! never compute a search or forecast. No persistence or host operations.
use crate::catalog::{Remaining,RemainingError,ShopEvidence};
use crate::core::TrackerView;
use crate::economy::{Shop,OBSERVED_THROW_COOLDOWN,MAX_INTERVAL};
use crate::forecast::{self,MaxForecast,PaybackForecast};
use crate::history::Quote;
use crate::optimizer::{self,Objective,SearchResult};
use crate::progression::{self,CollectPolicy,PlanError,Scenario,Start};

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Settings {
    interval:u32,
    horizon_index:usize,
    collect_policy:CollectPolicy,
}
impl Settings {
    pub const HORIZONS:[u32;6]=[900,1800,3600,10800,21600,43200];
    pub const DEFAULT:Self=Self{interval:5,horizon_index:2,collect_policy:CollectPolicy::AnySpace};
    pub fn interval(self)->u32 { self.interval }
    pub fn horizon(self)->u32 { Self::HORIZONS[self.horizon_index] }
    pub fn adjust_interval(&mut self,delta:i32) {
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
    pub fn collect_policy(self)->CollectPolicy{self.collect_policy}
    pub fn set_collect_policy(&mut self,policy:CollectPolicy){self.collect_policy=policy;}
    pub fn scenario(self)->Scenario {
        Scenario::new(self.interval(),self.horizon()).expect("validated controls")
            .with_collect_policy(self.collect_policy)
    }
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Scope {
    pub account:u64,
    pub epoch:u64,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct Key { scope:Scope,start:Start,settings:Settings }

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ContextError { NoAccount, NoFreshStats, Reference(RemainingError) }

/// Obtain anew from the currently scoped tracker and current shop/history
/// on every read/explicit request. No stored quote becomes purchase evidence.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Context { key:Key, remaining:Remaining, saved_available:bool }
impl Context {
    pub fn from_observed(scope:Scope,t:&TrackerView,shop:Option<&Shop>,
        saved:&[Quote],settings:Settings)->Result<Self,ContextError>
    {
        if scope.account==0 { return Err(ContextError::NoAccount); }
        let s=t.state.as_ref().filter(|_|t.stale.is_none())
            .ok_or(ContextError::NoFreshStats)?;
        let (start,remaining)=Start::from_observed(s,shop,saved)
            .map_err(ContextError::Reference)?;
        Ok(Self{key:Key{scope,start,settings},remaining,saved_available:true})
    }
    /// Host must pass the account-local mismatch latch and real history
    /// availability. An empty slice alone cannot establish availability.
    pub fn from_evidence(scope:Scope,t:&TrackerView,shop:Option<&Shop>,
        saved:&[Quote],settings:Settings,evidence:ShopEvidence,saved_available:bool)
        ->Result<Self,ContextError>
    {
        if scope.account==0{return Err(ContextError::NoAccount);}
        if t.state.is_none()||t.stale.is_some(){return Err(ContextError::NoFreshStats);}
        evidence.check().map_err(ContextError::Reference)?;
        let mut c=Self::from_observed(scope,t,shop,saved,settings)?;
        c.saved_available=saved_available;Ok(c)
    }
    pub fn saved_available(self)->bool{self.saved_available}
    pub fn start(self)->Start { self.key.start }
    pub fn settings(self)->Settings { self.key.settings }
    pub fn remaining(self)->Remaining { self.remaining }
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Task {
    Strategy(Objective),
    /// No implicit search. Requires a current FastestMax result.
    MaxForecast,
    Payback(usize),
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum RequestError { MissingMaxStrategy, InvalidPlan(PlanError), InteractiveBudget, FrozenUnavailable }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum RunStatus { Reused, Computed{actions:u64} }

/// Provisional synchronous UI ceiling; not a host latency guarantee.
pub const INTERACTIVE_ACTION_LIMIT:u64=optimizer::INTERACTIVE_ACTION_LIMIT;
pub fn strategy_profile(c:Context)->Option<optimizer::SearchProfile>{
    optimizer::interactive_profile(c.start(),c.settings().scenario())
}
pub fn strategy_bound(c:Context)->u64 {
    optimizer::action_bound(c.start(),c.settings().scenario())
}
pub fn strategy_allowed(c:Context)->bool { strategy_bound(c)<=INTERACTIVE_ACTION_LIMIT }

/// All interactive tasks are gated independently; forecasts never include
/// an implicit search. The bound is conservative even for already MAX.
pub fn task_bound(c:Context,task:Task)->u64 {
    match task {
        Task::Strategy(_)=>strategy_bound(c),
        Task::MaxForecast|Task::Payback(_)=>{
            let runs=forecast::SAMPLE_COUNT as u64*if matches!(task,Task::Payback(_)){2}else{1};
            runs*u64::from(c.settings().horizon().div_ceil(crate::economy::GAP))
        }
    }
}
/// Current plan prerequisite, not satisfied by an outdated strategy.
pub fn max_ready(w:&Workspace,c:&Context)->bool {
    matches!(w.view(Some(c)),View::Current(r) if r.strategy(Objective::FastestMax).is_some())
}
/// Frozen forecasts are only offered for ordinary inventory/balance drift,
/// not changed levels, controls, account epoch or invalid evidence. The
/// caller must obtain a fresh validated context before using this predicate.
pub fn frozen_max_ready(w:&Workspace,c:&Context)->bool {
    matches!(w.view(Some(c)),View::Outdated(r)
        if r.context.key.settings==c.key.settings
        && r.context.start().levels()==c.start().levels()
        && r.strategy(Objective::FastestMax).is_some())
}

/// Conditional mean of actual completions, recovered from the ranking sum.
/// Never display the artificial horizon penalties as completion times.
pub fn completed_mean(a:optimizer::Aggregate,horizon:u32)->Option<u32>{
    if a.completed==0||a.completed>a.samples||horizon==0{return None;}
    let penalty=u64::from(a.samples-a.completed)*u64::from(horizon);
    let sum=a.censored_max_seconds.checked_sub(penalty)?;
    if sum>=u64::from(a.completed)*u64::from(horizon){return None;}
    recovered_mean(sum,a.completed)
}

/// A primary-goal warning based only on evaluation, never a reselection.
pub fn validation_weaker(r:&SearchResult)->bool{
    let (a,b)=(r.held_out,r.held_out_baseline);
    if a.samples==0||a.samples!=b.samples{return false;}
    match r.objective{
        Objective::Hits=>a.hits<b.hits,
        Objective::Coins=>a.coins<b.coins,
        Objective::FastestMax=>a.completed<b.completed||
            (a.completed==b.completed&&if a.completed==0{a.deficit>b.deficit}
                else{a.censored_max_seconds>b.censored_max_seconds}),
    }
}
/// Missing quantile means not reached in the common exclusive horizon.
pub fn timing_values(t:forecast::TimingDistribution)->[Option<u32>;3] {
    [t.p10,t.median,t.p90]
}
/// Means for presentation, never divide by zero or substitute a missing
/// duration with zero. Signed deltas keep the negative direction.
pub fn signed_mean(sum:i64,n:u32)->Option<f64> {
    (n>0).then(||sum as f64/f64::from(n))
}
/// Rounded whole seconds among only the runs that recovered. No recovery
/// is unavailable, rather than a zero-duration return.
pub fn recovered_mean(sum:u64,reached:u32)->Option<u32> {
    let n=u64::from(reached);
    if n==0{return None;}
    u32::try_from(sum/n+u64::from(sum%n>=n.div_ceil(2))).ok()
}

/// Reference prices and intended resulting levels, not executed purchases.
pub fn plan_steps(start:Start,plan:&[usize])->Result<Vec<crate::catalog::Level>,PlanError> {
    progression::validate_plan(start,plan)?;
    let mut levels=start.levels();
    Ok(plan.iter().map(|&i|{
        levels[i]+=1;
        crate::catalog::reference(i,levels[i]).expect("validated plan")
    }).collect())
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct PlanSummary {pub planned:usize,pub omitted:usize,pub planned_cost:u64}
pub fn plan_summary(start:Start,plan:&[usize])->Result<PlanSummary,PlanError>{
    let steps=plan_steps(start,plan)?;
    let remaining:usize=(0..4).map(|i|(crate::catalog::CAPS[i]-start.levels()[i]) as usize).sum();
    Ok(PlanSummary{planned:steps.len(),omitted:remaining-steps.len(),
        planned_cost:steps.iter().map(|s|u64::from(s.cost)).sum()})
}

fn slot(o:Objective)->usize {
    match o { Objective::Hits=>0,Objective::Coins=>1,Objective::FastestMax=>2 }
}

#[derive(Clone,Debug)]
pub struct Results {
    context:Context,
    strategies:[Option<SearchResult>;3],
    max:Option<MaxForecast>,
    payback:[Option<PaybackForecast>;4],
}
impl Results {
    fn new(context:Context)->Self {
        Self{context,strategies:Default::default(),max:None,payback:[None;4]}
    }
    pub fn context(&self)->Context { self.context }
    pub fn strategy(&self,o:Objective)->Option<&SearchResult> {
        self.strategies[slot(o)].as_ref()
    }
    pub fn max_forecast(&self)->Option<&MaxForecast> { self.max.as_ref() }
    pub fn payback(&self,index:usize)->Option<&PaybackForecast> {
        self.payback.get(index)?.as_ref()
    }
}

#[derive(Clone,Copy,Debug)]
pub enum View<'a> {
    Empty,
    Current(&'a Results),
    /// Explicit frozen snapshot; UI must show original inputs and an
    /// outdated label, not combine it with current stats or settings.
    Outdated(&'a Results),
}

#[derive(Default,Debug)]
pub struct Workspace { last:Option<Results> }
impl Workspace {
    pub const fn new()->Self { Self{last:None} }
    pub fn clear(&mut self) { self.last=None; }
    pub fn has_snapshot(&self)->bool { self.last.is_some() }

    /// The host calls this on state transitions and account changes, even
    /// when Economy isn't visible. Invalid evidence clears the snapshot.
    /// A valid same-account drift retains only the previous input snapshot.
    pub fn observe(&mut self,context:Option<&Context>) {
        if let Some(old)=self.last.as_ref() {
            if context.is_none_or(|c|c.key.scope!=old.context.key.scope) {
                self.clear();
            }
        }
    }

    /// Pure lookup. A stale/invalid context and different account epoch
    /// never expose any previous results, even if observe was not called.
    pub fn view(&self,context:Option<&Context>)->View<'_> {
        let (Some(c),Some(old))=(context,self.last.as_ref()) else {return View::Empty;};
        if c.key.scope!=old.context.key.scope { return View::Empty; }
        if c.key==old.context.key { View::Current(old) } else { View::Outdated(old) }
    }

    /// UI gate before any search, including queued/disabled button presses.
    /// No truncated plan is returned as a full search.
    pub fn calculate_strategy_interactive(&mut self,c:Context,o:Objective)
        ->Result<RunStatus,RequestError>
    {
        self.calculate_interactive(c,Task::Strategy(o))
    }
    pub fn calculate_interactive(&mut self,c:Context,task:Task)->Result<RunStatus,RequestError>{
        self.observe(Some(&c));
        let allowed=match task{Task::Strategy(_)=>strategy_allowed(c),
            _=>task_bound(c,task)<=INTERACTIVE_ACTION_LIMIT};
        if !allowed { return Err(RequestError::InteractiveBudget); }
        self.calculate(c,task)
    }

    /// Separate explicit request against the retained original snapshot.
    /// No rebasing, replacement, metadata refresh or implicit strategy search.
    /// None means invalid evidence; observe() clears the snapshot first.
    pub fn calculate_frozen_max(&mut self,current:Option<&Context>)->Result<RunStatus,RequestError>{
        self.observe(current);
        let c=current.ok_or(RequestError::FrozenUnavailable)?;
        if !frozen_max_ready(self,c){return Err(RequestError::FrozenUnavailable);}
        let r=self.last.as_mut().expect("checked frozen snapshot");
        let original=r.context;
        if task_bound(original,Task::MaxForecast)>INTERACTIVE_ACTION_LIMIT{
            return Err(RequestError::InteractiveBudget);
        }
        if r.max.is_some(){return Ok(RunStatus::Reused);}
        let plan=&r.strategy(Objective::FastestMax).expect("checked strategy").plan;
        let result=forecast::time_to_max(original.start(),plan,original.settings().scenario())
            .map_err(RequestError::InvalidPlan)?;
        r.max=Some(result);
        Ok(RunStatus::Computed{actions:result.actions})
    }

    /// The normal explicit calculation entry point. The caller must revalidate the
    /// current context and active page/account epoch at the explicit press.
    /// Invalid requests do not start a search or replace a valid snapshot.
    pub fn calculate(&mut self,c:Context,task:Task)->Result<RunStatus,RequestError> {
        self.observe(Some(&c));
        let current=matches!(self.view(Some(&c)),View::Current(_));
        if task==Task::MaxForecast && (!current ||
            self.last.as_ref().and_then(|r|r.strategy(Objective::FastestMax)).is_none()) {
            return Err(RequestError::MissingMaxStrategy);
        }
        if let Task::Payback(i)=task {
            progression::validate_plan(c.start(),&[i]).map_err(RequestError::InvalidPlan)?;
        }
        if matches!(task,Task::Strategy(_))&&!strategy_allowed(c){return Err(RequestError::InteractiveBudget);}
        if !current { self.last=Some(Results::new(c)); }
        let r=self.last.as_mut().expect("current snapshot");
        // Source metadata can improve (e.g. matching shop) without changing
        // numeric inputs. Preserve the currently validated metadata.
        r.context=c;
        let s=c.settings().scenario();
        let start=c.start();
        let actions=match task {
            Task::Strategy(o)=>{
                if r.strategies[slot(o)].is_some() { return Ok(RunStatus::Reused); }
                let result=optimizer::search_interactive(start,s,o).ok_or(RequestError::InteractiveBudget)?;
                let actions=result.training_actions+result.held_out_baseline.actions+
                    if result.plan.is_empty(){0}else{result.held_out.actions};
                r.strategies[slot(o)]=Some(result);
                actions
            }
            Task::MaxForecast=>{
                if r.max.is_some() { return Ok(RunStatus::Reused); }
                let plan=&r.strategy(Objective::FastestMax).expect("checked above").plan;
                let result=forecast::time_to_max(start,plan,s).map_err(RequestError::InvalidPlan)?;
                r.max=Some(result);
                result.actions
            }
            Task::Payback(i)=>{
                if r.payback[i].is_some() { return Ok(RunStatus::Reused); }
                let result=forecast::upgrade_payback(start,i,s).map_err(RequestError::InvalidPlan)?;
                r.payback[i]=Some(result);
                result.actions
            }
        };
        Ok(RunStatus::Computed{actions})
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::CAPS;
    use crate::core::{Stats,Tracker,Response};
    use crate::economy::Offer;

    fn tracker(levels:[u32;4],balls:u32,coins:u32)->Tracker {
        let mut t=Tracker::default();
        let s=Stats{balls,capacity:crate::catalog::reference_effect(0,levels[0]).unwrap(),
            coins,hits:0,misses:0,times_hit:0,collected:0,
            chance:crate::catalog::reference_effect(2,levels[2]).unwrap(),
            cooldown:crate::catalog::reference_effect(3,levels[3]).unwrap(),
            upgrades:std::array::from_fn(|i|(levels[i],CAPS[i]))};
        t.apply(1,1,Response::Stats(s));t
    }
    fn context(t:&Tracker,account:u64,epoch:u64,settings:Settings)->Context {
        Context::from_observed(Scope{account,epoch},&t.view(),None,&[],settings).unwrap()
    }
    fn short()->Settings {
        let mut s=Settings::DEFAULT;s.adjust_horizon(-99);s
    }

    #[test]
    fn interactive_bound_allows_long_and_preserves_snapshot_identity(){
        let t=tracker([0;4],0,0);
        let short=context(&t,42,1,short());
        let mut settings=Settings::DEFAULT;settings.adjust_horizon(99);
        let long=context(&t,42,1,settings);
        assert!(strategy_allowed(short));
        assert!(strategy_allowed(context(&t,42,1,Settings::DEFAULT)));
        assert!(strategy_allowed(long));
        assert!(strategy_profile(long).unwrap().reduced);
        let mut w=Workspace::new();
        let RunStatus::Computed{actions}=w.calculate_strategy_interactive(short,Objective::Hits)
            .unwrap() else {panic!("expected calculation");};
        assert!(actions<=strategy_bound(short));
        assert_eq!(w.calculate_strategy_interactive(short,Objective::Hits),Ok(RunStatus::Reused));
        assert!(matches!(w.view(Some(&long)),View::Outdated(_)));
        assert_eq!(w.calculate_interactive(long,Task::MaxForecast),Err(RequestError::MissingMaxStrategy));
        let RunStatus::Computed{actions}=w.calculate_strategy_interactive(long,Objective::FastestMax)
            .unwrap()else{panic!("expected long calculation");};
        assert!(actions<=strategy_bound(long));
        assert!(max_ready(&w,&long));
        assert!(matches!(w.view(Some(&short)),View::Outdated(_)));
        assert!(matches!(w.calculate_interactive(long,Task::MaxForecast),Ok(RunStatus::Computed{..})));
        assert_eq!(w.calculate_interactive(long,Task::MaxForecast),Ok(RunStatus::Reused));
        assert_eq!(w.calculate_strategy_interactive(long,Objective::FastestMax),Ok(RunStatus::Reused));
        let max=tracker(CAPS,35,0);
        assert!(strategy_allowed(context(&max,42,1,settings)));
        let near=tracker([9,4,9,4],10,0);
        assert!(strategy_allowed(context(&near,42,1,settings)));
    }

    #[test]
    fn ordered_steps_repeat_levels_and_reject_invalid_sequences() {
        let t=tracker([8,5,9,5],5,0);
        let c=context(&t,42,1,short());
        let rows=plan_steps(c.start(),&[0,2,0]).unwrap();
        assert_eq!(rows.iter().map(|r|(r.index,r.level,r.cost)).collect::<Vec<_>>(),
            vec![(0,9,513),(2,10,1718),(0,10,769)]);
        assert!(plan_steps(c.start(),&[]).unwrap().is_empty());
        assert_eq!(plan_steps(c.start(),&[0,0,0]),Err(PlanError::AboveCap{step:2}));
    }

    #[test]
    fn forecast_tasks_are_independently_bounded_and_require_current_max() {
        let t=tracker([9,4,9,4],10,4000);
        let mut s=Settings::DEFAULT;s.adjust_horizon(99);
        let c=context(&t,42,1,s);
        assert_eq!(task_bound(c,Task::MaxForecast),1_382_400);
        assert_eq!(task_bound(c,Task::Payback(1)),2_764_800);
        let mut w=Workspace::new();
        assert!(!max_ready(&w,&c));
        assert_eq!(w.calculate_interactive(c,Task::MaxForecast),Err(RequestError::MissingMaxStrategy));
        let short=context(&t,42,1,short());
        w.calculate_interactive(short,Task::Strategy(Objective::FastestMax)).unwrap();
        assert!(max_ready(&w,&short));assert!(!max_ready(&w,&c));
        let RunStatus::Computed{actions}=w.calculate_interactive(short,Task::MaxForecast).unwrap()
            else {panic!("expected forecast");};
        assert!(actions<=task_bound(short,Task::MaxForecast));
        let RunStatus::Computed{actions}=w.calculate_interactive(short,Task::Payback(1)).unwrap()
            else {panic!("expected payback");};
        assert!(actions<=task_bound(short,Task::Payback(1)));
        assert_eq!(w.calculate_interactive(short,Task::MaxForecast),Ok(RunStatus::Reused));
        assert_eq!(w.calculate_interactive(short,Task::Payback(1)),Ok(RunStatus::Reused));
        assert!(max_ready(&w,&short));
        let View::Current(r)=w.view(Some(&short))else{panic!("missing");};
        assert!(r.max_forecast().is_some()&&r.payback(1).is_some());
        assert!(r.payback(0).is_none());
    }

    #[test]
    fn presentation_preserves_zero_censoring_and_signed_means() {
        let t=forecast::TimingDistribution{samples:64,reached:32,p10:Some(0),median:Some(60),p90:None};
        assert_eq!(timing_values(t),[Some(0),Some(60),None]);
        assert_eq!(signed_mean(-64,64),Some(-1.0));
        assert_eq!(signed_mean(0,64),Some(0.0));
        assert_eq!(signed_mean(0,0),None);
        assert_eq!(recovered_mean(0,0),None);
        assert_eq!(recovered_mean(0,1),Some(0));
        assert_eq!(recovered_mean(119,2),Some(60));
        assert_eq!(recovered_mean(118,2),Some(59));
        assert_eq!(recovered_mean(u64::MAX,1),None);
    }

    #[test]
    fn discarded_shop_conflict_blocks_new_calculation_until_matching_evidence(){
        let mut t=tracker([9,5,10,5],5,769);
        let scope=Scope{account:42,epoch:1};
        let settings=short();
        let mut evidence=ShopEvidence::new();
        let mut q=Shop{coins:769,levels:[(9,10),(5,5),(10,10),(5,5)],
            current:[32,6,90,10],offers:vec![Offer{index:0,value:35,cost:769}]};
        let mut w=Workspace::new();
        let c=Context::from_evidence(scope,&t.view(),None,&[],settings,evidence,false).unwrap();
        assert!(!c.saved_available());
        w.calculate_interactive(c,Task::Payback(0)).unwrap();
        q.coins=768;
        evidence.observe(t.state.as_ref(),&q);
        assert_eq!(evidence.check(),Err(RemainingError::ShopBalanceMismatch));
        // Host discards this quote, but the next redraw and press still fail.
        let blocked=Context::from_evidence(scope,&t.view(),None,&[],settings,evidence,false);
        assert_eq!(blocked,Err(ContextError::Reference(RemainingError::ShopBalanceMismatch)));
        w.observe(blocked.ok().as_ref());assert!(!w.has_snapshot());
        let fresh=t.state.clone().unwrap();t.apply(2,2,Response::Stats(fresh));
        assert_eq!(Context::from_evidence(scope,&t.view(),None,&[],settings,evidence,true),
            Err(ContextError::Reference(RemainingError::ShopBalanceMismatch)));
        q.coins=769;q.current[0]=33;
        evidence.observe(t.state.as_ref(),&q);
        assert_eq!(evidence.check(),Err(RemainingError::ShopMismatch));
        q.current[0]=32;
        evidence.observe(None,&q);
        assert_eq!(evidence.check(),Err(RemainingError::ShopNeedsStats));
        assert_eq!(ShopEvidence::new().check(),Ok(()));
        q.current[1]=7;
        evidence.observe(t.state.as_ref(),&q);
        assert_eq!(evidence.check(),Err(RemainingError::Effects));
        q.current[1]=6;q.offers[0].cost=770;
        evidence.observe(t.state.as_ref(),&q);
        assert_eq!(evidence.check(),Err(RemainingError::RemainingConflict{index:0,level:10}));
        q.offers[0].cost=769;evidence.observe(t.state.as_ref(),&q);
        let recovered=Context::from_evidence(scope,&t.view(),Some(&q),&[],settings,evidence,true).unwrap();
        assert!(recovered.saved_available());
        assert!(matches!(w.calculate_interactive(recovered,Task::Payback(0)),Ok(RunStatus::Computed{..})));
    }

    #[test]
    fn snapshot_keeps_history_availability_when_inputs_drift(){
        let mut t=tracker([9,5,10,5],5,769);
        let scope=Scope{account:42,epoch:1};
        let evidence=ShopEvidence::new();
        let c=Context::from_evidence(scope,&t.view(),None,&[],short(),evidence,false).unwrap();
        let mut w=Workspace::new();w.calculate(c,Task::Payback(0)).unwrap();
        let same=Context::from_evidence(scope,&t.view(),None,&[],short(),evidence,true).unwrap();
        assert!(matches!(w.view(Some(&same)),View::Current(_)));
        assert!(same.saved_available());
        t.apply(2,2,Response::Throw{hit:true,reward:10,left:4});
        let drift=Context::from_evidence(scope,&t.view(),None,&[],short(),evidence,true).unwrap();
        let View::Outdated(r)=w.view(Some(&drift))else{panic!("missing frozen snapshot");};
        assert!(!r.context().saved_available());
    }

    #[test]
    fn collection_policy_is_part_of_cache_and_forecast_identity(){
        let t=tracker([9,4,9,4],10,4000);
        let legacy=context(&t,42,1,short());
        let mut settings=short();settings.set_collect_policy(CollectPolicy::FullYield);
        let full=context(&t,42,1,settings);
        assert_eq!(legacy.settings().collect_policy(),CollectPolicy::AnySpace);
        assert_eq!(full.settings().scenario().collect_policy(),CollectPolicy::FullYield);
        assert_eq!(strategy_bound(legacy),strategy_bound(full));
        let mut w=Workspace::new();
        w.calculate_interactive(legacy,Task::Strategy(Objective::FastestMax)).unwrap();
        let View::Outdated(r)=w.view(Some(&full))else{panic!("policy must invalidate identity");};
        assert_eq!(r.context().settings().collect_policy(),CollectPolicy::AnySpace);
        assert_eq!(w.calculate_interactive(full,Task::MaxForecast),Err(RequestError::MissingMaxStrategy));
        w.calculate_interactive(full,Task::Strategy(Objective::FastestMax)).unwrap();
        w.calculate_interactive(full,Task::MaxForecast).unwrap();
        w.calculate_interactive(full,Task::Payback(1)).unwrap();
        let View::Current(r)=w.view(Some(&full))else{panic!("missing");};
        let plan=&r.strategy(Objective::FastestMax).unwrap().plan;
        assert_eq!(r.max_forecast().unwrap(),&forecast::time_to_max(full.start(),plan,settings.scenario()).unwrap());
        assert_eq!(r.payback(1).unwrap(),&forecast::upgrade_payback(full.start(),1,settings.scenario()).unwrap());
        assert_eq!(w.calculate_interactive(full,Task::Payback(1)),Ok(RunStatus::Reused));
    }

    #[test]
    fn frozen_max_forecast_preserves_original_snapshot_and_other_slots(){
        let mut t=tracker([9,5,10,5],5,769);
        let c=context(&t,42,1,short());
        let mut w=Workspace::new();
        w.calculate_interactive(c,Task::Strategy(Objective::FastestMax)).unwrap();
        w.calculate_interactive(c,Task::Payback(0)).unwrap();
        let View::Current(r)=w.view(Some(&c))else{panic!("missing");};
        let plan=r.strategy(Objective::FastestMax).unwrap().clone();
        let payback=*r.payback(0).unwrap();
        t.apply(2,2,Response::Throw{hit:true,reward:10,left:4});
        let live=context(&t,42,1,short());
        assert!(frozen_max_ready(&w,&live));
        assert!(!max_ready(&w,&live));
        assert_eq!(w.calculate_interactive(live,Task::MaxForecast),Err(RequestError::MissingMaxStrategy));
        let RunStatus::Computed{actions}=w.calculate_frozen_max(Some(&live)).unwrap()
            else{panic!("expected forecast");};
        assert!(actions<=task_bound(c,Task::MaxForecast));
        let View::Outdated(r)=w.view(Some(&live))else{panic!("must remain outdated");};
        assert_eq!(r.context(),c);
        assert_eq!(r.strategy(Objective::FastestMax),Some(&plan));
        assert_eq!(r.payback(0),Some(&payback));
        assert_eq!(r.max_forecast(),Some(&forecast::time_to_max(c.start(),&plan.plan,c.settings().scenario()).unwrap()));
        assert_eq!(w.calculate_frozen_max(Some(&live)),Ok(RunStatus::Reused));
        assert_eq!(w.calculate_frozen_max(Some(&c)),Err(RequestError::FrozenUnavailable));
    }

    #[test]
    fn frozen_max_rejects_changed_settings_levels_scope_and_invalid_evidence(){
        let t=tracker([9,4,9,4],5,4000);
        let c=context(&t,42,1,short());
        let mut w=Workspace::new();
        w.calculate_interactive(c,Task::Strategy(Objective::FastestMax)).unwrap();
        let live=tracker([9,4,9,4],4,4010);
        let changed_levels=tracker([10,4,9,4],4,4010);
        let mut settings=short();settings.adjust_interval(1);
        let mut policy=short();policy.set_collect_policy(CollectPolicy::FullYield);
        for bad in [context(&live,42,1,settings),context(&live,42,1,policy),
                    context(&live,42,1,Settings::DEFAULT),context(&changed_levels,42,1,short())]{
            assert!(!frozen_max_ready(&w,&bad));
            assert_eq!(w.calculate_frozen_max(Some(&bad)),Err(RequestError::FrozenUnavailable));
            assert!(w.has_snapshot());
        }
        let other=context(&live,43,1,short());
        assert_eq!(w.calculate_frozen_max(Some(&other)),Err(RequestError::FrozenUnavailable));
        assert!(!w.has_snapshot());
        w.calculate_interactive(c,Task::Strategy(Objective::FastestMax)).unwrap();
        let epoch=context(&live,42,2,short());
        assert_eq!(w.calculate_frozen_max(Some(&epoch)),Err(RequestError::FrozenUnavailable));
        assert!(!w.has_snapshot());
        w.calculate_interactive(c,Task::Strategy(Objective::FastestMax)).unwrap();
        assert_eq!(w.calculate_frozen_max(None),Err(RequestError::FrozenUnavailable));
        assert!(!w.has_snapshot());
        w.calculate_interactive(c,Task::Payback(0)).unwrap();
        let live=context(&live,42,1,short());
        assert!(!frozen_max_ready(&w,&live));
        assert_eq!(w.calculate_frozen_max(Some(&live)),Err(RequestError::FrozenUnavailable));
    }

    #[test]
    fn plan_summary_and_completion_means_do_not_turn_censoring_into_time(){
        let a=tracker([8,5,9,5],5,0);
        let c=context(&a,42,1,short());
        assert_eq!(plan_summary(c.start(),&[0,2]).unwrap(),
            PlanSummary{planned:2,omitted:1,planned_cost:2231});
        assert_eq!(plan_summary(c.start(),&[0,2,0]).unwrap(),
            PlanSummary{planned:3,omitted:0,planned_cost:3000});
        assert!(plan_summary(c.start(),&[0,0,0]).is_err());
        let mut w=Workspace::new();
        w.calculate_interactive(c,Task::Strategy(Objective::FastestMax)).unwrap();
        let View::Current(r)=w.view(Some(&c))else{panic!("missing");};
        let mut result=r.strategy(Objective::FastestMax).unwrap().clone();
        let mut a=result.held_out;
        a.samples=4;a.completed=2;a.censored_max_seconds=2*900+60+120;
        assert_eq!(completed_mean(a,900),Some(90));
        a.completed=0;a.censored_max_seconds=3600;
        assert_eq!(completed_mean(a,900),None);
        a.completed=4;a.censored_max_seconds=0;
        assert_eq!(completed_mean(a,900),Some(0));
        a.completed=5;assert_eq!(completed_mean(a,900),None);
        a.completed=2;a.censored_max_seconds=100;
        assert_eq!(completed_mean(a,900),None);
        result.held_out=result.held_out_baseline;
        assert!(!validation_weaker(&result));
        result.objective=Objective::Hits;
        result.held_out.hits=0;result.held_out_baseline.hits=1;
        assert!(validation_weaker(&result));
        result.objective=Objective::Coins;
        result.held_out.coins=0;result.held_out_baseline.coins=1;
        assert!(validation_weaker(&result));
        result.objective=Objective::FastestMax;
        result.held_out.completed=0;result.held_out_baseline.completed=1;
        assert!(validation_weaker(&result));
        result.held_out_baseline.completed=0;
        result.held_out.deficit=2;result.held_out_baseline.deficit=1;
        assert!(validation_weaker(&result));
    }

    #[test]
    fn settings_bounds_and_default() {
        let mut s=Settings::DEFAULT;
        assert_eq!((s.interval(),s.horizon()),(5,3600));
        s.adjust_interval(i32::MIN);s.adjust_horizon(i32::MIN);
        assert_eq!((s.interval(),s.horizon()),(3,900));
        s.adjust_interval(i32::MAX);s.adjust_horizon(i32::MAX);
        assert_eq!((s.interval(),s.horizon()),(60,43200));
        assert_eq!(s.scenario().horizon(),43200);
    }

    #[test]
    fn reads_do_not_compute_and_exact_requests_reuse() {
        let t=tracker([9,5,10,5],5,769);
        let c=context(&t,42,1,short());
        let mut w=Workspace::new();
        for _ in 0..10 {assert!(matches!(w.view(Some(&c)),View::Empty));}
        assert!(matches!(w.calculate(c,Task::Strategy(Objective::Hits)),
            Ok(RunStatus::Computed{actions}) if actions>0));
        assert_eq!(w.calculate(c,Task::Strategy(Objective::Hits)),Ok(RunStatus::Reused));
        let View::Current(r)=w.view(Some(&c)) else {panic!("missing");};
        assert!(r.strategy(Objective::Coins).is_none());
        assert_eq!(r.strategy(Objective::Hits).unwrap(),
            &optimizer::search(c.start(),c.settings().scenario(),Objective::Hits));
        assert!(matches!(w.calculate(c,Task::Strategy(Objective::Coins)),Ok(RunStatus::Computed{..})));
        assert_eq!(w.calculate(c,Task::Strategy(Objective::Hits)),Ok(RunStatus::Reused));
    }

    #[test]
    fn frozen_snapshot_is_not_current_and_scope_cannot_leak() {
        let mut t=tracker([9,5,10,5],5,769);
        let c=context(&t,42,1,short());
        let mut w=Workspace::new();w.calculate(c,Task::Strategy(Objective::Hits)).unwrap();
        t.apply(2,2,Response::Throw{hit:true,reward:10,left:4});
        let changed=context(&t,42,1,short());
        w.observe(Some(&changed));
        let View::Outdated(r)=w.view(Some(&changed)) else {panic!("expected outdated");};
        assert_eq!(r.context(),c);
        assert!(matches!(w.view(None),View::Empty));
        let other=context(&t,43,2,short());
        assert!(matches!(w.view(Some(&other)),View::Empty));
        w.observe(Some(&other));
        assert!(matches!(w.view(Some(&c)),View::Empty));
        w.calculate(changed,Task::Payback(0)).unwrap();
        let same_account_new_epoch=context(&t,42,3,short());
        assert!(matches!(w.view(Some(&same_account_new_epoch)),View::Empty));
        w.observe(None);
        assert!(matches!(w.view(Some(&changed)),View::Empty));
    }

    #[test]
    fn forecast_requires_exact_max_strategy_and_never_implicitly_searches() {
        let t=tracker([9,5,10,5],5,769);
        let c=context(&t,42,1,short());
        let mut w=Workspace::new();
        assert_eq!(w.calculate(c,Task::MaxForecast),Err(RequestError::MissingMaxStrategy));
        assert!(matches!(w.view(Some(&c)),View::Empty));
        w.calculate(c,Task::Strategy(Objective::FastestMax)).unwrap();
        assert!(matches!(w.calculate(c,Task::MaxForecast),Ok(RunStatus::Computed{..})));
        assert_eq!(w.calculate(c,Task::MaxForecast),Ok(RunStatus::Reused));
        let View::Current(r)=w.view(Some(&c)) else {panic!("missing");};
        assert_eq!(r.max_forecast().unwrap(),&forecast::time_to_max(c.start(),
            &r.strategy(Objective::FastestMax).unwrap().plan,c.settings().scenario()).unwrap());
        let mut settings=short();settings.adjust_interval(1);
        let changed=context(&t,42,1,settings);
        assert_eq!(w.calculate(changed,Task::MaxForecast),Err(RequestError::MissingMaxStrategy));
        assert!(matches!(w.view(Some(&changed)),View::Outdated(_)));
        w.calculate(changed,Task::Strategy(Objective::FastestMax)).unwrap();
        let View::Current(r)=w.view(Some(&changed)) else {panic!("missing");};
        assert!(r.max_forecast().is_none());
    }

    #[test]
    fn validated_metadata_and_invalid_requests() {
        let mut t=tracker([9,5,10,5],5,769);
        let c=context(&t,42,1,short());
        let mut w=Workspace::new();
        assert_eq!(w.calculate(c,Task::Payback(99)),Err(RequestError::InvalidPlan(
            PlanError::UnknownUpgrade{step:0})));
        assert_eq!(w.calculate(c,Task::Payback(1)),Err(RequestError::InvalidPlan(
            PlanError::AboveCap{step:0})));
        assert!(matches!(w.view(Some(&c)),View::Empty));
        w.calculate(c,Task::Payback(0)).unwrap();
        let q=Shop{coins:769,levels:[(9,10),(5,5),(10,10),(5,5)],current:[32,6,90,10],
            offers:vec![Offer{index:0,value:35,cost:769}]};
        let scope=Scope{account:42,epoch:1};
        let checked=Context::from_observed(scope,&t.view(),Some(&q),&[],short()).unwrap();
        assert!(checked.remaining().shovel_checked);
        assert_eq!(w.calculate(checked,Task::Payback(0)),Ok(RunStatus::Reused));
        let View::Current(r)=w.view(Some(&checked)) else {panic!("missing");};
        assert!(r.context().remaining().shovel_checked);
        let mut bad=q;bad.offers[0].cost=770;
        assert_eq!(Context::from_observed(scope,&t.view(),Some(&bad),&[],short()),
            Err(ContextError::Reference(RemainingError::RemainingConflict{index:0,level:10})));
        t.stale=Some("test");
        assert_eq!(Context::from_observed(scope,&t.view(),None,&[],short()),
            Err(ContextError::NoFreshStats));
        w.observe(None);
        assert!(matches!(w.view(Some(&checked)),View::Empty));
    }

    #[test]
    fn multiple_payback_slots_and_new_input_replace_the_snapshot() {
        let t=tracker([9,4,9,4],5,4000);
        let c=context(&t,42,1,short());
        let mut w=Workspace::new();
        for index in 0..4 {
            assert!(matches!(w.calculate(c,Task::Payback(index)),Ok(RunStatus::Computed{..})));
            assert_eq!(w.calculate(c,Task::Payback(index)),Ok(RunStatus::Reused));
        }
        let View::Current(r)=w.view(Some(&c)) else {panic!("missing");};
        assert!((0..4).all(|i|r.payback(i).is_some()));
        assert!(r.payback(4).is_none());
        let changed=context(&t,42,1,Settings::DEFAULT);
        w.calculate(changed,Task::Payback(0)).unwrap();
        let View::Current(r)=w.view(Some(&changed)) else {panic!("missing");};
        assert!(r.payback(0).is_some() && (1..4).all(|i|r.payback(i).is_none()));
    }
}
