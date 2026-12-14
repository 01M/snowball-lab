//! Account-owned observations, models and diagnostic state, independent of host UI.
use std::cell::{Cell,RefCell};
use crate::{catalog,endgame,performance,planner,ui_state};
use crate::archive::Archive;
use crate::core::Tracker;
use crate::economy::{Shop,ModelCache};
use crate::history::{History,Rank};
use crate::journal::Journal;
use crate::ui_state::StorageStatus;

pub(crate) struct AccountData {
    pub(crate) user: Option<u64>,
    pub(crate) update_ignored: Cell<u32>,
    pub(crate) update_uncertain: Cell<u32>,
    pub(crate) update_routed: Cell<u32>,
    pub(crate) owner_verified: Cell<u32>,
    pub(crate) owner_foreign: Cell<u32>,
    pub(crate) owner_unverified: Cell<u32>,
    pub(crate) restored_skipped: Cell<u32>,
    pub(crate) perf_enabled: Cell<bool>,
    pub(crate) perf: RefCell<performance::Report>,
    pub(crate) freshness: Cell<ui_state::Freshness>,
    pub(crate) observation_span: Cell<ui_state::ObservationSpan>,
    pub(crate) tracker: RefCell<Tracker>,
    pub(crate) archive: RefCell<Option<Archive>>,
    pub(crate) journal: RefCell<Option<Journal>>,
    pub(crate) journal_coverage: Cell<endgame::Coverage>,
    pub(crate) journal_status: RefCell<StorageStatus>,
    pub(crate) history: RefCell<Option<History>>,
    pub(crate) history_status: RefCell<StorageStatus>,
    pub(crate) personal: RefCell<[Option<Rank>;3]>,
    pub(crate) extra_rank: RefCell<[Option<History>;2]>,
    pub(crate) extra_rank_status: RefCell<[StorageStatus;2]>,
    pub(crate) shop: RefCell<Option<Shop>>,
    pub(crate) shop_evidence: Cell<catalog::ShopEvidence>,
    pub(crate) model_cache: RefCell<Option<ModelCache>>,
    pub(crate) planner: RefCell<planner::Workspace>,
    pub(crate) shop_status: RefCell<&'static str>,
    pub(crate) save_status: RefCell<StorageStatus>,
}
impl AccountData {
    pub(crate) fn new(user:Option<u64>)->Self{Self{
        user,
        update_ignored: Cell::new(0),
        update_uncertain: Cell::new(0),
        update_routed: Cell::new(0),
        owner_verified: Cell::new(0),
        owner_foreign: Cell::new(0),
        owner_unverified: Cell::new(0),
        restored_skipped: Cell::new(0),
        perf_enabled: Cell::new(false),
        perf: RefCell::new(performance::Report::new()),
        freshness: Cell::new(ui_state::Freshness::default()),
        observation_span: Cell::new(ui_state::ObservationSpan::default()),
        tracker: RefCell::new(Tracker::default()),
        archive: RefCell::new(None),
        journal: RefCell::new(None),
        journal_coverage: Cell::new(endgame::Coverage::new()),
        journal_status: RefCell::new(StorageStatus::NotLoaded),
        history: RefCell::new(None),
        history_status: RefCell::new(StorageStatus::NotLoaded),
        personal: RefCell::new([None,None,None]),
        extra_rank: RefCell::new([None,None]),
        extra_rank_status: RefCell::new([StorageStatus::NotLoaded;2]),
        shop: RefCell::new(None),
        shop_evidence: Cell::new(catalog::ShopEvidence::new()),
        model_cache: RefCell::new(None),
        planner: RefCell::new(planner::Workspace::new()),
        shop_status: RefCell::new("Waiting for shop"),
        save_status: RefCell::new(StorageStatus::NotLoaded),
    }}
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{Outcome,Response,Stats};
    use crate::journal::{Entry,Event};
    #[test]
    fn accepted_event_pipeline_and_account_replacement() {
        let mut a=AccountData::new(Some(42));
        let s=Stats{balls:2,capacity:35,coins:100,hits:0,misses:0,times_hit:0,collected:2,chance:90,cooldown:10,upgrades:[(10,10),(5,5),(10,10),(5,5)]};
        *a.journal.borrow_mut()=Some(Journal::new(42));
        *a.archive.borrow_mut()=Some(Archive::new(42));
        *a.history.borrow_mut()=Some(History::new(42));
        let mut live=ui_state::LiveRefresh::new();live.set_enabled(true);
        let mut epoch=ui_state::ActionEpoch::default();let old=epoch;
        for (id,event,response) in [(1,Event::Snapshot,Response::Stats(s)),(2,Event::Hit,Response::Throw{hit:true,reward:10,left:1})] {
            let t=&mut *a.tracker.borrow_mut();
            let outcome=t.apply(id,id,response.clone());assert!(outcome.accepted());
            let mut fresh=a.freshness.get();fresh.observe(outcome,id*1000);a.freshness.set(fresh);
            let mut span=a.observation_span.get();span.observe(t.segment,outcome,id*1000);a.observation_span.set(span);
            let e=Entry::accepted(t,event,outcome,id,id*1000).unwrap();assert!(a.journal.borrow_mut().as_mut().unwrap().push(e));
            assert!(ui_state::live_observation(outcome,false,false));
            let duplicate=t.apply(id,id,response);assert_eq!(duplicate,Outcome::Duplicate);
            assert!(Entry::accepted(t,event,duplicate,id,id*1000).is_none());
            assert!(!ui_state::live_observation(duplicate,false,false));
        }
        assert_eq!(a.journal.borrow().as_ref().unwrap().cumulative().observations,2);
        assert_eq!(a.tracker.borrow().state.as_ref().unwrap().coins,110);
        assert_eq!(a.freshness.get().accepted,Some(2000));assert_eq!(a.observation_span.get().elapsed(),Some(1000));
        a.perf_enabled.set(true);a.owner_verified.set(2);assert!(live.queue(1));
        epoch.account_changed();live=ui_state::LiveRefresh::new();a=AccountData::new(Some(43));
        assert!(!epoch.accepts(old));assert!(!live.take(1));assert_eq!(a.user,Some(43));
        assert!(a.tracker.borrow().state.is_none());assert!(a.archive.borrow().is_none());assert!(a.journal.borrow().is_none());assert!(a.history.borrow().is_none());
        assert!(a.shop.borrow().is_none());assert!(a.model_cache.borrow().is_none());assert!(!a.planner.borrow().has_snapshot());
        assert_eq!(a.freshness.get(),ui_state::Freshness::default());assert_eq!(a.observation_span.get().elapsed(),None);
        assert!(!a.perf_enabled.get());assert_eq!(a.owner_verified.get(),0);
        assert_eq!([a.update_ignored.get(),a.update_uncertain.get(),a.update_routed.get(),a.owner_foreign.get(),a.owner_unverified.get(),a.restored_skipped.get()],[0;6]);
        assert!(a.personal.borrow().iter().all(Option::is_none));assert!(a.extra_rank.borrow().iter().all(Option::is_none));
        assert_eq!(*a.extra_rank_status.borrow(),[StorageStatus::NotLoaded;2]);
        assert_eq!(*a.journal_status.borrow(),StorageStatus::NotLoaded);assert_eq!(*a.history_status.borrow(),StorageStatus::NotLoaded);assert_eq!(*a.save_status.borrow(),StorageStatus::NotLoaded);
        assert_eq!(*a.shop_status.borrow(),"Waiting for shop");assert!(a.shop_evidence.get().check().is_ok());
        let _=a.journal_coverage.get();let _=a.perf.borrow();
        epoch.account_changed();a=AccountData::new(Some(42));assert!(!epoch.accepts(old));assert!(a.tracker.borrow().state.is_none());
    }
}
