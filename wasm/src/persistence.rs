//! Host storage integration and account-scoped state transitions.
use crate::{
    VERSION, ACTION_EPOCH, LIVE_REFRESH, journal, ui_state,
};
use crate::archive::{Archive, Record};
use crate::board::{Board, Metric, Personal};
use crate::core::Tracker;
use crate::history::History;
use crate::journal::Journal;
use crate::sunbird::plugin::{host::current_user, log::{Level, write}, storage};
use std::rc::Rc;
use crate::ui_state::StorageStatus;

// get(None) and an empty key list are ambiguous in the host contract.
// A positive result is sufficient to block an uncertain first write;
// two negative results are not a transactional absence guarantee.
pub(super) fn storage_key_present(key:&str)->bool{
    storage::get(key).is_some()||storage::keys().iter().any(|k|k==key)
}
fn archive_key(me:u64)->String{format!("snowball-archive-v1-{me}")}
pub(super) fn sync_account()->Option<u64>{
    let user=current_user();
    if crate::account_state(|owned|owned.data.user)==user{return user;}
    {
        let mut epoch=ACTION_EPOCH.get();epoch.account_changed();ACTION_EPOCH.set(epoch);
        LIVE_REFRESH.set(ui_state::LiveRefresh::new());
        crate::ACCOUNT_STATE.set(crate::AccountState::new(user));
        let Some(me)=user else{return user;};
        load_history(me);
        load_extra_ranks(me);
        load_journal(me);
        match storage::get(&archive_key(me)){
            Some(raw)=>match Archive::decode(&raw,me){
                Some(a)=>{crate::account_state(|owned|*owned.data.archive.borrow_mut()=Some(a));crate::account_state(|owned|*owned.data.save_status.borrow_mut()=StorageStatus::ArchiveLoaded);}
                None=>{crate::account_state(|owned|*owned.data.save_status.borrow_mut()=StorageStatus::ArchiveInvalid);write(Level::Warn,concat!("Snowball ",env!("CARGO_PKG_VERSION"),": archive validation failed; original preserved"));}
            },
            None=>{crate::account_state(|owned|*owned.data.archive.borrow_mut()=Some(Archive::new(me)));crate::account_state(|owned|*owned.data.save_status.borrow_mut()=StorageStatus::ArchiveMissing);}
        }
        let archive=crate::account_state(|owned|crate::read_field(&owned.data.archive,|a|a.as_ref().and_then(Archive::last).map(|r|r.message)));
        let journal=crate::account_state(|owned|crate::read_field(&owned.data.journal,|j|j.as_ref().and_then(|j|j.entries.last()).map(|e|e.message)));
        crate::account_state(|owned|*owned.data.tracker.borrow_mut()=Tracker::with_saved_boundary(archive,journal));
    }
    user
}
// Keep the existing key: v4 reads v3 in place and never forks history.
fn journal_key(me:u64)->String{format!("snowball-journal-v3-{me}")}
fn load_journal(me:u64){
    // Read current v3/v4 in place; never load deleted older keys.
    match storage::get(&journal_key(me)){
        Some(raw)=>match Journal::decode(&raw,me){
            Some(j)=>{crate::account_state(|owned|*owned.data.journal.borrow_mut()=Some(j));crate::account_state(|owned|*owned.data.journal_status.borrow_mut()=StorageStatus::JournalLoaded);}
            None=>{crate::account_state(|owned|*owned.data.journal.borrow_mut()=None);crate::account_state(|owned|*owned.data.journal_status.borrow_mut()=StorageStatus::JournalInvalid);}
        },
        None=>{crate::account_state(|owned|*owned.data.journal.borrow_mut()=Some(Journal::new(me)));crate::account_state(|owned|*owned.data.journal_status.borrow_mut()=StorageStatus::JournalMissing);}
    }
}
pub(super) fn persist_journal(me:u64,event:journal::Event,outcome:crate::core::Outcome,message:u64,time:u64){
    let (entry,segment)=crate::account_state(|owned|crate::read_field(&owned.data.tracker,|t|(journal::Entry::accepted(t,event,outcome,message,time),t.segment)));
    let Some(entry)=entry else{
        if outcome.journal_candidate(){
            note_journal_retention(segment,false);
        }
        return;
    };
    let retained=crate::account_state(|owned|crate::mutate_field(&owned.data.journal,|slot|{
        let Some(j)=slot.as_mut() else{return false;};
        let initial_missing=crate::account_state(|owned|crate::read_field(&owned.data.journal_status,|s|ui_state::needs_initial_storage_check(*s)));
        let key=journal_key(me);
        if initial_missing&&storage_key_present(&key){
            *slot=None;crate::account_state(|owned|*owned.data.journal_status.borrow_mut()=StorageStatus::ReloadRequired);return false;
        }
        if j.account!=me||!j.push(entry){
            if !initial_missing{crate::account_state(|owned|*owned.data.journal_status.borrow_mut()=StorageStatus::JournalRejected);}
            return false;
        }
        match storage::set(&key,&j.encode()){
            Ok(())=>crate::account_state(|owned|*owned.data.journal_status.borrow_mut()=StorageStatus::JournalQueued),
            Err(_) if initial_missing=>{*slot=None;crate::account_state(|owned|*owned.data.journal_status.borrow_mut()=StorageStatus::InitialUncertain);return false;},
            Err(_)=>crate::account_state(|owned|*owned.data.journal_status.borrow_mut()=StorageStatus::JournalError),
        }
        true // retained in memory, NOT confirmed on disk
    }));
    note_journal_retention(segment,retained);
}
fn note_journal_retention(segment:u64,retained:bool){
    let mut coverage=crate::account_state(|owned|owned.data.journal_coverage.get());
    coverage.record(segment,retained);
    crate::account_state(|owned|owned.data.journal_coverage.set(coverage));
}
fn history_key(me:u64)->String{format!("snowball-observations-v1-{me}")}
fn load_history(me:u64){
    match storage::get(&history_key(me)){
        Some(raw)=>match History::decode(&raw,me){
            Some(h)=>{crate::account_state(|owned|*owned.data.history.borrow_mut()=Some(h));crate::account_state(|owned|*owned.data.history_status.borrow_mut()=StorageStatus::HistoryLoaded);}
            None=>{crate::account_state(|owned|*owned.data.history.borrow_mut()=None);crate::account_state(|owned|*owned.data.history_status.borrow_mut()=StorageStatus::HistoryInvalid);}
        },
        None=>{crate::account_state(|owned|*owned.data.history.borrow_mut()=Some(History::new(me)));crate::account_state(|owned|*owned.data.history_status.borrow_mut()=StorageStatus::HistoryMissing);}
    }
}
pub(super) fn update_history(me:u64,f:impl FnOnce(&mut History)->bool){
    crate::account_state(|owned|crate::mutate_field(&owned.data.history,|slot|{
        let Some(h)=slot.as_mut() else{return;};
        let initial_missing=crate::account_state(|owned|crate::read_field(&owned.data.history_status,|s|ui_state::needs_initial_storage_check(*s)));
        let key=history_key(me);
        if initial_missing&&storage_key_present(&key){
            *slot=None;crate::account_state(|owned|*owned.data.history_status.borrow_mut()=StorageStatus::ReloadRequired);return;
        }
        if h.account!=me||!f(h){return;}
        match storage::set(&key,&h.encode()){
            Ok(())=>crate::account_state(|owned|*owned.data.history_status.borrow_mut()=StorageStatus::HistoryQueued),
            Err(_) if initial_missing=>{*slot=None;crate::account_state(|owned|*owned.data.history_status.borrow_mut()=StorageStatus::InitialUncertain);},
            Err(_)=>crate::account_state(|owned|*owned.data.history_status.borrow_mut()=StorageStatus::HistoryError),
        }
    }));
}
pub(super) fn persist(me:u64,message:u64,time:u64){
    let r=crate::account_state(|owned|crate::read_field(&owned.data.tracker,|t|Record::from_tracker(t,message,time)));
    let Some(r)=r else{return;};
    crate::account_state(|owned|crate::mutate_field(&owned.data.archive,|slot|{
        let Some(a)=slot.as_mut() else{return;};
        let initial_missing=crate::account_state(|owned|crate::read_field(&owned.data.save_status,|s|ui_state::needs_initial_storage_check(*s)));
        let key=archive_key(me);
        if initial_missing&&storage_key_present(&key){
            *slot=None;crate::account_state(|owned|*owned.data.save_status.borrow_mut()=StorageStatus::ReloadRequired);return;
        }
        if a.account!=me||!a.push(r){
            if !initial_missing{crate::account_state(|owned|*owned.data.save_status.borrow_mut()=StorageStatus::ArchiveRejected);}
            return;
        }
        match storage::set(&key,&a.encode()){
            Ok(())=>crate::account_state(|owned|*owned.data.save_status.borrow_mut()=StorageStatus::ArchiveQueued),
            Err(_) if initial_missing=>{*slot=None;crate::account_state(|owned|*owned.data.save_status.borrow_mut()=StorageStatus::InitialUncertain);},
            Err(e)=>{crate::account_state(|owned|*owned.data.save_status.borrow_mut()=StorageStatus::ArchiveError);write(Level::Warn,&format!("Snowball {VERSION}: storage error: {e:?}"));}
        }
    }));
}
const LEGACY_BOARD_KEY:&str="snowball-board-v1";
fn extra_rank_key(me:u64,metric:Metric)->String{format!("snowball-rank-{}-v1-{me}",metric.label().to_ascii_lowercase())}
fn load_extra_ranks(me:u64){
    for metric in [Metric::Coins,Metric::Pelted]{
        let i=metric.index()-1;
        let (h,status)=match storage::get(&extra_rank_key(me,metric)){
            Some(raw)=>match History::decode(&raw,me).filter(|h|h.quotes.is_empty()){
                Some(h)=>(Some(h),StorageStatus::RankLoaded),
                None=>(None,StorageStatus::RankInvalid),
            },
            None=>(Some(History::new(me)),StorageStatus::RankMissing),
        };
        crate::account_state(|owned|crate::mutate_field(&owned.data.extra_rank,|s|s[i]=h));
        crate::account_state(|owned|crate::mutate_field(&owned.data.extra_rank_status,|s|s[i]=status));
    }
}
pub(super) fn record_rank(me:u64,metric:Metric,p:&Personal,message:u64,time:u64){
    if metric==Metric::Hits{update_history(me,|h|h.observe_rank(p,message,time));return;}
    let i=metric.index()-1;
    crate::account_state(|owned|crate::mutate_field(&owned.data.extra_rank,|slot|{
        let Some(h)=slot[i].as_mut() else{return;};
        let initial_missing=crate::account_state(|owned|crate::read_field(&owned.data.extra_rank_status,|s|ui_state::needs_initial_storage_check(s[i])));
        let key=extra_rank_key(me,metric);
        if initial_missing&&storage_key_present(&key){
            slot[i]=None;crate::account_state(|owned|crate::mutate_field(&owned.data.extra_rank_status,|s|s[i]=StorageStatus::ReloadRequired));return;
        }
        if h.account!=me||!h.observe_rank(p,message,time){return;}
        let status=match storage::set(&key,&h.encode()){
            Ok(())=>StorageStatus::RankQueued,
            Err(_) if initial_missing=>{slot[i]=None;StorageStatus::InitialUncertain},
            Err(_)=>StorageStatus::RankError,
        };
        crate::account_state(|owned|crate::mutate_field(&owned.data.extra_rank_status,|s|s[i]=status));
    }));
}
pub(super) fn invalidate_rank(me:u64,metric:Metric,message:u64){
    if metric==Metric::Hits{update_history(me,|h|h.invalidate_rank(message));return;}
    let i=metric.index()-1;
    crate::account_state(|owned|crate::mutate_field(&owned.data.extra_rank,|slot|{
        let Some(h)=slot[i].as_mut() else{return;};
        let initial_missing=crate::account_state(|owned|crate::read_field(&owned.data.extra_rank_status,|s|ui_state::needs_initial_storage_check(s[i])));
        let key=extra_rank_key(me,metric);
        if initial_missing&&storage_key_present(&key){
            slot[i]=None;crate::account_state(|owned|crate::mutate_field(&owned.data.extra_rank_status,|s|s[i]=StorageStatus::ReloadRequired));return;
        }
        if h.account!=me||!h.invalidate_rank(message){return;}
        let status=match storage::set(&key,&h.encode()){
            Ok(())=>StorageStatus::RankCorrectionQueued,
            Err(_) if initial_missing=>{slot[i]=None;StorageStatus::InitialUncertain},
            Err(_)=>StorageStatus::RankError,
        };
        crate::account_state(|owned|crate::mutate_field(&owned.data.extra_rank_status,|s|s[i]=status));
    }));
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
                Some(b)=>(Some(b),if legacy{StorageStatus::LegacyLoaded}else{StorageStatus::BoardLoaded}),
                None=>(None,StorageStatus::BoardInvalid),
            },
            None=>(Some(Board::default()),StorageStatus::BoardMissing),
        };
        crate::public_boards(|owned|crate::mutate_field(&owned.board,|b|b[metric.index()]=board.map(Rc::new)));
        crate::public_boards(|owned|crate::mutate_field(&owned.board_status,|s|s[metric.index()]=status));
    }
}
