//! Local editor values, independent of host handles and model results.
use crate::{endgame, optimizer::Objective, planner, progression::CollectPolicy};

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Values{
    Planner(planner::Settings,Objective),
    Endgame(endgame::Settings),
}
/// The primary action must never change from Apply into a calculation
/// under the same event identity. Invalid editors require Refresh.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum EditorState{Ready,Dirty,Invalid}
impl EditorState{
    pub fn from_state(valid:bool,dirty:bool)->Self{
        if !valid{Self::Invalid}else if dirty{Self::Dirty}else{Self::Ready}
    }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Field{Interval,Horizon,Balls}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Edit{
    Set(Field,u32), Step(Field,i32), Policy(CollectPolicy), Goal(Objective), Reset,
}
impl Values{
    pub fn value(self,field:Field)->Option<u32>{
        match (self,field){
            (Self::Planner(s,_),Field::Interval)=>Some(s.interval()),
            (Self::Planner(s,_),Field::Horizon)=>Some(s.horizon()),
            (Self::Endgame(s),Field::Interval)=>Some(s.interval()),
            (Self::Endgame(s),Field::Horizon)=>Some(s.horizon()),
            (Self::Endgame(s),Field::Balls)=>Some(s.balls()),
            _=>None,
        }
    }
    pub fn policy(self)->CollectPolicy{
        match self{Self::Planner(s,_)=>s.collect_policy(),Self::Endgame(s)=>s.collect_policy()}
    }
    pub fn edit(&mut self,edit:Edit){
        match self{
            Self::Planner(s,goal)=>match edit{
                Edit::Set(Field::Interval,n) if (crate::economy::OBSERVED_THROW_COOLDOWN..=crate::economy::MAX_INTERVAL).contains(&n)=>s.adjust_interval(n as i32-s.interval() as i32),
                Edit::Set(Field::Horizon,n)=>s.select_horizon(n),
                Edit::Step(Field::Interval,n)=>s.adjust_interval(n),
                Edit::Step(Field::Horizon,n)=>s.adjust_horizon(n),
                Edit::Policy(p)=>s.set_collect_policy(p),
                Edit::Goal(o)=>*goal=o,
                Edit::Reset=>{*s=planner::Settings::DEFAULT;*goal=Objective::Hits;},
                _=>{},
            },
            Self::Endgame(s)=>match edit{
                Edit::Set(Field::Interval,n) if (crate::economy::OBSERVED_THROW_COOLDOWN..=crate::economy::MAX_INTERVAL).contains(&n)=>s.adjust_interval(n as i32-s.interval() as i32),
                Edit::Set(Field::Horizon,n)=>s.select_horizon(n),
                Edit::Set(Field::Balls,n)=>{s.copy_inventory(n);},
                Edit::Step(Field::Interval,n)=>s.adjust_interval(n),
                Edit::Step(Field::Horizon,n)=>s.adjust_horizon(n),
                Edit::Step(Field::Balls,n)=>s.adjust_balls(n),
                Edit::Policy(p)=>s.set_collect_policy(p),
                Edit::Reset=>*s=endgame::Settings::DEFAULT,
                Edit::Goal(_)|Edit::Set(Field::Interval,_)=>{},
            },
        }
    }
}
/// Retain only values, never node handles. A failed view, different section,
/// or different account epoch must not seed a new editor.
pub fn retain(applied:Values,previous:Option<(Option<u64>,u64,Values)>,account:Option<u64>,epoch:u64)->Values{
    previous.filter(|(a,e,v)|*a==account&&*e==epoch&&
        std::mem::discriminant(v)==std::mem::discriminant(&applied))
        .map_or(applied,|(_,_,v)|v)
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn editor_action_state_distinguishes_dirty_from_invalid(){
        assert_eq!(EditorState::from_state(true,false),EditorState::Ready);
        assert_eq!(EditorState::from_state(true,true),EditorState::Dirty);
        assert_eq!(EditorState::from_state(false,false),EditorState::Invalid);
        assert_eq!(EditorState::from_state(false,true),EditorState::Invalid);
    }
    #[test]fn planner_edits_compose_and_reset_together(){
        let base=Values::Planner(planner::Settings::DEFAULT,Objective::Hits);
        let mut a=base;let mut b=base;
        let edits=[Edit::Set(Field::Interval,7),Edit::Set(Field::Horizon,10800),
            Edit::Policy(CollectPolicy::FullYield),Edit::Goal(Objective::Coins)];
        for edit in edits{a.edit(edit);}
        for edit in edits.into_iter().rev(){b.edit(edit);}
        assert_eq!(a,b);assert_ne!(a,base);
        assert_eq!(a.value(Field::Interval),Some(7));
        assert_eq!(a.value(Field::Horizon),Some(10800));
        assert_eq!(a.policy(),CollectPolicy::FullYield);
        assert_eq!(a.value(Field::Balls),None);
        a.edit(Edit::Step(Field::Interval,-1));a.edit(Edit::Step(Field::Horizon,-1));
        assert_eq!(a.value(Field::Interval),Some(6));assert_eq!(a.value(Field::Horizon),Some(3600));
        a.edit(Edit::Set(Field::Horizon,123));assert_eq!(a.value(Field::Horizon),Some(3600));
        a.edit(Edit::Set(Field::Interval,u32::MAX));assert_eq!(a.value(Field::Interval),Some(6));
        a.edit(Edit::Reset);assert_eq!(a,base);
    }
    #[test]fn endgame_inventory_and_policy_do_not_discard_other_fields(){
        let base=Values::Endgame(endgame::Settings::DEFAULT);let mut v=base;
        v.edit(Edit::Set(Field::Interval,7));v.edit(Edit::Set(Field::Horizon,10800));
        v.edit(Edit::Policy(CollectPolicy::FullYield));v.edit(Edit::Step(Field::Balls,i32::MIN));
        assert_eq!(v.value(Field::Balls),Some(0));assert_eq!(v.value(Field::Interval),Some(7));
        assert_eq!(v.value(Field::Horizon),Some(10800));assert_eq!(v.policy(),CollectPolicy::FullYield);
        v.edit(Edit::Set(Field::Balls,10));v.edit(Edit::Set(Field::Balls,u32::MAX));
        assert_eq!(v.value(Field::Balls),Some(10));
        v.edit(Edit::Step(Field::Balls,i32::MAX));assert_eq!(v.value(Field::Balls),base.value(Field::Balls));
        v.edit(Edit::Goal(Objective::FastestMax));assert_eq!(v.policy(),CollectPolicy::FullYield);
        v.edit(Edit::Reset);assert_eq!(v,base);
    }
    #[test]fn retention_requires_same_section_and_account_epoch(){
        let a=Values::Planner(planner::Settings::DEFAULT,Objective::Hits);
        let mut b=a;b.edit(Edit::Set(Field::Interval,7));
        let e=Values::Endgame(endgame::Settings::DEFAULT);
        let p=Some((Some(1),5,b));
        assert_eq!(retain(a,p,Some(1),5),b);
        assert_eq!(retain(b,p,Some(1),5),b);
        assert_eq!(retain(a,p,Some(1),7),a);
        assert_eq!(retain(a,p,Some(2),5),a);
        assert_eq!(retain(e,p,Some(1),5),e);
        assert_eq!(retain(a,None,Some(1),5),a);
    }
}
