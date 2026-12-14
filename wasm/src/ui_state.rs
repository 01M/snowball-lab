//! Host-independent redraw and navigation recovery state.
use crate::core::Outcome;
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
/// A queued callback may outlive the host node that produced it. Shell
/// controls keep their page generation; body/scenario actions must match
/// the currently attached and valid body.
pub fn page_generation_current(shell:bool,generation:u32,root:u32,body:u32,valid:bool,scenario_current:bool)->bool{
    generation!=0&&if shell{generation==root}else{valid&&(generation==body||scenario_current)}
}
/// Single deferred redraw ticket. IDs are non-reused within a plugin load.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct LiveRefresh{enabled:bool,pending:Option<u32>}
impl LiveRefresh{
    pub const fn new()->Self{Self{enabled:false,pending:None}}
    pub fn enabled(self)->bool{self.enabled}
    pub fn set_enabled(&mut self,enabled:bool){self.enabled=enabled;self.invalidate();}
    pub fn invalidate(&mut self){self.pending=None;}
    pub fn can_queue(self)->bool{self.enabled&&self.pending.is_none()}
    pub fn queue(&mut self,ticket:u32)->bool{
        if ticket==0||!self.can_queue(){return false;}
        self.pending=Some(ticket);true
    }
    pub fn take(&mut self,ticket:u32)->bool{
        if !self.enabled||self.pending!=Some(ticket){return false;}
        self.invalidate();true
    }
}
/// Redraw only on visible state changes, not unrelated messages or ordinary
/// duplicate/cooldown replies. A duplicate that invalidates state must redraw.
pub fn live_observation(outcome:Outcome,stale_changed:bool,had_quote:bool)->bool{
    stale_changed||outcome.accepted()
        ||(had_quote&&outcome==Outcome::ShopObserved)
}
/// Account epoch also detects an observed A -> B -> A transition.
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct ActionEpoch{pub account:u64,pub composer:u64}
impl ActionEpoch{
    pub fn account_changed(&mut self){self.account=self.account.wrapping_add(1);}
    pub fn composer_changed(&mut self){self.composer=self.composer.wrapping_add(1);}
    pub fn accepts(self,ticket:Self)->bool{self==ticket}
}
/// Receipt times of accepted state changes, not server execution times.
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct Freshness{pub accepted:Option<u64>,pub stats:Option<u64>}
impl Freshness{
    pub fn observe(&mut self,outcome:Outcome,time:u64){
        if outcome.accepted(){
            self.accepted=Some(time);
            if outcome==Outcome::StatsAccepted{self.stats=Some(time);}
        }
    }
}
/// Age of a receipt is presentation metadata, not proof of freshness.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ReceiptAge{Unknown,Elapsed(u64),ClockReversed}
pub fn receipt_age(receipt:Option<u64>,clock:u64)->ReceiptAge{
    match receipt{
        None=>ReceiptAge::Unknown,
        Some(time)=>match clock.checked_sub(time){
            Some(age)=>ReceiptAge::Elapsed(age),
            None=>ReceiptAge::ClockReversed,
        },
    }
}
/// Native slider sends decimal text. Accept only finite, in-range integer
/// steps (with a tiny tolerance for floating-point representation).
pub fn slider_integer(raw:&str,min:u32,max:u32)->Option<u32>{
    if min>max{return None;}
    let n=raw.parse::<f64>().ok()?;
    let rounded=n.round();
    if !n.is_finite()||rounded<f64::from(min)||rounded>f64::from(max)||(n-rounded).abs()>1e-4{return None;}
    Some(rounded as u32)
}
/// A segmented control reports its canonical zero-based option ID.
pub fn segmented_index(raw:&str,count:usize)->Option<usize>{
    let index=raw.parse::<usize>().ok()?;
    (index<count&&raw==index.to_string()).then_some(index)
}
/// Select sends the exact option ID, not its localized display label.
pub fn horizon_option(raw:&str,options:&[u32])->Option<u32>{
    if raw.is_empty()||raw.starts_with('0')||!raw.bytes().all(|b|b.is_ascii_digit()){return None;}
    let seconds=raw.parse::<u32>().ok()?;
    options.contains(&seconds).then_some(seconds)
}
/// Retain the Overview tree only while all structural stats remain equal.
pub fn same_overview_shape(old:&crate::core::Stats,new:&crate::core::Stats)->bool{
    old.capacity==new.capacity&&old.chance==new.chance&&old.cooldown==new.cooldown
        &&old.upgrades==new.upgrades
        &&accuracy_fill(old.hits,old.misses).is_some()==accuracy_fill(new.hits,new.misses).is_some()
}
/// Native progress uses a bounded 0..=1 fraction; a zero denominator
/// retains the legacy empty/unknown renderer rather than implying completion.
pub fn progress_fraction(value:u32,max:u32)->Option<f32>{
    (max!=0).then(||(f64::from(value.min(max))/f64::from(max)) as f32)
}
/// Fractional accuracy indicator in tenths of a percentage point.
/// Keep the denominator wide and unknown accuracy distinct from zero.
/// Bounded palette: 21 fill states, at most 5% of a cell error.
/// Keep nonempty/nonfull partial cells distinct at the extremes.
pub fn segment_palette(fill:u32)->u32{
    match fill.min(1000){0=>0,1000=>20,n=>((n+25)/50).clamp(1,19)}
}
pub fn accuracy_fill(hits:u32,misses:u32)->Option<u32>{
    let total=u64::from(hits)+u64::from(misses);
    if total==0{return None;}
    Some(((u64::from(hits)*1000+total/2)/total) as u32)
}
/// Account and segment accuracy use their own counts. Widen before addition.
pub fn accuracy(hits:u32,misses:u32)->Option<f64>{
    let n=u64::from(hits)+u64::from(misses);
    (n>0).then(||100.0*f64::from(hits)/n as f64)
}
/// Receipt span of accepted state observations in one live tracker segment.
/// A backwards clock step makes the span unreliable until a new segment.
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct ObservationSpan{
    segment:u64,first:Option<u64>,last:Option<u64>,clock_reversed:bool,
}
impl ObservationSpan{
    pub fn observe(&mut self,segment:u64,outcome:Outcome,time:u64){
        if segment==0||!outcome.accepted(){return;}
        if self.segment!=segment||self.first.is_none(){
            *self=Self{segment,first:Some(time),last:Some(time),clock_reversed:false};
        }else{
            self.clock_reversed|=self.last.is_some_and(|last|time<last);
            self.last=Some(time);
        }
    }
    pub fn bounds(self)->Option<(u64,u64)>{Some((self.first?,self.last?))}
    pub fn elapsed(self)->Option<u64>{
        if self.clock_reversed{return None;}
        let (first,last)=self.bounds()?;last.checked_sub(first)
    }
}
/// Marginal 95% Wilson score interval in percentage units, conditional on
/// independent Bernoulli observations at a common underlying probability.
/// No interval for zero observations; never pool different listed chances.
pub fn wilson95(hits:u32,misses:u32)->Option<(f64,f64)>{
    let count=u64::from(hits)+u64::from(misses);
    if count==0{return None;}
    let n=count as f64;let p=f64::from(hits)/n;
    let z=1.959963984540054_f64;let z2=z*z;
    let den=1.0+z2/n;
    let center=(p+z2/(2.0*n))/den;
    let half=z*(p*(1.0-p)/n+z2/(4.0*n*n)).sqrt()/den;
    let low=if hits==0{0.0}else{(center-half).clamp(0.0,1.0)*100.0};
    let high=if misses==0{100.0}else{(center+half).clamp(0.0,1.0)*100.0};
    Some((low,high))
}
/// Installation-wide UI preferences only. No account data or enabled shortcut
/// flag is persisted: intercepting a key always requires opt-in after reload.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ShortcutPreset{Seven,Eight,Nine}
impl ShortcutPreset{
    #[cfg(test)] pub const ALL:[Self;3]=[Self::Seven,Self::Eight,Self::Nine];
    pub fn digit(self)->u64{match self{Self::Seven=>7,Self::Eight=>8,Self::Nine=>9}}
    pub fn key(self)->&'static str{match self{Self::Seven=>"7",Self::Eight=>"8",Self::Nine=>"9"}}
    #[cfg(test)] pub fn label(self)->&'static str{match self{Self::Seven=>"Ctrl+Alt+7",Self::Eight=>"Ctrl+Alt+8",Self::Nine=>"Ctrl+Alt+9"}}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Preferences{pub composer:bool,pub shortcut:ShortcutPreset,pub language:crate::locale::Language}
impl Preferences{
    pub const DEFAULT:Self=Self{composer:true,shortcut:ShortcutPreset::Nine,language:crate::locale::Language::English};
    pub fn encode(self)->String{
        crate::storage_codec::encode_numbers(&[2,u64::from(self.composer),self.shortcut.digit(),self.language.code()])
    }
    pub fn decode(raw:&str)->Option<Self>{
        if raw.len()>128{return None;}
        let mut v=Vec::with_capacity(5);
        for part in raw.trim().strip_prefix('[')?.strip_suffix(']')?.split(','){
            let part=part.trim();
            if v.len()==5||part.is_empty()||!part.bytes().all(|b|b.is_ascii_digit()){return None;}
            v.push(part.parse::<u64>().ok()?);
        }
        let checksum=v.pop()?;
        if crate::storage_codec::checksum(&v)!=checksum{return None;}
        let language=match v.as_slice(){
            [1,_,_]=>crate::locale::Language::English,
            [2,_,_,language]=>crate::locale::Language::from_code(*language)?,
            _=>return None,
        };
        let composer=match v[1]{0=>false,1=>true,_=>return None};
        let shortcut=match v[2]{7=>ShortcutPreset::Seven,8=>ShortcutPreset::Eight,9=>ShortcutPreset::Nine,_=>return None};
        Some(Self{composer,shortcut,language})
    }
}
/// Missing data and invalid data are distinct; a corrupt/unknown version
/// must not be overwritten by ordinary UI preference changes.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum PreferenceLoad{Missing,Loaded,Invalid,Uncertain}
impl PreferenceLoad{
    pub fn read(raw:Option<&str>)->(Preferences,Self){
        match raw{
            None=>(Preferences::DEFAULT,Self::Missing),
            Some(raw)=>match Preferences::decode(raw){
                Some(p)=>(p,Self::Loaded),
                None=>(Preferences::DEFAULT,Self::Invalid),
            },
        }
    }
    pub fn recheck_missing(self,key_present:bool)->Self{
        if self==Self::Missing&&key_present{Self::Uncertain}else{self}
    }
    pub fn may_write(self,explicit_reset:bool)->bool{explicit_reset||matches!(self,Self::Missing|Self::Loaded)}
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
    /// Present only distinct useful destinations. An endpoint jump is
    /// redundant when it would land on the adjacent page.
    pub fn show_move(self,direction:PageMove)->bool{
        match direction{
            PageMove::Newest=>self.index>1,
            PageMove::Newer=>self.index>0,
            PageMove::Older=>self.index+1<self.pages,
            PageMove::Oldest=>self.pages.saturating_sub(self.index+1)>1,
        }
    }
    pub fn newest_first<'a,T>(&self,rows:&'a [T])->impl Iterator<Item=&'a T>{
        rows.iter().rev().skip(self.start).take(self.end-self.start)
    }
    pub fn newest_matching<'a,T,F>(&self,rows:&'a [T],mut matches:F)->impl Iterator<Item=&'a T>
    where F:FnMut(&T)->bool+'a{
        rows.iter().rev().filter(move |r|matches(*r)).skip(self.start).take(self.end-self.start)
    }
}
/// Remember only a successfully opened/rendered top-level screen in memory.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct NavigationMemory<T>{last:T}
impl<T:Copy> NavigationMemory<T>{
    pub const fn new(default:T)->Self{Self{last:default}}
    pub fn resolve(&self,explicit:Option<T>)->T{explicit.unwrap_or(self.last)}
    pub fn commit(&mut self,screen:T){self.last=screen;}
}
/// Typed in-memory storage state. The original detail labels and diagnostic
/// wire codes are derived from it, never parsed to decide whether to write.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum StorageStatus {
    NotLoaded, Unloaded, ArchiveLoaded, JournalLoaded, HistoryLoaded, RankLoaded, BoardLoaded, LegacyLoaded, ArchiveMissing, JournalMissing, HistoryMissing, RankMissing, BoardMissing, ArchiveInvalid, JournalInvalid, HistoryInvalid, RankInvalid, BoardInvalid, ArchiveQueued, JournalQueued, HistoryQueued, RankQueued, RankCorrectionQueued, ReloadRequired, InitialUncertain, ArchiveError, JournalError, HistoryError, RankError, BoardError, ArchiveRejected, JournalRejected,
    #[cfg(test)] Unknown,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum StorageKind {NotLoaded, Loaded, LegacyLoaded, Missing, Invalid, Queued, Reload, Error, Rejected, #[cfg(test)] Unknown}
impl StorageStatus {
    pub fn label(self)->&'static str{match self{
        Self::NotLoaded=>"Waiting for account",
        Self::Unloaded=>"Not loaded",
        Self::ArchiveLoaded=>"Historical archive loaded",
        Self::JournalLoaded=>"Saved journal loaded",
        Self::HistoryLoaded=>"Saved observations loaded",
        Self::RankLoaded=>"Saved rank history loaded",
        Self::BoardLoaded=>"Historical leaderboard loaded",
        Self::LegacyLoaded=>"Legacy hits loaded; original retained",
        Self::ArchiveMissing=>"Archive not returned (absent or read error)",
        Self::JournalMissing=>"Journal v3 not returned (absent or read error)",
        Self::HistoryMissing=>"Catalog/rank archive not returned (absent or read error)",
        Self::RankMissing=>"Rank archive not returned (absent or read error)",
        Self::BoardMissing=>"Board archive not returned (absent or read error)",
        Self::ArchiveInvalid=>"Invalid or unsupported archive; writes blocked",
        Self::JournalInvalid=>"Invalid journal; writes blocked",
        Self::HistoryInvalid=>"Invalid observations archive; writes blocked",
        Self::RankInvalid=>"Invalid rank archive; writes blocked",
        Self::BoardInvalid=>"Invalid board archive; writes blocked",
        Self::ArchiveQueued=>"Write queued by host",
        Self::JournalQueued=>"Journal write queued by host",
        Self::HistoryQueued=>"Observations write queued by host",
        Self::RankQueued=>"Rank write queued by host",
        Self::RankCorrectionQueued=>"Rank correction queued by host",
        Self::ReloadRequired=>"Storage changed; reload required",
        Self::InitialUncertain=>"Initial write uncertain; reload required",
        Self::ArchiveError=>"Host storage error; disk not confirmed",
        Self::JournalError=>"Journal storage error; disk not confirmed",
        Self::HistoryError=>"Observations storage error; disk not confirmed",
        Self::RankError=>"Rank storage error; disk not confirmed",
        Self::BoardError=>"Board storage error; disk not confirmed",
        Self::ArchiveRejected=>"Archive rejected non-increasing record",
        Self::JournalRejected=>"Journal rejected entry (order, validity or counter overflow)",
        #[cfg(test)] Self::Unknown=>"Unknown status",
    }}
    fn kind(self)->StorageKind{match self{
        Self::NotLoaded|Self::Unloaded=>StorageKind::NotLoaded,
        Self::ArchiveLoaded|Self::JournalLoaded|Self::HistoryLoaded|Self::RankLoaded|Self::BoardLoaded=>StorageKind::Loaded,
        Self::LegacyLoaded=>StorageKind::LegacyLoaded,
        Self::ArchiveMissing|Self::JournalMissing|Self::HistoryMissing|Self::RankMissing|Self::BoardMissing=>StorageKind::Missing,
        Self::ArchiveInvalid|Self::JournalInvalid|Self::HistoryInvalid|Self::RankInvalid|Self::BoardInvalid=>StorageKind::Invalid,
        Self::ArchiveQueued|Self::JournalQueued|Self::HistoryQueued|Self::RankQueued|Self::RankCorrectionQueued=>StorageKind::Queued,
        Self::ReloadRequired|Self::InitialUncertain=>StorageKind::Reload,
        Self::ArchiveError|Self::JournalError|Self::HistoryError|Self::RankError|Self::BoardError=>StorageKind::Error,
        Self::ArchiveRejected|Self::JournalRejected=>StorageKind::Rejected,
        #[cfg(test)] Self::Unknown=>StorageKind::Unknown,
    }}
}
pub fn storage_label(status:StorageStatus)->&'static str{match status.kind(){
    StorageKind::NotLoaded=>"not_loaded",
    StorageKind::Loaded=>"loaded",
    StorageKind::LegacyLoaded=>"legacy_loaded",
    StorageKind::Missing=>"absent_or_read_error",
    StorageKind::Invalid=>"invalid_writes_blocked",
    StorageKind::Queued=>"write_queued_not_confirmed",
    StorageKind::Reload=>"reload_required",
    StorageKind::Error=>"storage_error",
    StorageKind::Rejected=>"record_rejected",
    #[cfg(test)] StorageKind::Unknown=>"unknown",
}}
pub fn storage_display(status:StorageStatus)->(&'static str,bool){match status.kind(){
    StorageKind::NotLoaded=>("Not loaded",false),
    StorageKind::Loaded=>("Loaded",false),
    StorageKind::LegacyLoaded=>("Legacy loaded",false),
    StorageKind::Queued=>("Queued · unconfirmed",false),
    StorageKind::Missing=>("Absent / read error",true),
    StorageKind::Invalid=>("Invalid · writes blocked",true),
    StorageKind::Error=>("Storage error",true),
    StorageKind::Reload=>("Reload required",true),
    StorageKind::Rejected=>("Record rejected",true),
    #[cfg(test)] StorageKind::Unknown=>("Unknown status",true),
}}
pub fn needs_initial_storage_check(status:StorageStatus)->bool{
    matches!(status.kind(),StorageKind::Missing|StorageKind::LegacyLoaded)
}
pub fn storage_count_known(status:StorageStatus)->bool{
    matches!(status.kind(),StorageKind::Loaded|StorageKind::LegacyLoaded|StorageKind::Queued|StorageKind::Error|StorageKind::Rejected)
}
/// First-write ambiguity is different from an error updating an already
/// loaded record. The latter preserves accepted observations in memory.
pub fn storage_write_decision(initial:bool,ok:bool,queued:StorageStatus,error:StorageStatus)->(StorageStatus,bool){
    if ok{(queued,true)}else if initial{(StorageStatus::InitialUncertain,false)}else{(error,true)}
}
/// Known release and prerelease host build identifiers only.
/// Never echo arbitrary host text, paths or additional suffixes.
pub fn host_version_label(value:&str)->&str{
    let Some((date,revision))=value.split_once('-')else{return "unrecognized";};
    let mut parts=date.split('.');
    for len in [4,2,2,4]{
        if !parts.next().is_some_and(|p|p.len()==len&&p.bytes().all(|b|b.is_ascii_digit())){return "unrecognized";}
    }
    if parts.next().is_some(){return "unrecognized";}
    let hash=if let Some((hash,stamp))=revision.split_once("-pre."){
        if stamp.len()!=10||!stamp.bytes().all(|b|b.is_ascii_digit()){return "unrecognized";}
        hash
    }else{revision};
    if !(7..=12).contains(&hash.len())||!hash.bytes().all(|b|b.is_ascii_hexdigit()){return "unrecognized";}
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
    pub ui_errors:u32,pub composer_registered:bool,pub shortcut_requested:bool,pub shortcut_callbacks:u32,
}
impl DiagnosticReport{
    pub fn render(&self,version:&'static str,host:&str,statuses:[StorageStatus;8])->String{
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
        let _=writeln!(out,"ui_errors: {}\ncomposer_registered: {}\nshortcut_requested: {}; callbacks={}",self.ui_errors,self.composer_registered,self.shortcut_requested,self.shortcut_callbacks);
        out.push_str("Storage results are not disk confirmation. Counts describe local observations; report excludes raw messages and identifiers.\n");
        out
    }
}
/// Equal counts mean no accepted journal event has been evicted.
pub fn all_events_retained(total:u64,retained:usize)->bool{
    u64::try_from(retained).ok()==Some(total)
}
/// Presentation precision only; model arithmetic remains unrounded.
pub fn delta_tenths(value:f64)->i64{(value*10.0).round() as i64}
pub fn delta_label(value:i64)->String{
    if value==0{"0.0".to_owned()}else{format!("{:+.1}",value as f64/10.0)}
}
/// Only positive improvements are highlighted. Ties at displayed precision
/// are intentional; the no-purchase baseline is zero.
pub fn best_positive(values:impl Iterator<Item=i64>)->Option<i64>{
    values.filter(|&v|v>0).max()
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn overview_live_retains_shape_for_ordinary_observations(){
        let old=crate::core::Stats{balls:12,capacity:20,coins:100,hits:90,misses:10,
            times_hit:2,collected:120,chance:90,cooldown:18,upgrades:[(5,10),(4,5),(10,10),(3,5)]};
        let mut new=old.clone();
        new.balls=11;new.coins=110;new.hits+=1;new.misses+=1;new.times_hit+=1;new.collected+=6;
        assert!(same_overview_shape(&old,&new));
        let changes:[fn(&mut crate::core::Stats);5]=[
            |s|s.capacity+=1,|s|s.chance-=1,|s|s.cooldown-=1,
            |s|s.upgrades[1].0+=1,|s|{s.hits=0;s.misses=0;},
        ];
        for change in changes{
            let mut changed=old.clone();change(&mut changed);
            assert!(!same_overview_shape(&old,&changed));
        }
    }
    #[test]fn journal_retention_view_merges_only_equal_counts(){
        assert!(all_events_retained(108,108));assert!(all_events_retained(128,128));
        assert!(!all_events_retained(129,128));assert!(!all_events_retained(1,2));
    }
    #[test]fn diagnostic_counts_distinguish_missing_reads_and_in_memory_data(){
        for status in [StorageStatus::NotLoaded,StorageStatus::Unloaded,StorageStatus::ArchiveMissing,StorageStatus::JournalInvalid,StorageStatus::Unknown]{
            assert!(!storage_count_known(status),"{status:?}");
        }
        for status in [StorageStatus::ArchiveLoaded,StorageStatus::LegacyLoaded,StorageStatus::JournalQueued,StorageStatus::RankError,StorageStatus::ArchiveRejected]{
            assert!(storage_count_known(status),"{status:?}");
        }
    }
    #[test]fn initial_storage_check_distinguishes_ambiguous_and_loaded_states(){
        for status in [StorageStatus::ArchiveMissing,StorageStatus::JournalMissing,
            StorageStatus::HistoryMissing,StorageStatus::RankMissing,
            StorageStatus::BoardMissing,StorageStatus::LegacyLoaded]{
            assert!(needs_initial_storage_check(status));
        }
        for status in [StorageStatus::ArchiveLoaded,StorageStatus::JournalLoaded,StorageStatus::ArchiveQueued,StorageStatus::ReloadRequired,StorageStatus::InitialUncertain,StorageStatus::JournalInvalid]{
            assert!(!needs_initial_storage_check(status));
        }
    }
    #[test]fn diagnostic_storage_presentation_preserves_uncertainty(){
        for (status,label,warning) in [
            (StorageStatus::NotLoaded,"Not loaded",false),
            (StorageStatus::JournalLoaded,"Loaded",false),
            (StorageStatus::LegacyLoaded,"Legacy loaded",false),
            (StorageStatus::RankCorrectionQueued,"Queued · unconfirmed",false),
            (StorageStatus::JournalMissing,"Absent / read error",true),
            (StorageStatus::BoardInvalid,"Invalid · writes blocked",true),
            (StorageStatus::ArchiveError,"Storage error",true),
            (StorageStatus::ArchiveRejected,"Record rejected",true),
            (StorageStatus::Unknown,"Unknown status",true),
        ]{assert_eq!(storage_display(status),(label,warning));}
    }
    #[test]fn signed_deltas_and_positive_max_at_display_precision(){
        assert_eq!(delta_label(delta_tenths(-0.02)),"0.0");
        assert_eq!(delta_label(delta_tenths(28.84)),"+28.8");
        assert_eq!(delta_label(delta_tenths(-60.4)),"-60.4");
        assert_eq!(best_positive([-8,0,-1].into_iter()),None);
        assert_eq!(best_positive(std::iter::empty()),None);
        assert_eq!(best_positive([28,28,-1].into_iter()),Some(28));
    }
    #[test]fn preferences_roundtrip_all_presets_and_composer_states(){
        for composer in [false,true]{
            for shortcut in ShortcutPreset::ALL{
                for language in [crate::locale::Language::English,crate::locale::Language::Russian]{
                    let p=Preferences{composer,shortcut,language};
                    assert_eq!(Preferences::decode(&p.encode()),Some(p));
                }
                assert_eq!(shortcut.key(),shortcut.digit().to_string());
                assert_eq!(shortcut.label(),format!("Ctrl+Alt+{}",shortcut.key()));
            }
        }
        assert_eq!(Preferences::DEFAULT.shortcut,ShortcutPreset::Nine);
        assert!(Preferences::DEFAULT.composer);
    }
    #[test]fn preferences_reject_bad_version_values_and_extra_fields(){
        for v in [vec![2,1,9],vec![2,1,9,2],vec![1,2,9],vec![1,1,6],vec![1,1,9,1],vec![1,1]]{
            assert_eq!(Preferences::decode(&crate::storage_codec::encode_numbers(&v)),None);
        }
        for raw in ["","[1,1,9,0]","[1,+1,9,0]","[1,1,9,0,0]"]{assert_eq!(Preferences::decode(raw),None);}
        assert_eq!(Preferences::decode(&" ".repeat(129)),None);
    }
    #[test]fn preferences_read_legacy_v1_without_losing_choices(){
        let old=crate::storage_codec::encode_numbers(&[1,0,8]);
        let p=Preferences::decode(&old).unwrap();
        assert_eq!(p,Preferences{composer:false,shortcut:ShortcutPreset::Eight,language:crate::locale::Language::English});
        assert_eq!(Preferences::decode(&p.encode()),Some(p));
    }
    #[test]fn preferences_missing_and_invalid_load_differ(){
        let (p,s)=PreferenceLoad::read(None);assert_eq!(p,Preferences::DEFAULT);assert_eq!(s,PreferenceLoad::Missing);
        let (p,s)=PreferenceLoad::read(Some("bad"));assert_eq!(p,Preferences::DEFAULT);assert_eq!(s,PreferenceLoad::Invalid);
        assert!(!s.may_write(false));assert!(s.may_write(true));
        let p=Preferences{composer:false,shortcut:ShortcutPreset::Eight,language:crate::locale::Language::Russian};
        assert_eq!(PreferenceLoad::read(Some(&p.encode())),(p,PreferenceLoad::Loaded));
    }
    #[test]fn preferences_missing_recheck_blocks_overwrite_of_existing_record(){
        let missing=PreferenceLoad::Missing;
        assert!(missing.recheck_missing(false).may_write(false));
        let blocked=missing.recheck_missing(true);
        assert_eq!(blocked,PreferenceLoad::Uncertain);
        assert!(!blocked.may_write(false));assert!(blocked.may_write(true));
        assert_eq!(blocked.recheck_missing(false),blocked);
        assert_eq!(PreferenceLoad::Loaded.recheck_missing(true),PreferenceLoad::Loaded);
        assert_eq!(PreferenceLoad::Invalid.recheck_missing(false),PreferenceLoad::Invalid);
    }
    #[test]fn pending_action_expires_on_observed_account_roundtrip(){
        let mut current=ActionEpoch::default();let ticket=current;
        assert!(current.accepts(ticket));current.account_changed();assert!(!current.accepts(ticket));
        current.account_changed();assert!(!current.accepts(ticket));
        assert!(current.accepts(current));
    }
    #[test]fn pending_action_expires_after_composer_remount(){
        let mut current=ActionEpoch::default();let ticket=current;
        current.composer_changed();current.composer_changed();
        assert!(!current.accepts(ticket));assert!(current.accepts(current));
    }
    #[test]fn segment_span_uses_only_accepted_observations(){
        let mut s=ObservationSpan::default();
        assert_eq!(s.elapsed(),None);
        s.observe(1,Outcome::NeedsStats,1);assert_eq!(s.bounds(),None);
        s.observe(10,Outcome::StatsAccepted,1000);assert_eq!(s.elapsed(),Some(0));
        s.observe(10,Outcome::EventAccepted,6000);
        for outcome in [Outcome::Duplicate,Outcome::Cooldown,Outcome::Empty,Outcome::Rejected("invalid"),Outcome::ShopObserved]{
            s.observe(10,outcome,9000);
        }
        assert_eq!(s.bounds(),Some((1000,6000)));assert_eq!(s.elapsed(),Some(5000));
        s.observe(10,Outcome::StatsAccepted,11000);assert_eq!(s.elapsed(),Some(10000));
    }
    #[test]fn segment_span_clock_reversal_is_sticky_until_reset(){
        let mut s=ObservationSpan::default();
        s.observe(1,Outcome::StatsAccepted,1000);
        s.observe(1,Outcome::EventAccepted,2000);s.observe(1,Outcome::EventAccepted,1500);
        assert_eq!(s.elapsed(),None);
        s.observe(1,Outcome::StatsAccepted,3000);assert_eq!(s.elapsed(),None);
        s.observe(2,Outcome::StatsAccepted,4000);assert_eq!(s.elapsed(),Some(0));
        s.observe(2,Outcome::EventAccepted,4000);assert_eq!(s.elapsed(),Some(0));
        s.observe(2,Outcome::EventAccepted,5000);assert_eq!(s.elapsed(),Some(1000));
        s=ObservationSpan::default();assert_eq!(s.bounds(),None);
    }
    #[test]fn wilson_matches_reference_small_samples(){
        let (lo,hi)=wilson95(2,3).unwrap();
        assert!((lo-11.76208).abs()<0.001&&(hi-76.92758).abs()<0.001);
        let (lo,hi)=wilson95(4,6).unwrap();
        assert!((lo-16.81803).abs()<0.001&&(hi-68.73261).abs()<0.001);
    }
    #[test]fn wilson_empty_extremes_and_large_counts(){
        assert_eq!(wilson95(0,0),None);
        let (lo,hi)=wilson95(0,1).unwrap();assert_eq!(lo,0.0);assert!(hi>79.0&&hi<80.0);
        let (lo2,hi2)=wilson95(1,0).unwrap();assert_eq!(hi2,100.0);assert!((lo2-(100.0-hi)).abs()<1e-10);
        let (lo,hi)=wilson95(u32::MAX,u32::MAX).unwrap();
        assert!(lo<50.0&&hi>50.0&&hi-lo<0.01);
    }
    #[test]fn wilson_interval_narrows_at_same_observed_rate(){
        let (a,b)=wilson95(2,3).unwrap();let (c,d)=wilson95(20,30).unwrap();
        assert!(c>a&&d<b&&d-c<b-a);
    }
    #[test]fn navigation_remembers_success_and_explicit_open(){
        let mut n=NavigationMemory::new(0);
        assert_eq!(n.resolve(None),0);n.commit(3);
        assert_eq!(n.resolve(None),3);assert_eq!(n.resolve(Some(0)),0);
        // Resolving a requested screen is not a successful commit.
        assert_eq!(n.resolve(None),3);n.commit(0);assert_eq!(n.resolve(None),0);
    }
    #[test]fn navigation_reset_clears_previous_account_selection(){
        let mut n=NavigationMemory::new(0);n.commit(4);assert_eq!(n.resolve(None),4);
        n=NavigationMemory::new(0);
        assert_eq!(n.resolve(None),0);
    }
    #[test]fn write_failure_preserves_loaded_memory_but_blocks_uncertain_first_write(){
        let q=StorageStatus::JournalQueued;let e=StorageStatus::JournalError;
        for initial in [false,true]{
            assert_eq!(storage_write_decision(initial,true,q,e),(q,true));
        }
        assert_eq!(storage_write_decision(false,false,q,e),(e,true));
        let (status,retain)=storage_write_decision(true,false,q,e);
        assert_eq!(status,StorageStatus::InitialUncertain);assert!(!retain);
        assert!(!storage_count_known(status));assert!(!needs_initial_storage_check(status));
    }
    #[test]fn all_storage_states_have_explicit_wire_codes(){
        for (status,code) in [
            (StorageStatus::NotLoaded,"not_loaded"),
            (StorageStatus::Unloaded,"not_loaded"),
            (StorageStatus::ArchiveLoaded,"loaded"),
            (StorageStatus::JournalLoaded,"loaded"),
            (StorageStatus::HistoryLoaded,"loaded"),
            (StorageStatus::RankLoaded,"loaded"),
            (StorageStatus::BoardLoaded,"loaded"),
            (StorageStatus::LegacyLoaded,"legacy_loaded"),
            (StorageStatus::ArchiveMissing,"absent_or_read_error"),
            (StorageStatus::JournalMissing,"absent_or_read_error"),
            (StorageStatus::HistoryMissing,"absent_or_read_error"),
            (StorageStatus::RankMissing,"absent_or_read_error"),
            (StorageStatus::BoardMissing,"absent_or_read_error"),
            (StorageStatus::ArchiveInvalid,"invalid_writes_blocked"),
            (StorageStatus::JournalInvalid,"invalid_writes_blocked"),
            (StorageStatus::HistoryInvalid,"invalid_writes_blocked"),
            (StorageStatus::RankInvalid,"invalid_writes_blocked"),
            (StorageStatus::BoardInvalid,"invalid_writes_blocked"),
            (StorageStatus::ArchiveQueued,"write_queued_not_confirmed"),
            (StorageStatus::JournalQueued,"write_queued_not_confirmed"),
            (StorageStatus::HistoryQueued,"write_queued_not_confirmed"),
            (StorageStatus::RankQueued,"write_queued_not_confirmed"),
            (StorageStatus::RankCorrectionQueued,"write_queued_not_confirmed"),
            (StorageStatus::ReloadRequired,"reload_required"),
            (StorageStatus::InitialUncertain,"reload_required"),
            (StorageStatus::ArchiveError,"storage_error"),
            (StorageStatus::JournalError,"storage_error"),
            (StorageStatus::HistoryError,"storage_error"),
            (StorageStatus::RankError,"storage_error"),
            (StorageStatus::BoardError,"storage_error"),
            (StorageStatus::ArchiveRejected,"record_rejected"),
            (StorageStatus::JournalRejected,"record_rejected"),
        ]{assert_eq!(storage_label(status),code);assert!(!status.label().is_empty());}
    }
    #[test]fn diagnostic_storage_status_is_allowlisted(){
        assert_eq!(StorageStatus::ArchiveQueued.label(),"Write queued by host");
        assert_eq!(StorageStatus::Unknown.label(),"Unknown status");
        assert_eq!(storage_label(StorageStatus::ArchiveQueued),"write_queued_not_confirmed");
        assert_eq!(storage_label(StorageStatus::JournalInvalid),"invalid_writes_blocked");
        for status in [StorageStatus::ReloadRequired,StorageStatus::InitialUncertain]{
            assert_eq!(storage_label(status),"reload_required");assert!(!storage_count_known(status));assert_eq!(storage_display(status),("Reload required",true));
        }
        assert_eq!(storage_label(StorageStatus::JournalMissing),"absent_or_read_error");
        assert_eq!(storage_label(StorageStatus::Unknown),"unknown");
    }
    #[test]fn diagnostic_host_version_is_strict(){
        assert_eq!(host_version_label("2026.12.01.1955-39ea140"),"2026.12.01.1955-39ea140");
        assert_eq!(host_version_label("2026.12.13.2208-6e2a14fcb-pre.1797199733"),"2026.12.13.2208-6e2a14fcb-pre.1797199733");
        for bad in ["2026.12.13.2208-6e2a14fcb-pre.1797199733/secret","2026.12.13.2208-6e2a14fcb-pre.17971997330","2026.12.13.2208-6e2a14fcb-pre.abcdefghij","2026.12.13.2208-6e2a14fcb-dev.1797199733"]{
            assert_eq!(host_version_label(bad),"unrecognized");
        }
        for bad in ["","host/user","2026.12.01.1955-39ea140 extra","2026.12.01.1955-123456789012345678","2026.12.01.1955-xyz1234","2026.12.01.1955.01-abcdef0"]{
            assert_eq!(host_version_label(bad),"unrecognized");
        }
    }
    #[test]fn diagnostic_export_has_fixed_fields_and_no_raw_status(){
        let d=DiagnosticReport{parser:[15,0,2,18,1],journal_count:20,journal_total:140,..DiagnosticReport::default()};
        let raw=d.render("test-build","private/path",[StorageStatus::Unknown;8]);
        assert!(raw.contains("accepted=15; duplicates=0; rejected=2; window=18; cooldowns=1"));
        assert!(raw.contains("journal: 20 retained; 140 cumulative"));
        assert_eq!(raw.matches(": unknown").count(),8);
        for secret in ["secret_token","123456789012345678","private/path"]{assert!(!raw.contains(secret));}
        assert!(raw.ends_with('\n'));
    }
    #[test]fn freshness_only_moves_on_accepted_state(){
        let mut f=Freshness::default();
        for outcome in [Outcome::Duplicate,Outcome::ShopObserved,Outcome::Cooldown,Outcome::Empty,Outcome::IgnoredOld,Outcome::NeedsStats,Outcome::Rejected("invalid")]{f.observe(outcome,10);}
        assert_eq!(f,Freshness::default());
        f.observe(Outcome::StatsAccepted,20);f.observe(Outcome::EventAccepted,30);
        f.observe(Outcome::Duplicate,40);f.observe(Outcome::Cooldown,50);
        assert_eq!(f,Freshness{accepted:Some(30),stats:Some(20)});
        f.observe(Outcome::StatsAccepted,60);
        assert_eq!(f,Freshness{accepted:Some(60),stats:Some(60)});
    }
    #[test]fn freshness_uses_actual_receipt_clock_and_resets(){
        let mut f=Freshness::default();
        f.observe(Outcome::StatsAccepted,100);f.observe(Outcome::EventAccepted,90);
        assert_eq!(f.accepted,Some(90));assert_eq!(f.stats,Some(100));
        assert_eq!(80u64.checked_sub(f.accepted.unwrap()),None);
        f=Freshness::default();assert_eq!((f.accepted,f.stats),(None,None));
    }
    #[test]fn receipt_age_distinguishes_missing_zero_and_clock_reversal(){
        assert_eq!(receipt_age(None,1000),ReceiptAge::Unknown);
        assert_eq!(receipt_age(Some(1000),1000),ReceiptAge::Elapsed(0));
        assert_eq!(receipt_age(Some(1000),1234),ReceiptAge::Elapsed(234));
        assert_eq!(receipt_age(Some(1001),1000),ReceiptAge::ClockReversed);
    }
    #[test]fn native_slider_accepts_only_valid_integer_steps(){
        for n in 3..=60{assert_eq!(slider_integer(&n.to_string(),3,60),Some(n));}
        for n in 0..=35{assert_eq!(slider_integer(&format!("{n}.0"),0,35),Some(n));}
        assert_eq!(slider_integer("5.000001",3,60),Some(5));
        assert_eq!(slider_integer("2.999999",3,60),Some(3));
        for raw in ["","NaN","inf","-inf","2","61","4.25","-1","1e100","5s","4,5"]{
            assert_eq!(slider_integer(raw,3,60),None,"{raw}");
        }
        assert_eq!(slider_integer("36",0,35),None);
        assert_eq!(slider_integer("0",35,0),None);
    }
    #[test]fn segmented_choice_accepts_only_existing_canonical_ids(){
        for count in [2,3]{
            for i in 0..count{assert_eq!(segmented_index(&i.to_string(),count),Some(i));}
            assert_eq!(segmented_index(&count.to_string(),count),None);
            for raw in ["","00","01","+1","-1","1.0","1 "," 1","Any space","99999999999999999999999999"]{
                assert_eq!(segmented_index(raw,count),None,"{raw}");
            }
        }
        assert_eq!(segmented_index("0",0),None);
    }
    #[test]fn horizon_select_preserves_exact_planner_and_endgame_presets(){
        let planner_options=&crate::planner::Settings::HORIZONS;
        let endgame_options=&crate::endgame::Settings::HORIZONS;
        let mut planner=crate::planner::Settings::DEFAULT;
        let mut endgame=crate::endgame::Settings::DEFAULT;
        for seconds in [43200,900,21600,1800,10800,3600]{
            let raw=seconds.to_string();
            planner.select_horizon(horizon_option(&raw,planner_options).unwrap());
            endgame.select_horizon(horizon_option(&raw,endgame_options).unwrap());
            assert_eq!(planner.horizon(),seconds);
            assert_eq!(endgame.horizon(),seconds);
        }
        for raw in ["","0900","+900","900.0","900 "," 900","15m","0","901","4294967296"]{
            assert_eq!(horizon_option(raw,planner_options),None,"{raw}");
            assert_eq!(horizon_option(raw,endgame_options),None,"{raw}");
        }
        planner.select_horizon(901);
        endgame.select_horizon(901);
        assert_eq!(planner.horizon(),3600);
        assert_eq!(endgame.horizon(),3600);
    }
    #[test]fn native_progress_fraction_is_bounded_and_unknown_at_zero_max(){
        assert_eq!(progress_fraction(0,0),None);
        assert_eq!(progress_fraction(42,0),None);
        assert_eq!(progress_fraction(0,35),Some(0.0));
        assert_eq!(progress_fraction(35,35),Some(1.0));
        assert_eq!(progress_fraction(36,35),Some(1.0));
        assert_eq!(progress_fraction(3,5),Some(0.6));
        assert_eq!(progress_fraction(583,1000),Some(0.583));
        assert_eq!(progress_fraction(u32::MAX,u32::MAX),Some(1.0));
        assert_eq!(progress_fraction(u32::MAX/2,u32::MAX),Some(0.5));
        for max in [5,10,30,35,1000]{
            let mut previous=0.0;
            for value in 0..=max{
                let fraction=progress_fraction(value,max).unwrap();
                assert!(fraction.is_finite()&&(0.0..=1.0).contains(&fraction));
                assert!(fraction>=previous);
                assert!((f64::from(fraction)-f64::from(value)/f64::from(max)).abs()<1e-7);
                previous=fraction;
            }
        }
    }
    #[test]fn progress_palette_is_bounded_monotonic_and_keeps_partial_cells(){
        assert_eq!(segment_palette(0),0);assert_eq!(segment_palette(1000),20);
        assert_eq!(segment_palette(500),10);assert_eq!(segment_palette(860),17);
        assert_eq!(segment_palette(1),1);assert_eq!(segment_palette(999),19);
        for i in 1..=1000{
            assert!(segment_palette(i)>=segment_palette(i-1));
            assert!(i.abs_diff(segment_palette(i)*50)<=50);
        }
    }
    #[test]fn accuracy_fill_is_fractional_bounded_and_unknown_when_empty(){
        assert_eq!(accuracy_fill(0,0),None);
        assert_eq!(accuracy_fill(0,1),Some(0));
        assert_eq!(accuracy_fill(1,0),Some(1000));
        assert_eq!(accuracy_fill(162,116),Some(583));
        assert_eq!(accuracy_fill(1,2),Some(333));
        assert_eq!(accuracy_fill(u32::MAX,u32::MAX),Some(500));
        assert_eq!(accuracy_fill(u32::MAX,0),Some(1000));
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
    #[test]fn visible_history_moves_are_distinct_and_cover_every_valid_destination(){
        let directions=[PageMove::Newest,PageMove::Newer,PageMove::Older,PageMove::Oldest];
        for total in [0,1,10,11,20,21,128,256,1024]{
            let pages=HistoryPage::new(total,0).pages;
            for index in 0..pages.max(1){
                let p=HistoryPage::new(total,index);
                let mut targets=std::collections::BTreeSet::new();
                for direction in directions{
                    if p.show_move(direction){
                        let next=p.moved(direction).index;
                        assert_ne!(next,p.index);
                        assert!(targets.insert(next),"duplicate page destination");
                    }
                }
                let expected=directions.into_iter().map(|d|p.moved(d).index)
                    .filter(|&next|next!=p.index).collect::<std::collections::BTreeSet<_>>();
                assert_eq!(targets,expected);
            }
        }
    }
    #[test]fn history_every_retained_row_exactly_once(){
        for n in [11,20,32,128,256,1024]{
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
    #[test]fn page_callbacks_reject_detached_body_and_replaced_shell(){
        assert!(page_generation_current(true,1,1,2,true,false));
        assert!(page_generation_current(false,2,1,2,true,false));
        assert!(page_generation_current(false,3,1,2,true,true));
        assert!(!page_generation_current(false,2,1,4,true,false));
        assert!(!page_generation_current(true,1,5,6,true,false));
        assert!(!page_generation_current(false,4,1,4,false,false));
        assert!(!page_generation_current(false,3,1,4,false,true));
        assert!(!page_generation_current(false,0,1,4,true,true));
        assert!(page_generation_current(true,1,1,4,false,false));
    }
    #[test]fn live_refresh_is_opt_in_and_coalesces_one_ticket(){
        let mut live=LiveRefresh::new();
        assert!(!live.enabled());assert!(!live.queue(1));
        live.set_enabled(true);assert!(live.enabled()&&live.can_queue());
        assert!(!live.queue(0));assert!(live.queue(1));
        assert!(!live.can_queue());assert!(!live.queue(2));assert!(!live.take(2));
        assert!(live.take(1));assert!(!live.take(1));assert!(live.can_queue());
        assert!(live.queue(2));live.invalidate();assert!(!live.take(2));
        assert!(live.queue(3));live.set_enabled(false);assert!(!live.take(3));
        live.set_enabled(true);assert!(live.queue(4));assert!(!live.take(3));assert!(live.take(4));
        live=LiveRefresh::new();assert!(!live.can_queue());
    }
    #[test]fn live_refresh_ignores_unchanged_events_but_not_invalidations(){
        for outcome in [Outcome::Duplicate,Outcome::Cooldown,Outcome::Empty,Outcome::Rejected("rejected"),Outcome::SelfTarget,Outcome::ShopObserved]{
            assert!(!live_observation(outcome,false,false));
            assert!(live_observation(outcome,true,false));
        }
        assert!(live_observation(Outcome::StatsAccepted,false,false));
        assert!(live_observation(Outcome::EventAccepted,false,false));
        assert!(live_observation(Outcome::ShopObserved,false,true));
        assert!(!live_observation(Outcome::Duplicate,false,true));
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
