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
pub const PAGE_SIZE:usize=10;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum PageMove{Newest,Newer,Older,Oldest}
/// Indices in newest-first order. Empty collections have no displayed page.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct HistoryPage{pub index:usize,pub pages:usize,pub start:usize,pub end:usize,pub total:usize}
impl HistoryPage{
    pub fn new(total:usize,requested:usize)->Self{
        let pages=total.div_ceil(PAGE_SIZE);
        let index=requested.min(pages.saturating_sub(1));
        let start=index*PAGE_SIZE;
        let end=start.saturating_add(PAGE_SIZE).min(total);
        Self{index,pages,start,end,total}
    }
    pub fn moved(self,direction:PageMove)->Self{
        let requested=match direction{
            PageMove::Newest=>0,PageMove::Newer=>self.index.saturating_sub(1),
            PageMove::Older=>self.index.saturating_add(1),PageMove::Oldest=>self.pages.saturating_sub(1),
        };
        Self::new(self.total,requested)
    }
    pub fn newest_first<'a,T>(&self,rows:&'a [T])->impl Iterator<Item=&'a T>{
        rows.iter().rev().skip(self.start).take(self.end-self.start)
    }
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
    #[test]fn history_empty_and_single_page(){
        for n in [0,1,10]{
            let p=HistoryPage::new(n,usize::MAX);
            assert_eq!((p.index,p.start,p.end),(0,0,n));
            assert_eq!(p.pages,usize::from(n!=0));
            for d in [PageMove::Newest,PageMove::Newer,PageMove::Older,PageMove::Oldest]{assert_eq!(p.moved(d),p);}
        }
    }
    #[test]fn history_every_retained_row_exactly_once(){
        for n in [11,20,32,128]{
            let rows:Vec<_>=(0..n).collect();
            let first=HistoryPage::new(n,0);
            let mut shown=Vec::new();
            for index in 0..first.pages{
                let p=HistoryPage::new(n,index);
                shown.extend(p.newest_first(&rows).copied());
            }
            assert_eq!(shown,rows.iter().rev().copied().collect::<Vec<_>>());
        }
    }
    #[test]fn history_moves_and_clamps_at_boundaries(){
        let first=HistoryPage::new(128,0);
        let last=first.moved(PageMove::Oldest);
        assert_eq!((last.index,last.pages,last.start,last.end),(12,13,120,128));
        assert_eq!(last.moved(PageMove::Older),last);
        assert_eq!(first.moved(PageMove::Newer),first);
        assert_eq!(last.moved(PageMove::Newest),first);
        assert_eq!(last.moved(PageMove::Newer).moved(PageMove::Older),last);
        let reduced=HistoryPage::new(11,last.index);
        assert_eq!((reduced.index,reduced.start,reduced.end),(1,10,11));
    }
    #[test]fn history_refresh_tracks_newest_relative_order(){
        let mut rows:Vec<_>=(0..10).collect();
        let p=HistoryPage::new(rows.len(),0);
        rows.push(10);
        let refreshed=HistoryPage::new(rows.len(),p.index);
        assert_eq!(refreshed.newest_first(&rows).copied().collect::<Vec<_>>(),(1..=10).rev().collect::<Vec<_>>());
        assert_eq!(refreshed.moved(PageMove::Older).newest_first(&rows).copied().collect::<Vec<_>>(),vec![0]);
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
