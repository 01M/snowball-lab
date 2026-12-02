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
/// Remember only a successfully opened/rendered top-level screen in memory.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct NavigationMemory<T>{default:T,last:T}
impl<T:Copy> NavigationMemory<T>{
    pub const fn new(default:T)->Self{Self{default,last:default}}
    pub fn resolve(&self,explicit:Option<T>)->T{explicit.unwrap_or(self.last)}
    pub fn commit(&mut self,screen:T){self.last=screen;}
    pub fn reset(&mut self){self.last=self.default;}
}
/// Fixed output labels, never pass raw host/storage errors into an export.
pub fn storage_label(status:&str)->&'static str{
    match status{
        "Waiting for account"|"Not loaded"=>"not_loaded",
        "Historical archive loaded"|"Saved journal loaded"|"Saved observations loaded"|"Saved rank history loaded"|"Historical leaderboard loaded"=>"loaded",
        "Legacy hits loaded; original retained"=>"legacy_loaded",
        "Archive not returned (absent or read error)"|"Journal v3 not returned (absent or read error)"|"Catalog/rank archive not returned (absent or read error)"|"Rank archive not returned (absent or read error)"|"Board archive not returned (absent or read error)"=>"absent_or_read_error",
        "Invalid or unsupported archive; writes blocked"|"Invalid journal; writes blocked"|"Invalid observations archive; writes blocked"|"Invalid rank archive; writes blocked"|"Invalid board archive; writes blocked"=>"invalid_writes_blocked",
        "Write queued by host"|"Journal write queued by host"|"Observations write queued by host"|"Rank write queued by host"|"Rank correction queued by host"=>"write_queued_not_confirmed",
        "Host storage error; disk not confirmed"|"Journal storage error; disk not confirmed"|"Observations storage error; disk not confirmed"|"Rank storage error; disk not confirmed"|"Board storage error; disk not confirmed"=>"storage_error",
        "Archive rejected non-increasing record"|"Journal rejected entry (order, validity or counter overflow)"=>"record_rejected",
        _=>"unknown",
    }
}
/// The known host version format is a date/build plus short hex revision.
/// Unrecognized formats are omitted, not echoed.
pub fn host_version_label(value:&str)->&str{
    let Some((date,hash))=value.split_once('-')else{return "unrecognized";};
    let mut parts=date.split('.');
    for len in [4,2,2,4]{
        if !parts.next().is_some_and(|p|p.len()==len&&p.bytes().all(|b|b.is_ascii_digit())){return "unrecognized";}
    }
    if parts.next().is_some()||hash.len()!=7||!hash.bytes().all(|b|b.is_ascii_hexdigit()){return "unrecognized";}
    value
}
/// Only aggregate diagnostics. No gameplay values, IDs, timestamps, raw
/// messages, rejection strings, arbitrary errors, credentials or paths.
#[derive(Clone,Debug,Default)]
pub struct DiagnosticReport{
    pub account_available:bool,pub live_state:bool,pub stale:bool,pub rejection_present:bool,
    pub parser:[u64;5],pub updates:[u32;3],pub owners:[u32;3],pub restored_skipped:u32,
    pub board_rejected:u32,pub board_counts:[usize;3],pub rank_counts:[usize;3],
    pub archive_count:usize,pub journal_count:usize,pub journal_total:u64,pub quote_count:usize,
    pub ui_errors:u32,pub composer_registered:bool,pub shortcut_registered:bool,pub shortcut_callbacks:u32,
}
impl DiagnosticReport{
    pub fn render(&self,version:&'static str,host:&str,statuses:[&str;8])->String{
        use std::fmt::Write as _;
        let mut out=format!("Snowball Lab diagnostics v1\nplugin: {version}\nhost: {}\nruntime: WASM; gateway: incoming only\n",host_version_label(host));
        let _=writeln!(out,"account_available: {}; live_state: {}; stale: {}; rejection_present: {}",self.account_available,self.live_state,self.stale,self.rejection_present);
        let [a,d,r,w,c]=self.parser;
        let _=writeln!(out,"parser: accepted={a}; duplicates={d}; rejected={r}; window={w}; cooldowns={c}");
        let [r,i,u]=self.updates;let [v,f,n]=self.owners;
        let _=writeln!(out,"updates: routed={r}; ignored={i}; uncertain={u}\nowners: verified={v}; foreign={f}; unverified={n}\nrestored_skipped: {}",self.restored_skipped);
        let _=writeln!(out,"archive: {} segments\njournal: {} retained; {} cumulative\ncatalog: {} quotes\nleaderboard_rejected: {}",self.archive_count,self.journal_count,self.journal_total,self.quote_count,self.board_rejected);
        for (i,label) in ["hits","coins","pelted"].into_iter().enumerate(){
            let _=writeln!(out,"{label}: {} snapshots; {} personal rank records",self.board_counts[i],self.rank_counts[i]);
        }
        for (name,status) in ["archive","journal","catalog_hits_rank","board_hits","board_coins","board_pelted","rank_coins","rank_pelted"].into_iter().zip(statuses){
            let _=writeln!(out,"storage_{name}: {}",storage_label(status));
        }
        let _=writeln!(out,"ui_errors: {}\ncomposer_registered: {}\nshortcut_registered: {}; callbacks={}",self.ui_errors,self.composer_registered,self.shortcut_registered,self.shortcut_callbacks);
        out.push_str("Storage results are not disk confirmation. Counts describe local observations; report excludes raw messages and identifiers.\n");
        out
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn navigation_remembers_success_and_explicit_open(){
        let mut n=NavigationMemory::new(0);
        assert_eq!(n.resolve(None),0);n.commit(3);
        assert_eq!(n.resolve(None),3);assert_eq!(n.resolve(Some(0)),0);
        // Resolving a requested screen is not a successful commit.
        assert_eq!(n.resolve(None),3);n.commit(0);assert_eq!(n.resolve(None),0);
    }
    #[test]fn navigation_reset_clears_previous_account_selection(){
        let mut n=NavigationMemory::new(0);n.commit(4);n.reset();
        assert_eq!(n.resolve(None),0);
    }
    #[test]fn diagnostic_storage_status_is_allowlisted(){
        assert_eq!(storage_label("Write queued by host"),"write_queued_not_confirmed");
        assert_eq!(storage_label("Invalid journal; writes blocked"),"invalid_writes_blocked");
        assert_eq!(storage_label("Journal v3 not returned (absent or read error)"),"absent_or_read_error");
        assert_eq!(storage_label("secret_token C:/private/123456789012345678"),"unknown");
    }
    #[test]fn diagnostic_host_version_is_strict(){
        assert_eq!(host_version_label("2026.12.01.1955-39ea140"),"2026.12.01.1955-39ea140");
        for bad in ["","host/user","2026.12.01.1955-39ea140 extra","2026.12.01.1955-123456789012345678","2026.12.01.1955-xyz1234","2026.12.01.1955.01-abcdef0"]{
            assert_eq!(host_version_label(bad),"unrecognized");
        }
    }
    #[test]fn diagnostic_export_has_fixed_fields_and_no_raw_status(){
        let d=DiagnosticReport{parser:[15,0,2,18,1],journal_count:20,journal_total:140,..DiagnosticReport::default()};
        let raw=d.render("test-build","private/path",["secret_token 123456789012345678";8]);
        assert!(raw.contains("accepted=15; duplicates=0; rejected=2; window=18; cooldowns=1"));
        assert!(raw.contains("journal: 20 retained; 140 cumulative"));
        assert_eq!(raw.matches(": unknown").count(),8);
        for secret in ["secret_token","123456789012345678","private/path"]{assert!(!raw.contains(secret));}
        assert!(raw.ends_with('\n'));
    }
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
