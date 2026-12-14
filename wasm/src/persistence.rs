//! Host storage integration and account-scoped state transitions.
use crate::{
    Hook, VERSION, BoardSection, EconomySection, PlannerPane, SessionSection,
    ACCOUNT, ACTION_EPOCH, ARCHIVE, ARCHIVE_PAGE, ARCHIVE_THROWS, BALANCE_CHART,
    BALANCE_SCOPE, BALANCE_AXIS, SESSION_LOCAL_TIME, BOARD, BOARD_DETAILS, BOARD_METRIC, BOARD_SECTION, BOARD_STATUS,
    BOARD_WINDOW, DIAGNOSTIC_DETAILS, DIAGNOSTIC_SECTION, ECONOMY_DETAILS,
    ECONOMY_SECTION, ENDGAME_SETTINGS, EXTRA_RANK, EXTRA_RANK_STATUS, FRESHNESS,
    HISTORY, HISTORY_STATUS, JOURNAL, JOURNAL_COVERAGE, JOURNAL_FILTER, JOURNAL_PAGE, LIVE_REFRESH,
    JOURNAL_STATUS, LAST_SCREEN, MODEL_CACHE, OBSERVATION_SPAN, OWNER_FOREIGN,
    OWNER_UNVERIFIED, OWNER_VERIFIED, PERF, PERF_ENABLED, PERSONAL, PLANNER,
    PLANNER_OBJECTIVE, PLANNER_PANE, PLANNER_PAYBACK, PLANNER_SETTINGS, RANK_PAGE,
    RESTORED_SKIPPED, SAVE_STATUS, SESSION_DETAILS, SESSION_SECTION, SHOP,
    SHOP_EVIDENCE, SHOP_STATUS, TIMING, TRACKER, TREND_CHART, UPDATE_IGNORED,
    UPDATE_ROUTED, UPDATE_UNCERTAIN, catalog, endgame, journal, optimizer,
    performance, planner, ui_state,
};
use crate::archive::{Archive, Record};
use crate::board::{Board, Metric, Personal, PlotSize, Window};
use crate::core::Tracker;
use crate::economy::Timing;
use crate::history::History;
use crate::journal::Journal;
use crate::sunbird::plugin::{host::current_user, log::{Level, write}, storage};
use std::rc::Rc;

// get(None) and an empty key list are ambiguous in the host contract.
// A positive result is sufficient to block an uncertain first write;
// two negative results are not a transactional absence guarantee.
pub(super) fn storage_key_present(key:&str)->bool{
    storage::get(key).is_some()||storage::keys().iter().any(|k|k==key)
}
fn archive_key(me:u64)->String{format!("snowball-archive-v1-{me}")}
pub(super) fn sync_account()->Option<u64>{
    let user=current_user();
    ACCOUNT.with_borrow_mut(|old|{
        if *old==user{return;}
        let mut epoch=ACTION_EPOCH.get();epoch.account_changed();ACTION_EPOCH.set(epoch);
        LIVE_REFRESH.set(ui_state::LiveRefresh::new());
        UPDATE_IGNORED.set(0);UPDATE_UNCERTAIN.set(0);UPDATE_ROUTED.set(0);
        OWNER_VERIFIED.set(0);OWNER_FOREIGN.set(0);OWNER_UNVERIFIED.set(0);RESTORED_SKIPPED.set(0);
        PERF_ENABLED.set(false);PERF.set(performance::Report::new());
        FRESHNESS.set(ui_state::Freshness::default());
        OBSERVATION_SPAN.set(ui_state::ObservationSpan::default());
        TREND_CHART.set((PlotSize::Wide,false));BALANCE_CHART.set((PlotSize::Wide,true));BALANCE_SCOPE.set(Hook::BalanceAll);BALANCE_AXIS.set(journal::BalanceAxis::Observations);BOARD_DETAILS.set(false);DIAGNOSTIC_DETAILS.set(false);SESSION_DETAILS.set(false);SESSION_LOCAL_TIME.set(false);ECONOMY_DETAILS.set(false);DIAGNOSTIC_SECTION.set(Hook::DiagnosticStatus);
        let mut navigation=LAST_SCREEN.get();navigation.reset();LAST_SCREEN.set(navigation);
        JOURNAL_PAGE.set(0);RANK_PAGE.set(0);ARCHIVE_PAGE.set(0);JOURNAL_FILTER.set(journal::EventFilter::All);ARCHIVE_THROWS.set(false);
        TRACKER.set(Tracker::default());ARCHIVE.set(None);JOURNAL.set(None);JOURNAL_COVERAGE.set(endgame::Coverage::new());JOURNAL_STATUS.set("Waiting for account");SESSION_SECTION.set(SessionSection::Review);HISTORY.set(None);HISTORY_STATUS.set("Waiting for account");BOARD_SECTION.set(BoardSection::Scores);PERSONAL.set([None,None,None]);EXTRA_RANK.set([None,None]);EXTRA_RANK_STATUS.set(["Waiting for account";2]);BOARD_METRIC.set(Metric::Hits);BOARD_WINDOW.set(Window::H1);SHOP.set(None);SHOP_EVIDENCE.set(catalog::ShopEvidence::new());ECONOMY_SECTION.set(EconomySection::Shop);TIMING.set(Timing::DEFAULT);MODEL_CACHE.set(None);PLANNER.with_borrow_mut(|w|w.clear());PLANNER_SETTINGS.set(planner::Settings::DEFAULT);PLANNER_OBJECTIVE.set(optimizer::Objective::Hits);PLANNER_PANE.set(PlannerPane::Strategy);PLANNER_PAYBACK.set(0);ENDGAME_SETTINGS.set(endgame::Settings::DEFAULT);SHOP_STATUS.set("Waiting for shop");*old=user;
        let Some(me)=user else{SAVE_STATUS.set("Waiting for account");return;};
        load_history(me);
        load_extra_ranks(me);
        load_journal(me);
        match storage::get(&archive_key(me)){
            Some(raw)=>match Archive::decode(&raw,me){
                Some(a)=>{ARCHIVE.set(Some(a));SAVE_STATUS.set("Historical archive loaded");}
                None=>{SAVE_STATUS.set("Invalid or unsupported archive; writes blocked");write(Level::Warn,concat!("Snowball ",env!("CARGO_PKG_VERSION"),": archive validation failed; original preserved"));}
            },
            None=>{ARCHIVE.set(Some(Archive::new(me)));SAVE_STATUS.set("Archive not returned (absent or read error)");}
        }
        let archive=ARCHIVE.with_borrow(|a|a.as_ref().and_then(Archive::last).map(|r|r.message));
        let journal=JOURNAL.with_borrow(|j|j.as_ref().and_then(|j|j.entries.last()).map(|e|e.message));
        TRACKER.set(Tracker::with_saved_boundary(archive,journal));
    });
    user
}
// Keep the existing key: v4 reads v3 in place and never forks history.
fn journal_key(me:u64)->String{format!("snowball-journal-v3-{me}")}
fn load_journal(me:u64){
    // Read current v3/v4 in place; never load deleted older keys.
    match storage::get(&journal_key(me)){
        Some(raw)=>match Journal::decode(&raw,me){
            Some(j)=>{JOURNAL.set(Some(j));JOURNAL_STATUS.set("Saved journal loaded");}
            None=>{JOURNAL.set(None);JOURNAL_STATUS.set("Invalid journal; writes blocked");}
        },
        None=>{JOURNAL.set(Some(Journal::new(me)));JOURNAL_STATUS.set("Journal v3 not returned (absent or read error)");}
    }
}
pub(super) fn persist_journal(me:u64,event:journal::Event,outcome:&str,message:u64,time:u64){
    let (entry,segment)=TRACKER.with_borrow(|t|(journal::Entry::accepted(t,event,outcome,message,time),t.segment));
    let Some(entry)=entry else{
        if matches!(outcome,"stats accepted"|"event accepted"|"cooldown; unchanged"|"empty; unchanged"){
            note_journal_retention(segment,false);
        }
        return;
    };
    let retained=JOURNAL.with_borrow_mut(|slot|{
        let Some(j)=slot.as_mut() else{return false;};
        let initial_missing=JOURNAL_STATUS.with_borrow(|s|ui_state::needs_initial_storage_check(s));
        let key=journal_key(me);
        if initial_missing&&storage_key_present(&key){
            *slot=None;JOURNAL_STATUS.set("Storage changed; reload required");return false;
        }
        if j.account!=me||!j.push(entry){
            if !initial_missing{JOURNAL_STATUS.set("Journal rejected entry (order, validity or counter overflow)");}
            return false;
        }
        match storage::set(&key,&j.encode()){
            Ok(())=>JOURNAL_STATUS.set("Journal write queued by host"),
            Err(_) if initial_missing=>{*slot=None;JOURNAL_STATUS.set("Initial write uncertain; reload required");return false;},
            Err(_)=>JOURNAL_STATUS.set("Journal storage error; disk not confirmed"),
        }
        true // retained in memory, NOT confirmed on disk
    });
    note_journal_retention(segment,retained);
}
fn note_journal_retention(segment:u64,retained:bool){
    let mut coverage=JOURNAL_COVERAGE.get();
    coverage.record(segment,retained);
    JOURNAL_COVERAGE.set(coverage);
}
fn history_key(me:u64)->String{format!("snowball-observations-v1-{me}")}
fn load_history(me:u64){
    match storage::get(&history_key(me)){
        Some(raw)=>match History::decode(&raw,me){
            Some(h)=>{HISTORY.set(Some(h));HISTORY_STATUS.set("Saved observations loaded");}
            None=>{HISTORY.set(None);HISTORY_STATUS.set("Invalid observations archive; writes blocked");}
        },
        None=>{HISTORY.set(Some(History::new(me)));HISTORY_STATUS.set("Catalog/rank archive not returned (absent or read error)");}
    }
}
pub(super) fn update_history(me:u64,f:impl FnOnce(&mut History)->bool){
    HISTORY.with_borrow_mut(|slot|{
        let Some(h)=slot.as_mut() else{return;};
        let initial_missing=HISTORY_STATUS.with_borrow(|s|ui_state::needs_initial_storage_check(s));
        let key=history_key(me);
        if initial_missing&&storage_key_present(&key){
            *slot=None;HISTORY_STATUS.set("Storage changed; reload required");return;
        }
        if h.account!=me||!f(h){return;}
        match storage::set(&key,&h.encode()){
            Ok(())=>HISTORY_STATUS.set("Observations write queued by host"),
            Err(_) if initial_missing=>{*slot=None;HISTORY_STATUS.set("Initial write uncertain; reload required");},
            Err(_)=>HISTORY_STATUS.set("Observations storage error; disk not confirmed"),
        }
    });
}
pub(super) fn persist(me:u64,message:u64,time:u64){
    let r=TRACKER.with_borrow(|t|Record::from_tracker(t,message,time));
    let Some(r)=r else{return;};
    ARCHIVE.with_borrow_mut(|slot|{
        let Some(a)=slot.as_mut() else{return;};
        let initial_missing=SAVE_STATUS.with_borrow(|s|ui_state::needs_initial_storage_check(s));
        let key=archive_key(me);
        if initial_missing&&storage_key_present(&key){
            *slot=None;SAVE_STATUS.set("Storage changed; reload required");return;
        }
        if a.account!=me||!a.push(r){
            if !initial_missing{SAVE_STATUS.set("Archive rejected non-increasing record");}
            return;
        }
        match storage::set(&key,&a.encode()){
            Ok(())=>SAVE_STATUS.set("Write queued by host"),
            Err(_) if initial_missing=>{*slot=None;SAVE_STATUS.set("Initial write uncertain; reload required");},
            Err(e)=>{SAVE_STATUS.set("Host storage error; disk not confirmed");write(Level::Warn,&format!("Snowball {VERSION}: storage error: {e:?}"));}
        }
    });
}
const LEGACY_BOARD_KEY:&str="snowball-board-v1";
fn extra_rank_key(me:u64,metric:Metric)->String{format!("snowball-rank-{}-v1-{me}",metric.label().to_ascii_lowercase())}
fn load_extra_ranks(me:u64){
    for metric in [Metric::Coins,Metric::Pelted]{
        let i=metric.index()-1;
        let (h,status)=match storage::get(&extra_rank_key(me,metric)){
            Some(raw)=>match History::decode(&raw,me).filter(|h|h.quotes.is_empty()){
                Some(h)=>(Some(h),"Saved rank history loaded"),
                None=>(None,"Invalid rank archive; writes blocked"),
            },
            None=>(Some(History::new(me)),"Rank archive not returned (absent or read error)"),
        };
        EXTRA_RANK.with_borrow_mut(|s|s[i]=h);
        EXTRA_RANK_STATUS.with_borrow_mut(|s|s[i]=status);
    }
}
pub(super) fn record_rank(me:u64,metric:Metric,p:&Personal,message:u64,time:u64){
    if metric==Metric::Hits{update_history(me,|h|h.observe_rank(p,message,time));return;}
    let i=metric.index()-1;
    EXTRA_RANK.with_borrow_mut(|slot|{
        let Some(h)=slot[i].as_mut() else{return;};
        let initial_missing=EXTRA_RANK_STATUS.with_borrow(|s|ui_state::needs_initial_storage_check(s[i]));
        let key=extra_rank_key(me,metric);
        if initial_missing&&storage_key_present(&key){
            slot[i]=None;EXTRA_RANK_STATUS.with_borrow_mut(|s|s[i]="Storage changed; reload required");return;
        }
        if h.account!=me||!h.observe_rank(p,message,time){return;}
        let status=match storage::set(&key,&h.encode()){
            Ok(())=>"Rank write queued by host",
            Err(_) if initial_missing=>{slot[i]=None;"Initial write uncertain; reload required"},
            Err(_)=>"Rank storage error; disk not confirmed",
        };
        EXTRA_RANK_STATUS.with_borrow_mut(|s|s[i]=status);
    });
}
pub(super) fn invalidate_rank(me:u64,metric:Metric,message:u64){
    if metric==Metric::Hits{update_history(me,|h|h.invalidate_rank(message));return;}
    let i=metric.index()-1;
    EXTRA_RANK.with_borrow_mut(|slot|{
        let Some(h)=slot[i].as_mut() else{return;};
        let initial_missing=EXTRA_RANK_STATUS.with_borrow(|s|ui_state::needs_initial_storage_check(s[i]));
        let key=extra_rank_key(me,metric);
        if initial_missing&&storage_key_present(&key){
            slot[i]=None;EXTRA_RANK_STATUS.with_borrow_mut(|s|s[i]="Storage changed; reload required");return;
        }
        if h.account!=me||!h.invalidate_rank(message){return;}
        let status=match storage::set(&key,&h.encode()){
            Ok(())=>"Rank correction queued by host",
            Err(_) if initial_missing=>{slot[i]=None;"Initial write uncertain; reload required"},
            Err(_)=>"Rank storage error; disk not confirmed",
        };
        EXTRA_RANK_STATUS.with_borrow_mut(|s|s[i]=status);
    });
}
pub(super) fn load_board(){
    for metric in Metric::ALL{
        let (raw,legacy)=match storage::get(metric.key()){
            Some(raw)=>(Some(raw),false),
            None if metric==Metric::Hits=>(storage::get(LEGACY_BOARD_KEY),true),
            None=>(None,false),
        };
        let (board,status)=match raw{
            Some(raw)=>match Board::decode(&raw){
                Some(b)=>(Some(b),if legacy{"Legacy hits loaded; original retained"}else{"Historical leaderboard loaded"}),
                None=>(None,"Invalid board archive; writes blocked"),
            },
            None=>(Some(Board::default()),"Board archive not returned (absent or read error)"),
        };
        BOARD.with_borrow_mut(|b|b[metric.index()]=board.map(Rc::new));
        BOARD_STATUS.with_borrow_mut(|s|s[metric.index()]=status);
    }
}
