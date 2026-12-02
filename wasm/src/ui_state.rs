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
#[cfg(test)]
mod tests{
    use super::*;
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
