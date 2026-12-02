//! Host-independent redraw and navigation recovery state.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct ViewState{body_valid:bool,nav_dirty:bool}
impl Default for ViewState{
    fn default()->Self{Self{body_valid:true,nav_dirty:false}}
}
impl ViewState{
    pub fn body_valid(&self)->bool{self.body_valid}
    pub fn body_failed(&mut self){self.body_valid=false;}
    pub fn body_ready(&mut self){self.body_valid=true;}
    pub fn update_nav<T:Eq>(&self,tag:T,previous:T,next:T)->bool{
        self.nav_dirty||(previous!=next&&(tag==previous||tag==next))
    }
    pub fn nav_finished(&mut self,success:bool){self.nav_dirty=!success;}
}
/// Receipt times of accepted state changes, not server execution times.
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct Freshness{pub accepted:Option<u64>,pub stats:Option<u64>}
impl Freshness{
    pub fn observe(&mut self,outcome:&str,time:u64){
        if matches!(outcome,"stats accepted"|"event accepted"){
            self.accepted=Some(time);
            if outcome=="stats accepted"{self.stats=Some(time);}
        }
    }
}
/// Account and segment accuracy use their own counts. Widen before addition.
pub fn accuracy(hits:u32,misses:u32)->Option<f64>{
    let n=u64::from(hits)+u64::from(misses);
    (n>0).then(||100.0*f64::from(hits)/n as f64)
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn freshness_only_moves_on_accepted_state(){
        let mut f=Freshness::default();
        for outcome in ["duplicate","shop observed; not imported","cooldown; unchanged","empty; unchanged","ignored old response","waiting for fresh stats","invalid"]{f.observe(outcome,10);}
        assert_eq!(f,Freshness::default());
        f.observe("stats accepted",20);f.observe("event accepted",30);
        f.observe("duplicate",40);f.observe("cooldown; unchanged",50);
        assert_eq!(f,Freshness{accepted:Some(30),stats:Some(20)});
        f.observe("stats accepted",60);
        assert_eq!(f,Freshness{accepted:Some(60),stats:Some(60)});
    }
    #[test]fn freshness_uses_actual_receipt_clock_and_resets(){
        let mut f=Freshness::default();
        f.observe("stats accepted",100);f.observe("event accepted",90);
        assert_eq!(f.accepted,Some(90));assert_eq!(f.stats,Some(100));
        assert_eq!(80u64.checked_sub(f.accepted.unwrap()),None);
        f=Freshness::default();assert_eq!((f.accepted,f.stats),(None,None));
    }
    #[test]fn accuracy_is_unknown_without_throws_and_widens_counts(){
        assert_eq!(accuracy(0,0),None);assert_eq!(accuracy(4,6),Some(40.0));
        assert_eq!(accuracy(u32::MAX,u32::MAX),Some(50.0));
    }
    #[test]fn same_screen_skips_clean_nav(){
        let s=ViewState::default();
        for tag in 0..5{assert!(!s.update_nav(tag,2,2));}
    }
    #[test]fn transition_updates_only_two_buttons(){
        let s=ViewState::default();
        assert_eq!((0..5).filter(|&tag|s.update_nav(tag,1,3)).collect::<Vec<_>>(),vec![1,3]);
    }
    #[test]fn failed_nav_retries_every_button_until_success(){
        let mut s=ViewState::default();s.nav_finished(false);
        for tag in 0..5{assert!(s.update_nav(tag,2,2));}
        s.nav_finished(false);assert!(s.update_nav(4,2,3));
        s.nav_finished(true);assert!(!s.update_nav(4,2,3));
    }
    #[test]fn failed_body_blocks_actions_until_rebuilt(){
        let mut s=ViewState::default();assert!(s.body_valid());
        s.body_failed();assert!(!s.body_valid());s.nav_finished(true);assert!(!s.body_valid());
        s.body_ready();assert!(s.body_valid());
    }
}
