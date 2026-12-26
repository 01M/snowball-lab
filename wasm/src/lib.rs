//! Snowball Bot observer, local history and offline economy.
mod core;
mod account;
mod archive;
mod board;
mod economy;
mod catalog;
mod progression;
mod optimizer;
mod forecast;
mod endgame;
mod planner;
mod history;
mod journal;
mod storage_codec;
mod ui_state;
mod scenario;
mod locale;
mod chart_text;
mod performance;
mod observer;
mod persistence;
use locale::Language;
use ui_state::StorageStatus;
use crate::journal::Journal;
use crate::economy::Timing;
use crate::board::{Board,Metric,Window,utc,PlotSize};
use crate::archive::Archive;
use crate::core::TrackerView;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use exports::sunbird::plugin::ui_handler::Event;
use sunbird::plugin::{
    log::{write, Level},
    types::{Icon, Place},
    ui::{mount, open_page, toast, choose, copy, Align, Button, ButtonStyle, Choice, Component,
         Mounted, Node, Scroll, Select, SelectEntry, Space, TextStyle, Toggle, UiError},
};
use sunbird_sdk::{Slot, Event as GatewayEvent};
use sunbird::plugin::{gateway::{subscribe, Filter, Payload, Subscription},host::now,storage,settings};

// Runtime labels come from Cargo; build.ps1 verifies the SDK literal.
const VERSION:&str=env!("CARGO_PKG_VERSION");
const ICE: u32 = 0x93C5FD;
const GOLD: u32 = 0xE9C678;
const GREEN: u32 = 0x86EFAC;
const VIOLET: u32 = 0xB4B5FF;

#[derive(Clone, Copy, PartialEq, Eq, sunbird_sdk::Tag)]
enum Hook { Header, Root, Static, Overview, Leaderboard, Session, Economy, Diagnostics, Refresh, MessageCreate, MessageUpdate, TimingAMinus, TimingAPlus, TimingBMinus, TimingBPlus, TimingCMinus, TimingCPlus, TimingReset, EconomyShop, EconomyCompare, EconomySimulation, EconomyTiming, EconomyCatalog, BoardHistory, SessionJournal, BoardHits, BoardCoins, BoardPelted, Board15m, Board1h, Board6h, Board24h, BoardAll, QuickActions, ExportJournalJson, ExportJournalCsv, BoardScores, BoardTrends, SessionReview, SessionAnalytics, ShortcutToggle, ShortcutOpen, ChartSizeToggle, JournalNewest, JournalNewer, JournalOlder, JournalOldest, RankNewest, RankNewer, RankOlder, RankOldest, ArchiveNewest, ArchiveNewer, ArchiveOlder, ArchiveOldest, CopyDiagnostics, LanguageEnglish, LanguageRussian, ComposerToggle, ComposerRetry, ShortcutSeven, ShortcutEight, ShortcutNine, ShortcutOpenSeven, ShortcutOpenEight, PreferencesReset, ChartTextToggle, BalanceAll, Balance15m, Balance1h, BalanceCurrent, BoardDetails, SessionDetails, EconomyDetails, DiagnosticStatus, DiagnosticStorage, DiagnosticSettings, JournalFilterAll, JournalFilterThrows, JournalFilterCollects, JournalFilterPurchases, JournalFilterStats, ArchiveFilterAll, ArchiveFilterThrows, ChartCompact, DiagnosticDetails, EconomyPlanner, PlannerHits, PlannerCoins, PlannerMax, PlannerIntervalDown, PlannerIntervalUp, PlannerHorizonDown, PlannerHorizonUp, PlannerReset, PlannerCalculate, PlannerStrategyPane, PlannerForecastPane, PlannerPaybackPane, PlannerFindMax, PlannerForecastCalculate, PlannerPayback0, PlannerPayback1, PlannerPayback2, PlannerPayback3, PlannerPaybackCalculate0, PlannerPaybackCalculate1, PlannerPaybackCalculate2, PlannerPaybackCalculate3, EconomyEndgame, EndgameIntervalDown, EndgameIntervalUp, EndgameHorizonDown, EndgameHorizonUp, EndgameBallsDown, EndgameBallsUp, EndgameEmpty, EndgameFull, EndgameCopyInventory, EndgameReset, PlannerCollectAny, PlannerCollectFull, EndgameCollectAny, EndgameCollectFull, PlannerFrozenMaxCalculate, DiagnosticPerformance, PerfToggle, PerfReset, PerfHour, PerfLong, PerfForecast, PerfPayback, PlannerIntervalSlider, EndgameIntervalSlider, EndgameBallsSlider, ScenarioApply, PlannerHorizonSelect, EndgameHorizonSelect, PlannerGoalSegment, PlannerPolicySegment, EndgamePolicySegment, LanguageRadio, ComposerCheckbox, PerfCheckbox, SessionUtc, SessionLocal, BalanceTimeAxis, BalanceObservationAxis, LiveToggle, LiveRedraw, MainTabs, BoardSectionTabs, SessionSectionTabs, EconomySectionTabs, DiagnosticSectionTabs, BoardMetricTabs, BoardWindowTabs, ChartModeTabs, SessionClockTabs, BalanceScopeTabs, BalanceAxisTabs, JournalFilterTabs, ArchiveFilterTabs, PlannerPaneTabs, PlannerUpgradeTabs }
const TABS: [(Hook, &str); 5] = [
    (Hook::Overview, "Overview"), (Hook::Leaderboard, "Leaderboard"),
    (Hook::Session, "Session"), (Hook::Economy, "Economy"), (Hook::Diagnostics, "Diagnostics"),
];
#[derive(Clone, Copy, PartialEq, Eq)]
enum EconomySection { Shop, Compare, Simulation, Timing, Catalog, Planner, Endgame }
#[derive(Clone,Copy,PartialEq,Eq)]
enum PlannerPane { Strategy, Forecast, Payback }
const ECONOMY_SECTIONS: [(Hook, EconomySection, &str);7] = [
    (Hook::EconomyShop, EconomySection::Shop, "Shop"),
    (Hook::EconomyPlanner, EconomySection::Planner, "Planner"),
    (Hook::EconomyEndgame, EconomySection::Endgame, "Endgame"),
    (Hook::EconomyCatalog, EconomySection::Catalog, "Catalog"),
    (Hook::EconomyCompare, EconomySection::Compare, "Comparison"),
    (Hook::EconomySimulation, EconomySection::Simulation, "Simulation"),
    (Hook::EconomyTiming, EconomySection::Timing, "Timing"),
];
#[derive(Clone,Copy,PartialEq,Eq)]
enum BoardSection { Scores, Trends, History }
#[derive(Clone,Copy,PartialEq,Eq)]
enum SessionSection { Review, Analytics, Journal }
const BOARD_SECTIONS:[(Hook,BoardSection,&str);3]=[
    (Hook::BoardScores,BoardSection::Scores,"Scores"),(Hook::BoardTrends,BoardSection::Trends,"Trends"),
    (Hook::BoardHistory,BoardSection::History,"My rank"),
];
const SESSION_SECTIONS:[(Hook,SessionSection,&str);3]=[
    (Hook::SessionReview,SessionSection::Review,"Segments"),
    (Hook::SessionAnalytics,SessionSection::Analytics,"Analytics"),
    (Hook::SessionJournal,SessionSection::Journal,"Journal"),
];
struct Page {
    _mounted: Mounted,
    _root: Node,
    body_host: Node,
    secondary: Option<Node>,
    body: Node,
    nav: Vec<(Hook, Node)>,
    main_tabs: Option<Node>,
    nav_language: Language,
    screen: Hook,
    account: Option<u64>,
    account_epoch: u64,
    view: ui_state::ViewState,
    scenario: ScenarioDraft,
    scenario_action: Option<Node>,
    overview_live: Option<OverviewLive>,
    root_generation:u32,
    body_generation:u32,
}
// Own all account-local data and view choices together. Inner cells preserve
// the existing short independent borrows; only account switching replaces the owner.
struct AccountState {
    data: account::AccountData,
    trend_chart: Cell<(PlotSize,bool)>,
    balance_chart: Cell<(PlotSize,bool)>,
    balance_scope: Cell<Hook>,
    balance_axis: Cell<journal::BalanceAxis>,
    board_details: Cell<bool>,
    diagnostic_details: Cell<bool>,
    session_details: Cell<bool>,
    session_local_time: Cell<bool>,
    economy_details: Cell<bool>,
    diagnostic_section: Cell<Hook>,
    last_screen: Cell<ui_state::NavigationMemory<Hook>>,
    journal_page: Cell<usize>,
    rank_page: Cell<usize>,
    archive_page: Cell<usize>,
    journal_filter: Cell<journal::EventFilter>,
    archive_throws: Cell<bool>,
    session_section: RefCell<SessionSection>,
    board_section: RefCell<BoardSection>,
    board_metric: RefCell<Metric>,
    board_window: RefCell<Window>,
    economy_section: RefCell<EconomySection>,
    timing: RefCell<Timing>,
    planner_settings: Cell<planner::Settings>,
    planner_objective: Cell<optimizer::Objective>,
    planner_pane: Cell<PlannerPane>,
    planner_payback: Cell<usize>,
    endgame_settings: Cell<endgame::Settings>,
}
impl AccountState{
    fn new(user:Option<u64>)->Self{Self{
        data: account::AccountData::new(user),
        trend_chart: Cell::new((PlotSize::Wide,false)),
        balance_chart: Cell::new((PlotSize::Wide,true)),
        balance_scope: Cell::new(Hook::BalanceAll),
        balance_axis: Cell::new(journal::BalanceAxis::Observations),
        board_details: Cell::new(false),
        diagnostic_details: Cell::new(false),
        session_details: Cell::new(false),
        session_local_time: Cell::new(false),
        economy_details: Cell::new(false),
        diagnostic_section: Cell::new(Hook::DiagnosticStatus),
        last_screen: Cell::new(ui_state::NavigationMemory::new(Hook::Overview)),
        journal_page: Cell::new(0),
        rank_page: Cell::new(0),
        archive_page: Cell::new(0),
        journal_filter: Cell::new(journal::EventFilter::All),
        archive_throws: Cell::new(false),
        session_section: RefCell::new(SessionSection::Review),
        board_section: RefCell::new(BoardSection::Scores),
        board_metric: RefCell::new(Metric::Hits),
        board_window: RefCell::new(Window::H1),
        economy_section: RefCell::new(EconomySection::Shop),
        timing: RefCell::new(Timing::DEFAULT),
        planner_settings: Cell::new(planner::Settings::DEFAULT),
        planner_objective: Cell::new(optimizer::Objective::Hits),
        planner_pane: Cell::new(PlannerPane::Strategy),
        planner_payback: Cell::new(0),
        endgame_settings: Cell::new(endgame::Settings::DEFAULT),
    }}
}

// Public history survives an account switch; private ranks do not.
struct PublicBoards {
    board: RefCell<[Option<Rc<Board>>;3]>,
    board_status: RefCell<[StorageStatus;3]>,
    board_rejected: RefCell<u32>,
}
impl PublicBoards{
    fn new()->Self{Self{
        board: RefCell::new([None,None,None]),
        board_status: RefCell::new([StorageStatus::Unloaded;3]),
        board_rejected: RefCell::new(0),
    }}
}

struct PreferenceState {
    values:Cell<ui_state::Preferences>,
    load:Cell<ui_state::PreferenceLoad>,
    status:Cell<&'static str>,
}
fn preferences()->ui_state::Preferences{PREFS.with(|p|p.values.get())}
fn account_state<R>(f:impl FnOnce(&AccountState)->R)->R{ACCOUNT_STATE.with_borrow(f)}
fn public_boards<R>(f:impl FnOnce(&PublicBoards)->R)->R{PUBLIC_BOARDS.with(f)}
fn read_field<T,R>(field:&RefCell<T>,f:impl FnOnce(&T)->R)->R{f(&field.borrow())}
fn mutate_field<T,R>(field:&RefCell<T>,f:impl FnOnce(&mut T)->R)->R{f(&mut field.borrow_mut())}
thread_local! {
    static ACCOUNT_STATE: RefCell<AccountState> = RefCell::new(AccountState::new(None));
    static PUBLIC_BOARDS: PublicBoards = PublicBoards::new();
    static UI_GENERATION: Cell<u32> = const { Cell::new(0) };
    static BUILD_GENERATION: Cell<u32> = const { Cell::new(0) };
    static HEADER: RefCell<Option<(Node, Mounted)>> = const { RefCell::new(None) };
    static QUICK_ENTRY: RefCell<Option<(Node, Mounted)>> = const { RefCell::new(None) };
    static PREFS: PreferenceState = const { PreferenceState{
        values:Cell::new(ui_state::Preferences::DEFAULT),
        load:Cell::new(ui_state::PreferenceLoad::Missing),
        status:Cell::new("Preferences not loaded"),
    } };
    static QUICK_OPEN: Cell<bool> = const { Cell::new(false) };
    static UI_ERRORS: Cell<u32> = const { Cell::new(0) };
    // Independent in-memory chart choices: (size, text renderer).
    // Trends prioritizes compact visual presentation; Balance defaults to
    // the registry-independent text renderer. Both offer a manual fallback.
    // Index, not a stored segment ID: resolve Current at render time.
    static QUICK_STATUS: RefCell<&'static str> = const { RefCell::new("Not registered") };
    static SHORTCUT_ENABLED: Cell<bool> = const { Cell::new(false) };
    static SHORTCUT_STATUS: RefCell<&'static str> = const { RefCell::new("Off (not registered)") };
    static SHORTCUT_PRESSES: Cell<u32> = const { Cell::new(0) };
    static PAGE: RefCell<Option<Page>> = const { RefCell::new(None) };
    static LIVE_REFRESH: Cell<ui_state::LiveRefresh> = const { Cell::new(ui_state::LiveRefresh::new()) };
    // Counts only in-scope bot updates or updates to a known personal response.
    static ACTION_EPOCH: Cell<ui_state::ActionEpoch> = Cell::new(ui_state::ActionEpoch::default());
    static SUBS: RefCell<Vec<Subscription>> = const { RefCell::new(Vec::new()) };
}
fn russian()->bool{preferences().language==Language::Russian}
fn tr(value:&str)->&str{locale::text(preferences().language,value)}
fn display_span(ms:u64)->String{locale::duration(preferences().language,ms)}
fn decimal_ui(value:String)->String{locale::decimal(preferences().language,value)}
fn grouped(value:u128)->String{locale::grouped(preferences().language,value)}
fn signed_ui(value:i64)->String{locale::signed_integer(preferences().language,value)}
fn display_effect(i:usize,v:u32)->String{locale::effect(preferences().language,i,v)}
fn effect_change(i:usize,from:u32,to:u32)->String{locale::effect_change(preferences().language,i,from,to)}
macro_rules! lf {
    ($en:literal,$ru:literal $(,$arg:expr)* $(,)?) => {
        if russian(){format!($ru $(,$arg)*)}else{format!($en $(,$arg)*)}
    };
}
fn notify(value:&str){toast(tr(value));}
mod ui;
use ui::components::{node, stack, compact_column, row, text, divider, button, choice_group, grid};
use ui::economy::{economy_view, endgame_press, planner_press, scenario_apply, scenario_input, ScenarioDraft};
use ui::diagnostics::{DIAGNOSTIC_SECTIONS, copy_diagnostics, diagnostics_view, performance_press, performance_checked};
use ui::overview::{OverviewLive, overview_metrics, overview_receipt, overview_view};
use observer::observe;
use persistence::{load_board, sync_account};
use ui::leaderboard::board_view;
use ui::session::{archive_view, export_journal, journal_summary_view, journal_view, session_review, session_time, session_time_controls};
const METRIC_TABS:[(Hook,Metric);3]=[(Hook::BoardHits,Metric::Hits),(Hook::BoardCoins,Metric::Coins),(Hook::BoardPelted,Metric::Pelted)];
const WINDOW_TABS:[(Hook,Window);5]=[(Hook::Board15m,Window::ALL[0]),(Hook::Board1h,Window::ALL[1]),(Hook::Board6h,Window::ALL[2]),(Hook::Board24h,Window::ALL[3]),(Hook::BoardAll,Window::ALL[4])];
#[derive(Clone,Copy,PartialEq,Eq)]
enum HistoryKind{Journal,Rank,Archive}
impl HistoryKind{
    fn page(self)->usize{match self{Self::Journal=>account_state(|owned|owned.journal_page.get()),Self::Rank=>account_state(|owned|owned.rank_page.get()),Self::Archive=>account_state(|owned|owned.archive_page.get())}}
    fn set(self,index:usize){match self{Self::Journal=>account_state(|owned|owned.journal_page.set(index)),Self::Rank=>account_state(|owned|owned.rank_page.set(index)),Self::Archive=>account_state(|owned|owned.archive_page.set(index))}}
    fn hooks(self)->[Hook;4]{match self{
        Self::Journal=>[Hook::JournalNewest,Hook::JournalNewer,Hook::JournalOlder,Hook::JournalOldest],
        Self::Rank=>[Hook::RankNewest,Hook::RankNewer,Hook::RankOlder,Hook::RankOldest],
        Self::Archive=>[Hook::ArchiveNewest,Hook::ArchiveNewer,Hook::ArchiveOlder,Hook::ArchiveOldest],
    }}
    fn slice(self,total:usize)->ui_state::HistoryPage{
        let p=ui_state::HistoryPage::new(total,self.page());self.set(p.index);p
    }
}
fn history_controls(root:&Node,kind:HistoryKind,p:ui_state::HistoryPage)->Result<(),String>{
    if p.pages<=1{return Ok(());}
    let controls=row()?;
    let n=|v:usize|grouped(v as u128);
    text(&controls,&lf!("Page {} / {} · {}–{} of {}","Стр. {} / {} · {}–{} из {}",n(p.index+1),n(p.pages),n(p.start+1),n(p.end),n(p.total)),TextStyle::Label,Some(ICE))?;
    use ui_state::PageMove;
    for ((tag,label),direction) in kind.hooks().into_iter().zip(["Newest","Newer","Older","Oldest"])
        .zip([PageMove::Newest,PageMove::Newer,PageMove::Older,PageMove::Oldest]){
        if p.show_move(direction){controls.insert(&node(tag,button(label,false))?,None);}
    }
    root.insert(&controls,None);
    Ok(())
}
const JOURNAL_FILTERS:[(Hook,journal::EventFilter,&str);5]=[
    (Hook::JournalFilterAll,journal::EventFilter::All,"All"),
    (Hook::JournalFilterThrows,journal::EventFilter::Throws,"Throws"),
    (Hook::JournalFilterCollects,journal::EventFilter::Collects,"Collects"),
    (Hook::JournalFilterPurchases,journal::EventFilter::Purchases,"Purchases"),
    (Hook::JournalFilterStats,journal::EventFilter::Stats,"Stats"),
];
fn journal_count(j:&Journal)->usize{let f=account_state(|owned|owned.journal_filter.get());j.entries.iter().filter(|r|f.matches(r.event)).count()}
fn archive_count(a:&Archive)->usize{let only=account_state(|owned|owned.archive_throws.get());a.records.iter().filter(|r|!only||r.has_throws()).count()}
fn rank_count(metric:Metric)->usize{
    if metric==Metric::Hits{account_state(|owned|read_field(&owned.data.history,|h|h.as_ref().map_or(0,|h|h.ranks.len())))}
    else{account_state(|owned|read_field(&owned.data.extra_rank,|h|h[metric.index()-1].as_ref().map_or(0,|h|h.ranks.len())))}
}
fn move_history(tag:Hook)->Result<(),String>{
    // Do not apply a queued body action to a different account.
    let previous=account_state(|owned|owned.data.user);
    let account=sync_account();
    let screen=PAGE.with_borrow(|p|p.as_ref().map(|p|p.screen));
    if account!=previous{return if let Some(screen)=screen{update(screen)}else{Ok(())};}
    if account.is_none(){return Ok(());}
    let kind=match screen{
        Some(Hook::Leaderboard) if account_state(|owned|read_field(&owned.board_section,|s|*s==BoardSection::History))=>HistoryKind::Rank,
        Some(Hook::Session) if account_state(|owned|read_field(&owned.session_section,|s|*s==SessionSection::Journal))=>HistoryKind::Journal,
        Some(Hook::Session) if account_state(|owned|read_field(&owned.session_section,|s|*s==SessionSection::Review))=>HistoryKind::Archive,
        _=>return Ok(()),
    };
    let Some(i)=kind.hooks().iter().position(|&h|h==tag)else{return Ok(());};
    let total=match kind{
        HistoryKind::Journal=>account_state(|owned|read_field(&owned.data.journal,|j|j.as_ref().map_or(0,journal_count))),
        HistoryKind::Rank=>rank_count(account_state(|owned|read_field(&owned.board_metric,|m|*m))),
        HistoryKind::Archive=>account_state(|owned|read_field(&owned.data.archive,|a|a.as_ref().map_or(0,archive_count))),
    };
    let current=kind.slice(total);
    let p=current.moved([ui_state::PageMove::Newest,ui_state::PageMove::Newer,ui_state::PageMove::Older,ui_state::PageMove::Oldest][i]);
    if p.index==current.index{return Ok(());}
    kind.set(p.index);
    update(screen.expect("active history"))
}
fn receipt_label(time:u64,clock:u64)->String{
    match clock.checked_sub(time){
        Some(age)=>lf!("{} · {} ago","{} · {} назад",utc(time),display_span(age)),
        None=>lf!("{} · receipt ahead of local clock","{} · получение позже местных часов",utc(time)),
    }
}
fn planner_context(t:&TrackerView)->Result<planner::Context,planner::ContextError>{
    let account=account_state(|owned|owned.data.user).ok_or(planner::ContextError::NoAccount)?;
    let scope=planner::Scope{account,epoch:ACTION_EPOCH.get().account};
    account_state(|owned|read_field(&owned.data.shop,|q|account_state(|owned|read_field(&owned.data.history,|h|{
        let quotes=h.as_ref().filter(|h|h.account==account).map(|h|h.quotes.as_slice()).unwrap_or(&[]);
        let saved_available=h.as_ref().is_some_and(|h|h.account==account)&&
            ui_state::storage_count_known(account_state(|owned|read_field(&owned.data.history_status,|s|*s)));
        planner::Context::from_evidence(scope,t,q.as_ref(),quotes,account_state(|owned|owned.planner_settings.get()),
            account_state(|owned|owned.data.shop_evidence.get()),saved_available)
    }))))
}
// No implicit heavy Planner calculation on gateway events. Discard invalid
// evidence even with the panel closed; retain valid same-account snapshots.
fn perf_begin()->Option<(u64,u64)>{
    account_state(|owned|owned.data.perf_enabled.get()).then(||(now(),ACTION_EPOCH.get().account))
}
fn perf_end(ticket:Option<(u64,u64)>,metric:performance::Metric,ok:bool,actions:u64){
    if let Some((start,epoch))=ticket{
        if account_state(|owned|owned.data.perf_enabled.get())&&epoch==ACTION_EPOCH.get().account{
            let end=now();
            account_state(|owned|mutate_field(&owned.data.perf,|r|r.record(metric,start,end,ok,actions)));
        }
    }
}
fn perf_task(ticket:Option<(u64,u64)>,task:planner::Task,result:&Result<planner::RunStatus,planner::RequestError>,frozen:bool){
    use performance::Metric;
    let reused=matches!(result,Ok(planner::RunStatus::Reused));
    let metric=if frozen{if reused{Metric::FrozenCache}else{Metric::Frozen}}
        else{Metric::task(task,reused)};
    let actions=match result{Ok(planner::RunStatus::Computed{actions})=>*actions,_=>0};
    perf_end(ticket,metric,result.is_ok(),actions);
}
fn planner_observe(){
    if !account_state(|owned|read_field(&owned.data.planner,|w|w.has_snapshot())){return;}
    let ticket=perf_begin();
    let c=account_state(|owned|read_field(&owned.data.tracker,|t|planner_context(&t.view()))).ok();
    account_state(|owned|mutate_field(&owned.data.planner,|w|w.observe(c.as_ref())));
    // A revalidation that clears invalid evidence still completed its work.
    perf_end(ticket,performance::Metric::Revalidate,true,0);
}
// Each native selection is restricted to the same actions as its button fallback.
fn selection_members(group:Hook)->Option<&'static [Hook]>{
    use Hook::*;
    Some(match group{
        BoardSectionTabs=>&[BoardScores,BoardTrends,BoardHistory],
        SessionSectionTabs=>&[SessionReview,SessionAnalytics,SessionJournal],
        EconomySectionTabs=>&[EconomyShop,EconomyPlanner,EconomyEndgame,EconomyCatalog,EconomyCompare,EconomySimulation,EconomyTiming],
        DiagnosticSectionTabs=>&[DiagnosticStatus,DiagnosticStorage,DiagnosticPerformance,DiagnosticSettings],
        BoardMetricTabs=>&[BoardHits,BoardCoins,BoardPelted],
        BoardWindowTabs=>&[Board15m,Board1h,Board6h,Board24h,BoardAll],
        ChartModeTabs=>&[ChartSizeToggle,ChartCompact,ChartTextToggle],
        SessionClockTabs=>&[SessionUtc,SessionLocal],
        BalanceScopeTabs=>&[Balance15m,Balance1h,BalanceAll,BalanceCurrent],
        BalanceAxisTabs=>&[BalanceTimeAxis,BalanceObservationAxis],
        JournalFilterTabs=>&[JournalFilterAll,JournalFilterThrows,JournalFilterCollects,JournalFilterPurchases,JournalFilterStats],
        ArchiveFilterTabs=>&[ArchiveFilterAll,ArchiveFilterThrows],
        PlannerPaneTabs=>&[PlannerStrategyPane,PlannerForecastPane,PlannerPaybackPane],
        PlannerUpgradeTabs=>&[PlannerPayback0,PlannerPayback1,PlannerPayback2,PlannerPayback3],
        PlannerGoalSegment=>&[PlannerHits,PlannerCoins,PlannerMax],
        PlannerPolicySegment=>&[PlannerCollectAny,PlannerCollectFull],
        EndgamePolicySegment=>&[EndgameCollectAny,EndgameCollectFull],
        _=>return None,
    })
}
fn selection_event(group:Hook,event:Event)->Option<(Hook,Event)>{
    let Some(members)=selection_members(group) else{return Some((group,event));};
    let Event::Input(raw)=event else{return None;};
    let id=raw.parse::<u32>().ok()?;
    if raw!=id.to_string(){return None;}
    let selected=Hook::try_from(id).ok()?;
    members.contains(&selected).then_some((selected,Event::Press))
}
fn secondary_navigation(screen:Hook)->Result<Option<Node>,String>{
    let (group,items):(Hook,Vec<(Hook,&str,bool)>)=match screen{
        Hook::Leaderboard=>{
            let section=account_state(|owned|read_field(&owned.board_section,|s|*s));
            (Hook::BoardSectionTabs,BOARD_SECTIONS.into_iter().map(|(tag,s,label)|(tag,label,s==section)).collect())
        },
        Hook::Session=>{
            let section=account_state(|owned|read_field(&owned.session_section,|s|*s));
            (Hook::SessionSectionTabs,SESSION_SECTIONS.into_iter().map(|(tag,s,label)|(tag,label,s==section)).collect())
        },
        Hook::Economy=>{
            let section=account_state(|owned|read_field(&owned.economy_section,|s|*s));
            (Hook::EconomySectionTabs,ECONOMY_SECTIONS.into_iter().map(|(tag,s,label)|(tag,label,s==section)).collect())
        },
        Hook::Diagnostics=>{
            let section=account_state(|owned|owned.diagnostic_section.get());
            (Hook::DiagnosticSectionTabs,DIAGNOSTIC_SECTIONS.into_iter().map(|(tag,label)|(tag,label,tag==section)).collect())
        },
        _=>return Ok(None),
    };
    // Separate the secondary navigation from the primary tabs and body.
    // Native segmented geometry is host-owned; keep labels short and single-line.
    let nav=node(Hook::Static,Component::Column(stack(Space::Sm,Align::Stretch,false)))?;
    let tabs=row()?;
    choice_group(&tabs,group,&items)?;
    nav.insert(&tabs,None);
    divider(&nav)?;
    Ok(Some(nav))
}
// Compact, independent choices. No period selector for personal rank history.
fn leaderboard_filters(root:&Node)->Result<(),String>{
    let controls=node(Hook::Static,Component::Row(stack(Space::Lg,Align::Center,true)))?;
    let metric_group=row()?;
    let metric=account_state(|owned|read_field(&owned.board_metric,|m|*m));
    text(&metric_group,"Metric",TextStyle::Label,None)?;
    let metrics=METRIC_TABS.map(|(tag,m)|(tag,m.label(),m==metric));
    choice_group(&metric_group,Hook::BoardMetricTabs,&metrics)?;
    controls.insert(&metric_group,None);
    if account_state(|owned|read_field(&owned.board_section,|s|*s!=BoardSection::History)){
        let period_group=row()?;
        text(&period_group,"Period",TextStyle::Label,None)?;
        let window=account_state(|owned|read_field(&owned.board_window,|w|*w));
        let windows=WINDOW_TABS.map(|(tag,w)|(tag,w.label(),w==window));
        choice_group(&period_group,Hook::BoardWindowTabs,&windows)?;
        controls.insert(&period_group,None);
    }
    root.insert(&controls,None);
    Ok(())
}
// Methodology and exports are actions, not destinations. Append them to
// the content even on empty/unavailable views so they remain reachable.
fn content_actions(root:&Node,screen:Hook)->Result<(),String>{
    let details=match screen{
        Hook::Leaderboard if account_state(|owned|read_field(&owned.board_section,|s|*s!=BoardSection::History))=>Some((Hook::BoardDetails,account_state(|owned|owned.board_details.get()))),
        Hook::Session if account_state(|owned|read_field(&owned.session_section,|s|*s!=SessionSection::Journal))=>Some((Hook::SessionDetails,account_state(|owned|owned.session_details.get()))),
        Hook::Economy=>Some((Hook::EconomyDetails,account_state(|owned|owned.economy_details.get()))),
        _=>None,
    };
    if let Some((tag,expanded))=details{
        let actions=row()?;
        actions.insert(&node(tag,button(if expanded{"Hide methodology"}else{"Show methodology"},false))?,None);
        divider(root)?;
        root.insert(&actions,None);
    }
    Ok(())
}
fn content(screen: Hook,scenario:&mut ScenarioDraft,overview_live:&mut Option<OverviewLive>) -> Result<Node,String>{
    let t=account_state(|owned|read_field(&owned.data.tracker,|t|t.view()));
    let root=if screen==Hook::Overview{node(Hook::Static,Component::Column(stack(Space::Sm,Align::Start,false)))?}else{compact_column()?};
    let save_status=account_state(|owned|read_field(&owned.data.save_status,|s|*s));
    // The modal title carries the version; all screens start with their
    // own navigation/content, not a duplicate build label.
    if screen==Hook::Diagnostics{
        diagnostics_view(&root,&t)?;
        return Ok(root);
    }
    if screen==Hook::Leaderboard{leaderboard_filters(&root)?;board_view(&root)?;return Ok(root);}
    if screen==Hook::Economy{
        economy_view(&root,&t,scenario)?;
        return Ok(root);
    }
    if screen==Hook::Session{
        session_time_controls(&root)?;
        let section=account_state(|owned|read_field(&owned.session_section,|v|*v));

        if section==SessionSection::Journal{
            journal_view(&root)?;return Ok(root);
        }
        if section==SessionSection::Analytics{journal_summary_view(&root)?;return Ok(root);}
    }
    let archive=if screen==Hook::Session||t.state.is_none(){account_state(|owned|read_field(&owned.data.archive,Clone::clone))}else{None};
    let Some(s)=t.state.as_ref() else{
        if let Some(r)=archive.as_ref().and_then(Archive::last){
            text(&root,"HISTORICAL · Not current · Fresh /stats required",TextStyle::Heading,Some(GOLD))?;
            if screen==Hook::Overview{
                overview_metrics(&root,&r.stats)?;
            }else{
                let coins=r.stats.coins.to_string();let balls=format!("{} / {}",r.stats.balls,r.stats.capacity);
                let hits=r.stats.hits.to_string();let misses=r.stats.misses.to_string();
                grid(&root,&[("BALANCE",&coins,GOLD),("INVENTORY",&balls,ICE),("TOTAL HITS",&hits,GREEN),("TOTAL MISSES",&misses,VIOLET)])?;
            }
            let receipt=if screen==Hook::Session{
                match now().checked_sub(r.time){
                    Some(age)=>lf!("{} · {} ago","{} · {} назад",session_time(r.time,false),display_span(age)),
                    None=>lf!("{} · receipt ahead of local clock","{} · получение позже местных часов",session_time(r.time,false)),
                }
            }else{receipt_label(r.time,now())};
            text(&root,&lf!("Saved: {} · Segment: {} hits / {} misses · {} coins earned","Сохранено: {} · сегмент: {} попад. / {} пром. · заработано {} монет",receipt,grouped(u128::from(r.hits)),grouped(u128::from(r.misses)),grouped(u128::from(r.earned))),TextStyle::Body,None)?;
            text(&root,"Historical segment is not resumed or added to the current session.",TextStyle::Muted,None)?;
            divider(&root)?;
        }
        let has_account=account_state(|owned|owned.data.user.is_some());
        if has_account{text(&root,"Waiting for a fresh self /stats",TextStyle::Heading,Some(ICE))?;}
        else{text(&root,"Waiting for account",TextStyle::Heading,Some(GOLD))?;}
        if has_account{
            text(&root,if LIVE_REFRESH.get().enabled()&&live_scope(screen){"Run /stats with no target. Live updates show accepted observations."}else{"Run /stats with no target, then press Refresh."},TextStyle::Body,None)?;
            if screen==Hook::Overview{
                text(&root,"No bot response? Open Session → Analytics or Journal to review saved events.",TextStyle::Muted,None)?;
            }
        }
        if let Some(reason)=t.stale{text(&root,reason,TextStyle::Body,Some(GOLD))?;}
        if screen==Hook::Session{archive_view(&root,archive.as_ref(),save_status)?;}
        if screen==Hook::Overview{divider(&root)?;live_control(&root,screen)?;}
        return Ok(root);
    };
    let receipt=if t.stale.is_some(){
        text(&root,"STALE · Last accepted snapshot; run /stats again",TextStyle::Heading,Some(GOLD))?;None
    }else{Some(overview_receipt(&root)?) };
    if let Some(reason)=t.stale{text(&root,reason,TextStyle::Body,None)?;}
    match screen {
        Hook::Overview=>{
            *overview_live=overview_view(&root,&t,s,receipt)?;
            // Mana Switch is a settings row, not a compact inline element.
            // Keep it a direct column child below the uninterrupted dashboard.
            live_control(&root,screen)?;
        },
        Hook::Session=>session_review(&root,&t,s,archive.as_ref(),save_status)?,
        _=>{}
    }
    if screen==Hook::Session&&account_state(|owned|owned.session_details.get()){
        divider(&root)?;text(&root,save_status.label(),TextStyle::Muted,None)?;
    }
    Ok(root)
}
fn remember_screen(screen:Hook){
    let mut n=account_state(|owned|owned.last_screen.get());n.commit(screen);account_state(|owned|owned.last_screen.set(n));
}
fn show() -> Result<(), String> {show_at(None)}
// Keep fixed Hook IDs for long-lived routes and use a non-reused generation
// for a page root and its scenario body. SDK tags are raw u32 values.
fn next_ui_generation()->Result<u32,String>{
    let next=UI_GENERATION.get().checked_add(1).filter(|n|*n<=0x00ff_ffff)
        .ok_or_else(||"UI generation exhausted; reload plugin".to_owned())?;
    UI_GENERATION.set(next);Ok(next)
}
fn scoped_tag(generation:u32,hook:Hook)->Result<u32,String>{
    let id=u32::from(hook);
    if generation==0||generation>0x00ff_ffff||id>255{return Err("Invalid scoped UI tag".to_owned());}
    Ok((generation<<8)|id)
}
fn body_tag(tag:Hook)->Result<u32,String>{
    let generation=BUILD_GENERATION.get();
    if generation==0||tag==Hook::Static{Ok(tag.into())}else{scoped_tag(generation,tag)}
}
fn main_tab_selection(screen:Hook)->Select{
    Select{
        entries:TABS.iter().enumerate().map(|(i,(_,label))|SelectEntry{
            value:i.to_string(),label:locale::segment_label(preferences().language,label).to_owned(),
        }).collect(),
        selected:TABS.iter().position(|(tag,_)|*tag==screen).map(|i|i.to_string()),
    }
}
fn show_at(explicit:Option<Hook>) -> Result<(), String> {
    PAGE.set(None);
    LIVE_REFRESH.set(ui_state::LiveRefresh::new());
    sync_account();
    let screen=account_state(|owned|owned.last_screen.get()).resolve(explicit);
    let root_generation=next_ui_generation()?;
    let root=Node::create(scoped_tag(root_generation,Hook::Root)?,&Component::Column(stack(Space::Md,Align::Stretch,false)))
        .map_err(|e|e.name().to_owned())?;
    // Segmented takes intrinsic width on Phoenix. Refresh is its sibling;
    // wrapping permits narrower hosts to put Refresh on the next line.
    let tabs=node(Hook::Static,Component::Row(stack(Space::Md,Align::Center,true)))?;
    let main_tabs=match Node::create_segmented(scoped_tag(root_generation,Hook::MainTabs)?,&main_tab_selection(screen)){
        Ok(control)=>{tabs.insert(&control,None);Some(control)},
        Err(UiError::NotFoundInThisBuild|UiError::NotOnThisPlatform)=>None,
        Err(e)=>return Err(e.name().to_owned()),
    };
    let mut nav=Vec::new();
    if main_tabs.is_none(){
        for (tag,label) in TABS{
            let n=Node::create(scoped_tag(root_generation,tag)?,&button(label,tag==screen)).map_err(|e|e.name().to_owned())?;
            tabs.insert(&n,None);
            nav.push((tag,n));
        }
    }
    let refresh=Node::create(scoped_tag(root_generation,Hook::Refresh)?,&button("Refresh",false)).map_err(|e|e.name().to_owned())?;
    tabs.insert(&refresh,None);nav.push((Hook::Refresh,refresh));
    root.insert(&tabs,None);
    // Keep navigation outside the independently scrollable screen content.
    // The host exposes no viewport query: a very short window may still scroll
    // the outer modal. Use a fixed, conservative body height.
    let body_host=node(Hook::Static,Component::Scroll(Scroll{max_height:Some(520),columns:1}))?;
    let (body,secondary,scenario,scenario_action,body_generation,overview_live)=build_screen(screen,None)?;
    if let Some(nav)=&secondary{root.insert(nav,None);}
    body_host.insert(&body,None);
    root.insert(&body_host,None);
    if let Some(action)=&scenario_action{root.insert(action,None);}
    let mounted = open_page(concat!("Snowball Lab · ",env!("CARGO_PKG_VERSION")), &root).map_err(|e| e.name().to_owned())?;
    PAGE.set(Some(Page { _mounted: mounted, _root:root, body_host, secondary, body, nav, main_tabs, nav_language:preferences().language, screen, account:account_state(|owned|owned.data.user), account_epoch:ACTION_EPOCH.get().account, view:ui_state::ViewState::default(), scenario, scenario_action, overview_live, root_generation, body_generation }));
    remember_screen(screen);
    Ok(())
}
fn build_screen(screen:Hook,previous:Option<(Option<u64>,u64,scenario::Values)>)->Result<(Node,Option<Node>,ScenarioDraft,Option<Node>,u32,Option<OverviewLive>),String>{
    // Account synchronization must precede draft retention and applied values.
    let account=sync_account();
    let epoch=ACTION_EPOCH.get().account;
    let ticket=if screen==Hook::Economy{perf_begin()}else{None};
    let applied=if screen==Hook::Economy{match account_state(|owned|read_field(&owned.economy_section,|s|*s)){
        EconomySection::Planner=>Some(scenario::Values::Planner(account_state(|owned|owned.planner_settings.get()),account_state(|owned|owned.planner_objective.get()))),
        EconomySection::Endgame=>Some(scenario::Values::Endgame(account_state(|owned|owned.endgame_settings.get()))),
        _=>None,
    }}else{None};
    let mut scenario=match applied{
        Some(applied)=>ScenarioDraft::new(applied,scenario::retain(applied,previous,account,epoch),next_ui_generation()?),
        None=>ScenarioDraft::default(),
    };
    let body_generation=next_ui_generation()?;
    let previous_generation=BUILD_GENERATION.replace(body_generation);
    let mut overview_live=None;
    let result=content(screen,&mut scenario,&mut overview_live).and_then(|body|{
        content_actions(&body,screen)?;
        let action=scenario.primary()?;
        Ok((body,secondary_navigation(screen)?,scenario,action,body_generation,overview_live))
    });
    BUILD_GENERATION.set(previous_generation);
    perf_end(ticket,performance::Metric::EconomyTree,result.is_ok(),0);
    result
}
fn update(screen: Hook) -> Result<(), String> {
    // Any explicit redraw/navigation supersedes a queued live redraw.
    let mut live=LIVE_REFRESH.get();live.invalidate();LIVE_REFRESH.set(live);
    PAGE.with_borrow_mut(|page| {
        let Some(p) = page.as_mut() else { return Ok(()); };
        let previous=if p.screen==Hook::Economy&&p.view.body_valid(){
            p.scenario.selected().map(|v|(p.account,p.account_epoch,v))
        }else{None};
        let next=match build_screen(screen,previous){
            Ok(next)=>next,
            Err(e)=>{
                // Subview preferences or account may already have changed.
                // Detach the obsolete body and block its queued actions until recovery.
                p.body_host.remove(&p.body);
                if let Some(action)=p.scenario_action.take(){p._root.remove(&action);}
                if let Some(nav)=p.secondary.take(){p._root.remove(&nav);}
                p.view.body_failed();
                p.view.nav_finished(false);
                p.scenario=ScenarioDraft::default();
                p.overview_live=None;
                return Err(e);
            }
        };
        let (body,secondary,scenario,scenario_action,body_generation,overview_live)=next;
        p.body_generation=body_generation;
        p.body_host.remove(&p.body);
        if let Some(action)=p.scenario_action.take(){p._root.remove(&action);}
        if let Some(nav)=p.secondary.take(){p._root.remove(&nav);}
        if let Some(nav)=&secondary{p._root.insert(nav,Some(&p.body_host));}
        p.secondary=secondary;
        p.body_host.insert(&body, None);
        p.body = body;
        p.scenario=scenario;
        p.overview_live=overview_live;
        if let Some(action)=&scenario_action{p._root.insert(action,None);}
        p.scenario_action=scenario_action;
        let previous=p.screen;
        p.screen = screen;
        p.account=account_state(|owned|owned.data.user);
        p.account_epoch=ACTION_EPOCH.get().account;
        remember_screen(screen);
        p.view.body_ready();
        let mut failure=None;
        let language=preferences().language;
        let relabel=p.nav_language!=language;
        if let Some(tabs)=&p.main_tabs{
            if p.view.update_nav(previous,previous,screen)||relabel{
                if let Err(e)=tabs.update_segmented(&main_tab_selection(screen)){
                    failure=Some(e.name().to_owned());
                }
            }
        }
        for (tag, n) in &p.nav {
            if !relabel&&!p.view.update_nav(*tag,previous,screen){continue;}
            let label = if *tag==Hook::Refresh{"Refresh"}else{TABS.iter().find(|(t, _)| t == tag).map(|(_, l)| *l).unwrap_or("")};
            if let Err(e)=n.update(&button(label,*tag==screen)){
                failure=Some(e.name().to_owned());
            }
        }
        if failure.is_none(){p.nav_language=language;}
        p.view.nav_finished(failure.is_none());
        if let Some(e)=failure{Err(e)}else{Ok(())}
    })
}
// Opt-in for the lifetime of an open panel, never persisted. Keep historical
// pagination, graphs, diagnostics and scenario editors manual.
fn live_scope(screen:Hook)->bool{
    screen==Hook::Overview||(screen==Hook::Session
        &&account_state(|owned|read_field(&owned.session_section,|s|*s==SessionSection::Review))&&account_state(|owned|owned.archive_page.get())==0)
}
// Render a native switch as a direct child of the vertical content column.
// A wrapping horizontal parent caused overlap in dev.35 on Phoenix.
// Do not turn an unavailable switch back into a large action button.
fn live_control(parent:&Node,screen:Hook)->Result<(),String>{
    let enabled=LIVE_REFRESH.get().enabled();
    let label=if enabled&&!live_scope(screen){"Live updates · paused"}else{"Live updates"};
    match Node::create(body_tag(Hook::LiveToggle)?,&Component::Toggle(Toggle{label:tr(label).to_owned(),on:enabled})){
        Ok(control)=>{parent.insert(&control,None);Ok(())},
        Err(UiError::NotFoundInThisBuild|UiError::NotOnThisPlatform)=>{
            LIVE_REFRESH.set(ui_state::LiveRefresh::new());
            text(parent,"Live updates unavailable",TextStyle::Muted,None)
        },
        Err(e)=>Err(e.name().to_owned()),
    }
}
fn live_screen()->Option<Hook>{
    let account=account_state(|owned|owned.data.user);
    let epoch=ACTION_EPOCH.get().account;
    PAGE.with_borrow(|slot|slot.as_ref().filter(|p|account.is_some()&&p.account==account
        &&p.account_epoch==epoch&&p.view.body_valid()&&live_scope(p.screen)).map(|p|p.screen))
}
fn live_setting(enabled:bool)->Result<(),String>{
    let screen=PAGE.with_borrow(|slot|slot.as_ref().map(|p|p.screen));
    let Some(screen)=screen else{return Ok(());};
    if screen!=Hook::Overview&&!(screen==Hook::Session&&account_state(|owned|read_field(&owned.session_section,|s|*s==SessionSection::Review))){return Ok(());}
    let mut live=LIVE_REFRESH.get();
    if live.enabled()==enabled{return Ok(());}
    live.set_enabled(enabled);LIVE_REFRESH.set(live);
    update(screen)
}
fn request_live_refresh(){
    let mut live=LIVE_REFRESH.get();
    if !live.can_queue()||live_screen().is_none(){return;}
    let Ok(ticket)=next_ui_generation() else{return;};
    if live.queue(ticket){LIVE_REFRESH.set(live);sunbird::plugin::host::defer(Hook::LiveRedraw.into(),u64::from(ticket));}
}
fn finish_live_refresh(id:u64){
    // Re-check the active account before using any pending page token.
    // Navigation, dismissal and account changes invalidate the old ticket.
    sync_account();
    let Ok(ticket)=u32::try_from(id) else{return;};
    let mut live=LIVE_REFRESH.get();
    if !live.take(ticket){return;}
    LIVE_REFRESH.set(live);
    let Some(screen)=live_screen() else{return;};
    if screen==Hook::Overview{
        // Already checked account, epoch, scope and attached body above.
        let t=account_state(|owned|read_field(&owned.data.tracker,|t|t.view()));
        let retained=PAGE.with_borrow_mut(|page|{
            page.as_mut().and_then(|p|p.overview_live.as_mut())
                .map_or(Ok(false),|view|view.refresh(&t))
        });
        if matches!(retained,Ok(true)){return;}
        // Any partial update or unsupported shape is replaced in the same
        // guest call, using the existing recovery path. No frame timer.
    }
    if let Err(e)=update(screen){
        LIVE_REFRESH.set(ui_state::LiveRefresh::new());
        UI_ERRORS.set(UI_ERRORS.get().saturating_add(1));
        write(Level::Warn,&format!("Snowball Lab {VERSION}: live redraw: {e}"));
        notify("Live updates paused after a UI error; press Refresh.");
    }
}
fn refresh_or_open(open_if_closed:bool)->Result<(),String>{
    let account=sync_account();
    let screen=PAGE.with_borrow(|p|p.as_ref().map(|p|if p.account==account&&p.account_epoch==ACTION_EPOCH.get().account{p.screen}else{Hook::Overview}));
    match screen{Some(screen)=>update(screen),None if open_if_closed=>show(),None=>Ok(())}
}
const PREFERENCES_KEY:&str="snowball-ui-preferences-v1";
fn load_preferences(){
    let raw=storage::get(PREFERENCES_KEY);
    let (p,loaded)=ui_state::PreferenceLoad::read(raw.as_deref());
    PREFS.with(|state|state.values.set(p));PREFS.with(|state|state.load.set(loaded));
    PREFS.with(|state|state.status.set(match loaded{
        ui_state::PreferenceLoad::Loaded=>"Preferences loaded",
        ui_state::PreferenceLoad::Missing=>"Preferences not returned (absent or read error); using defaults",
        ui_state::PreferenceLoad::Invalid=>"Invalid preferences; defaults in memory, writes blocked until explicit reset",
        ui_state::PreferenceLoad::Uncertain=>"Existing preferences could not be verified; reload or explicitly reset.",
    }));
}
fn save_preferences(explicit_reset:bool){
    // A missing get is ambiguous. Use the same positive existence check
    // as game history before an ordinary first write, without claiming
    // that two negative reads prove durable absence.
    let loaded=PREFS.with(|state|state.load.get());
    if !explicit_reset&&loaded==ui_state::PreferenceLoad::Missing{
        PREFS.with(|state|state.load.set(loaded.recheck_missing(persistence::storage_key_present(PREFERENCES_KEY))));
    }
    if !explicit_reset&&PREFS.with(|state|state.load.get())==ui_state::PreferenceLoad::Uncertain{
        PREFS.with(|state|state.status.set("Existing preferences could not be verified; reload or explicitly reset."));return;
    }
    if !PREFS.with(|state|state.load.get()).may_write(explicit_reset){
        PREFS.with(|state|state.status.set("Invalid preferences; changes are session only until explicit reset"));return;
    }
    match storage::set(PREFERENCES_KEY,&preferences().encode()){
        Ok(())=>{PREFS.with(|state|state.load.set(ui_state::PreferenceLoad::Loaded));PREFS.with(|state|state.status.set("Preferences write queued; disk not confirmed"));}
        Err(_) if PREFS.with(|state|state.load.get())==ui_state::PreferenceLoad::Missing=>{
            PREFS.with(|state|state.load.set(ui_state::PreferenceLoad::Uncertain));
            PREFS.with(|state|state.status.set("Initial preference write uncertain; reload or explicitly reset."));
        },
        Err(_)=>PREFS.with(|state|state.status.set("Preferences write failed; session changes remain in memory")),
    }
}
fn diagnostics_active()->bool{
    PAGE.with_borrow(|p|p.as_ref().is_some_and(|p|p.screen==Hook::Diagnostics&&p.view.body_valid()))
}
fn settings_active()->bool{
    diagnostics_active()&&account_state(|owned|owned.diagnostic_section.get())==Hook::DiagnosticSettings
}
fn unmount_quick_entry(){
    if QUICK_ENTRY.with_borrow(|q|q.is_some()){
        QUICK_ENTRY.set(None);
        let mut epoch=ACTION_EPOCH.get();epoch.composer_changed();ACTION_EPOCH.set(epoch);
    }
}
fn reconcile_composer(){
    if !preferences().composer{
        unmount_quick_entry();QUICK_STATUS.set("Composer entry disabled");return;
    }
    if QUICK_ENTRY.with_borrow(|q|q.is_some()){return;}
    match mount_quick_entry(){
        Ok(())=>QUICK_STATUS.set("Composer entry registered"),
        Err(e)=>{
            QUICK_STATUS.set("Composer entry unavailable");
            write(Level::Warn,&format!("Snowball Lab: optional composer entry: {e}"));
        }
    }
}
fn composer_checked(checked:bool)->Result<(),String>{
    if !settings_active(){return Ok(());}
    let mut p=preferences();
    if p.composer==checked{return Ok(());}
    p.composer=checked;PREFS.with(|state|state.values.set(p));save_preferences(false);
    reconcile_composer();update(Hook::Diagnostics)
}
fn composer_setting(retry:bool)->Result<(),String>{
    if !settings_active(){return Ok(());}
    if !retry{return composer_checked(!preferences().composer);}
    if !preferences().composer{return Ok(());}
    reconcile_composer();update(Hook::Diagnostics)
}
const CUSTOM_SHORTCUT:&str="custom-open-shortcut";
const OPEN_SETTINGS:&str="open-snowball-settings";
const OPEN_STATISTICS:&str="open-snowball-statistics";
fn define_native_settings(){
    use settings::{Spec,Kind};
    // Keep the original native key: its saved valid text is understood by
    // the host's shortcut parser. Registration is still opt-in per load.
    settings::define(&[
        Spec{key:OPEN_SETTINGS.to_owned(),title:"Open Snowball Lab settings".to_owned(),description:None,kind:Kind::Button(None)},
        Spec{key:OPEN_STATISTICS.to_owned(),title:"Open statistics".to_owned(),description:None,kind:Kind::Button(None)},
    ]);
    settings::define_shortcuts(&[]);
}
fn release_shortcut(){
    SHORTCUT_ENABLED.set(false);
    settings::define_shortcuts(&[]);
    SHORTCUT_STATUS.set("Off (released)");
}
fn language_changed(){
    // Refresh all top-level labels, not just the previously active tab.
    PAGE.with_borrow_mut(|page|{if let Some(p)=page.as_mut(){p.view.nav_finished(false);}});
    // Reconcile the optional entry in the new language. No shortcut changes.
    unmount_quick_entry();reconcile_composer();
}
fn select_language(language:Language)->Result<(),String>{
    if !settings_active(){return Ok(());}
    let mut p=preferences();
    if p.language!=language{
        p.language=language;PREFS.with(|state|state.values.set(p));save_preferences(false);language_changed();
    }
    update(Hook::Diagnostics)
}
fn preferences_reset()->Result<(),String>{
    if !settings_active(){return Ok(());}
    // Reset only this separate preference key, never game history.
    release_shortcut();
    let changed=preferences().language!=Language::English;
    PREFS.with(|state|state.values.set(ui_state::Preferences::DEFAULT));
    if changed{language_changed();}else{reconcile_composer();}
    save_preferences(true);update(Hook::Diagnostics)
}
fn shortcut_checked(enabled:bool)->Result<(),String>{
    if !settings_active()||SHORTCUT_ENABLED.get()==enabled{return Ok(());}
    if enabled{
        // Native API returns no registration result. Report requested, not
        // registered, until a real callback is received.
        SHORTCUT_ENABLED.set(true);
        settings::define_shortcuts(&[settings::Shortcut{
            key:CUSTOM_SHORTCUT.to_owned(),
            title:"Open Snowball Lab statistics".to_owned(),
            description:Some("Active for this plugin load; disable in Snowball Lab settings.".to_owned()),
            default:settings::Keys{key:preferences().shortcut.key().to_owned(),ctrl:true,shift:false,alt:true},
        }]);
        SHORTCUT_STATUS.set("Requested · host manages shortcut");
    }else{release_shortcut();}
    update(Hook::Diagnostics)
}
fn shortcut_open()->Result<(),String>{
    if !SHORTCUT_ENABLED.get(){return Ok(());}
    SHORTCUT_PRESSES.set(SHORTCUT_PRESSES.get().saturating_add(1));
    SHORTCUT_STATUS.set("Callback received");
    if QUICK_OPEN.get(){return Ok(());}
    refresh_or_open(true)
}
fn native_settings_action(key:&str)->Result<(),String>{
    if QUICK_OPEN.get(){return Ok(());}
    sync_account();
    let screen=match key{
        OPEN_SETTINGS=>{account_state(|owned|owned.diagnostic_section.set(Hook::DiagnosticSettings));Hook::Diagnostics},
        OPEN_STATISTICS=>Hook::Overview,
        _=>return Ok(()),
    };
    if PAGE.with_borrow(|p|p.is_some()){update(screen)}else{show_at(Some(screen))}
}
fn report_native_settings_error(result:Result<(),String>){
    if let Err(e)=result{
        UI_ERRORS.set(UI_ERRORS.get().saturating_add(1));
        write(Level::Warn,&format!("Snowball Lab {VERSION}: settings UI: {e}"));
    }
}
// The menu offers only local navigation and explicit copying of literal text.
fn mount_quick_entry() -> Result<(),String>{
    let n=node(Hook::QuickActions,Component::Button(Button{
        label:tr("Snowball Lab · Quick Actions").to_owned(),
        icon:Some(Icon::Mana("PanelOpen".to_owned())),
        style:ButtonStyle::Icon,active:false,disabled:false,
    }))?;
    let mounted=mount(Slot::ComposerActions.name(),&n).map_err(|e|e.name().to_owned())?;
    QUICK_ENTRY.set(Some((n,mounted)));
    let mut epoch=ACTION_EPOCH.get();epoch.composer_changed();ACTION_EPOCH.set(epoch);
    Ok(())
}
struct QuickGuard;
impl Drop for QuickGuard{fn drop(&mut self){QUICK_OPEN.set(false);}}
async fn quick_actions()->Result<(),String>{
    if !preferences().composer||!QUICK_ENTRY.with_borrow(|q|q.is_some()){return Ok(());}
    if QUICK_OPEN.replace(true){return Ok(());}
    let _guard=QuickGuard;
    sync_account();let ticket=ACTION_EPOCH.get();
    let labels=["Copy /throw","Copy /collect","Open statistics"];
    let options=labels.into_iter().map(|label|Choice{label:tr(label).to_owned(),icon:None,danger:false}).collect();
    let selected=choose(Some(tr("Snowball Lab · Quick Actions").to_owned()),
        Some(tr("Copy command text to clipboard, or open local statistics. Nothing is sent.").to_owned()),
        options).await;
    sync_account();
    if !ACTION_EPOCH.get().accepts(ticket)||!preferences().composer||!QUICK_ENTRY.with_borrow(|q|q.is_some()){return Ok(());}
    match selected{
        Some(0)=>{copy("/throw");notify("Copy requested: /throw");}
        Some(1)=>{copy("/collect");notify("Copy requested: /collect");}
        Some(2)=>{
            if PAGE.with_borrow(|p|p.is_some()){update(Hook::Overview)?;}else{show_at(Some(Hook::Overview))?;}
        }
        _=>{}
    }
    Ok(())
}
struct Preview;
#[sunbird_sdk::plugin(
    grants: [gateway],
    description: "Snowball game statistics, leaderboard history and upgrade planner",
    version: "2.2.1",
    author: "01M",
    platform: "desktop",
    min_sunbird: "2026.12.14.2141",
)]
impl Plugin for Preview {
    async fn init() -> Result<(), String> {
        load_board();
        let header = node(Hook::Header, Component::Button(Button {
            label: format!("Snowball Lab {VERSION}"),
            icon: Some(Icon::Mana("PanelOpen".to_owned())),
            style: ButtonStyle::Icon, active: false, disabled: false,
        }))?;
        let mounted = mount(Slot::HeaderActions.name(), &header).map_err(|e| e.name().to_owned())?;
        let mut subs=Vec::with_capacity(core::GAME_CHANNELS.len()*2);
        for channel in core::GAME_CHANNELS{
            for (tag,event) in [(Hook::MessageCreate,GatewayEvent::MessageCreate),(Hook::MessageUpdate,GatewayEvent::MessageUpdate)]{
                subs.push(subscribe(tag.into(),event.name(),Filter{channel:Some(channel),guild:None,author:None}).map_err(|e|e.name().to_owned())?);
            }
        }
        // Publish required handles only after all four subscriptions succeed.
        HEADER.set(Some((header,mounted)));
        SUBS.set(subs);
        load_preferences();
        define_native_settings();
        reconcile_composer();
        write(Level::Info, concat!("Snowball Lab ",env!("CARGO_PKG_VERSION"),": gateway subscriptions active (2 channels, 4 subscriptions); run self /stats"));
        Ok(())
    }
    async fn gateway_event(raw:u32,payload:&Payload){
        if let Ok(tag @ (Hook::MessageCreate|Hook::MessageUpdate))=Hook::try_from(raw){observe(tag,payload);}
    }
    async fn deferred(raw:u32,id:u64){
        if matches!(Hook::try_from(raw),Ok(Hook::LiveRedraw)){finish_live_refresh(id);}
    }
    async fn account_switched(_user:u64){
        let account=sync_account();
        let changed=PAGE.with_borrow(|p|p.as_ref().is_some_and(|p|p.account!=account||p.account_epoch!=ACTION_EPOCH.get().account));
        if changed{if let Err(e)=update(Hook::Overview){
            UI_ERRORS.set(UI_ERRORS.get().saturating_add(1));
            write(Level::Warn,&format!("Snowball Lab {VERSION}: account redraw: {e}"));
        }}
    }
    async fn setting_pressed(key:String){
        report_native_settings_error(if key==CUSTOM_SHORTCUT{shortcut_open()}else{native_settings_action(&key)});
    }
    async fn ui_event(raw:u32, event: Event, _place: Place) {
        let generation=raw>>8;
        let Ok(tag)=Hook::try_from(raw&255) else{return;};
        let shell=matches!(tag,Hook::Root|Hook::MainTabs|Hook::Overview|Hook::Leaderboard|Hook::Session|Hook::Economy|Hook::Diagnostics|Hook::Refresh);
        if generation==0{
            if !matches!(tag,Hook::Header|Hook::QuickActions){return;}
        }else{
            let current=PAGE.with_borrow(|p|p.as_ref().is_some_and(|p|{
                ui_state::page_generation_current(shell,generation,p.root_generation,p.body_generation,
                    p.view.body_valid(),p.scenario.accepts_event(tag,generation))
            }));
            if !current{return;}
        }
        let Some((tag,event))=selection_event(tag,event) else{return;};
        // Ignore queued actions from a detached/failed body. Top-level navigation
        // and Refresh remain available for recovery.
        let body_action=matches!(&event,Event::Press|Event::Input(_)|Event::Toggled(_))
            && !matches!(tag,Hook::Header|Hook::QuickActions|Hook::MainTabs|Hook::Overview|Hook::Leaderboard|Hook::Session|Hook::Economy|Hook::Diagnostics|Hook::Refresh);
        if body_action&&!PAGE.with_borrow(|p|p.as_ref().is_some_and(|p|p.view.body_valid())){return;}
        let account_changed=if body_action{
            let account=sync_account();
            !PAGE.with_borrow(|p|p.as_ref().is_some_and(|p|p.account==account&&p.account_epoch==ACTION_EPOCH.get().account))
        }else{false};
        let result = if account_changed{update(Hook::Overview)}else{match (tag, event) {
            (Hook::PlannerIntervalSlider|Hook::EndgameIntervalSlider|Hook::EndgameBallsSlider|Hook::PlannerHorizonSelect|Hook::EndgameHorizonSelect,Event::Input(raw))=>scenario_input(tag,&raw),
            (Hook::LanguageRadio,Event::Input(raw))=>match ui_state::segmented_index(&raw,2){
                Some(0)=>select_language(Language::English),
                Some(1)=>select_language(Language::Russian),
                _=>Ok(()),
            },
            (Hook::ComposerCheckbox,Event::Toggled(checked))=>composer_checked(checked),
            (Hook::PerfCheckbox,Event::Toggled(checked))=>performance_checked(checked),
            (Hook::ScenarioApply,Event::Press)=>scenario_apply(),
            (Hook::QuickActions, Event::Press) => quick_actions().await,
            (Hook::ShortcutToggle,Event::Toggled(checked))=>shortcut_checked(checked),
            (Hook::ShortcutToggle,Event::Press)=>shortcut_checked(!SHORTCUT_ENABLED.get()),
            (Hook::ComposerToggle,Event::Press)=>composer_setting(false),
            (Hook::ComposerRetry,Event::Press)=>composer_setting(true),
            (Hook::DiagnosticStatus|Hook::DiagnosticStorage|Hook::DiagnosticSettings|Hook::DiagnosticPerformance,Event::Press)=>{
                if diagnostics_active(){account_state(|owned|owned.diagnostic_section.set(tag));update(Hook::Diagnostics)}else{Ok(())}
            },
            (Hook::PerfToggle|Hook::PerfReset|Hook::PerfHour|Hook::PerfLong|Hook::PerfForecast|Hook::PerfPayback,Event::Press)=>performance_press(tag),
            (Hook::PreferencesReset,Event::Press)=>preferences_reset(),
            (Hook::LanguageEnglish,Event::Press)=>select_language(Language::English),
            (Hook::LanguageRussian,Event::Press)=>select_language(Language::Russian),
            (Hook::Root, Event::Dismissed) => { PAGE.set(None); LIVE_REFRESH.set(ui_state::LiveRefresh::new()); Ok(()) }
            (Hook::LiveToggle,Event::Toggled(checked))=>live_setting(checked),
            (Hook::Header, Event::Press) => refresh_or_open(true),
            (Hook::MainTabs, Event::Input(raw))=>{
                let selected=ui_state::segmented_index(&raw,TABS.len()).map(|i|TABS[i].0);
                if let Some(screen)=selected{update(screen)}else{Ok(())}
            },
            (Hook::Overview | Hook::Leaderboard | Hook::Session | Hook::Economy | Hook::Diagnostics,
             Event::Press) => update(tag),
            (Hook::ExportJournalJson | Hook::ExportJournalCsv, Event::Press) => export_journal(tag),
            (Hook::CopyDiagnostics,Event::Press)=>copy_diagnostics(),
            (Hook::DiagnosticDetails,Event::Press)=>{
                if diagnostics_active()&&account_state(|owned|owned.diagnostic_section.get())!=Hook::DiagnosticSettings{
                    account_state(|owned|owned.diagnostic_details.set(!account_state(|owned|owned.diagnostic_details.get())));update(Hook::Diagnostics)
                }else{Ok(())}
            },
            (Hook::JournalFilterAll|Hook::JournalFilterThrows|Hook::JournalFilterCollects|Hook::JournalFilterPurchases|Hook::JournalFilterStats,Event::Press)=>{
                if PAGE.with_borrow(|p|p.as_ref().is_some_and(|p|p.screen==Hook::Session))&&account_state(|owned|read_field(&owned.session_section,|s|*s==SessionSection::Journal)){
                    if let Some((_,f,_))=JOURNAL_FILTERS.iter().find(|(h,_,_)|*h==tag){account_state(|owned|owned.journal_filter.set(*f));account_state(|owned|owned.journal_page.set(0));}
                    update(Hook::Session)
                }else{Ok(())}
            },
            (Hook::SessionUtc|Hook::SessionLocal,Event::Press)=>{
                if PAGE.with_borrow(|p|p.as_ref().is_some_and(|p|p.screen==Hook::Session)){
                    let local=tag==Hook::SessionLocal;
                    if account_state(|owned|owned.session_local_time.get())==local{Ok(())}
                    else{account_state(|owned|owned.session_local_time.set(local));update(Hook::Session)}
                }else{Ok(())}
            },
            (Hook::ArchiveFilterAll|Hook::ArchiveFilterThrows,Event::Press)=>{
                if PAGE.with_borrow(|p|p.as_ref().is_some_and(|p|p.screen==Hook::Session))&&account_state(|owned|read_field(&owned.session_section,|s|*s==SessionSection::Review)){
                    account_state(|owned|owned.archive_throws.set(tag==Hook::ArchiveFilterThrows));account_state(|owned|owned.archive_page.set(0));update(Hook::Session)
                }else{Ok(())}
            },
            (Hook::JournalNewest | Hook::JournalNewer | Hook::JournalOlder | Hook::JournalOldest |
             Hook::RankNewest | Hook::RankNewer | Hook::RankOlder | Hook::RankOldest |
             Hook::ArchiveNewest | Hook::ArchiveNewer | Hook::ArchiveOlder | Hook::ArchiveOldest,Event::Press)=>move_history(tag),
            (Hook::BalanceTimeAxis|Hook::BalanceObservationAxis,Event::Press)=>{
                if PAGE.with_borrow(|p|p.as_ref().is_some_and(|p|p.screen==Hook::Session))
                    &&account_state(|owned|read_field(&owned.session_section,|s|*s==SessionSection::Analytics)){
                    let axis=if tag==Hook::BalanceTimeAxis{journal::BalanceAxis::Time}else{journal::BalanceAxis::Observations};
                    if account_state(|owned|owned.balance_axis.get())!=axis{account_state(|owned|owned.balance_axis.set(axis));update(Hook::Session)}else{Ok(())}
                }else{Ok(())}
            },
            (Hook::BalanceAll|Hook::Balance15m|Hook::Balance1h|Hook::BalanceCurrent,Event::Press)=>{
                if PAGE.with_borrow(|p|p.as_ref().is_some_and(|p|p.screen==Hook::Session))
                    &&account_state(|owned|read_field(&owned.session_section,|s|*s==SessionSection::Analytics)){
                    account_state(|owned|owned.balance_scope.set(tag));update(Hook::Session)
                }else{Ok(())}
            },
            (Hook::BoardDetails|Hook::SessionDetails|Hook::EconomyDetails,Event::Press)=>{
                let screen=PAGE.with_borrow(|p|p.as_ref().map(|p|p.screen));
                match (tag,screen){
                    (Hook::EconomyDetails,Some(Hook::Economy))=>{
                        account_state(|owned|owned.economy_details.set(!account_state(|owned|owned.economy_details.get())));update(Hook::Economy)
                    },
                    (Hook::BoardDetails,Some(Hook::Leaderboard)) if account_state(|owned|read_field(&owned.board_section,|s|*s!=BoardSection::History))=>{
                        account_state(|owned|owned.board_details.set(!account_state(|owned|owned.board_details.get())));update(Hook::Leaderboard)
                    },
                    (Hook::SessionDetails,Some(Hook::Session)) if account_state(|owned|read_field(&owned.session_section,|s|*s!=SessionSection::Journal))=>{
                        account_state(|owned|owned.session_details.set(!account_state(|owned|owned.session_details.get())));update(Hook::Session)
                    },
                    _=>Ok(()),
                }
            },
            (Hook::ChartSizeToggle|Hook::ChartCompact|Hook::ChartTextToggle,Event::Press)=>{
                let screen=PAGE.with_borrow(|p|p.as_ref().map(|p|p.screen));
                let mode=(if tag==Hook::ChartCompact{PlotSize::Compact}else{PlotSize::Wide},tag==Hook::ChartTextToggle);
                match screen{
                    Some(Hook::Leaderboard) if account_state(|owned|read_field(&owned.board_section,|s|*s==BoardSection::Trends))=>{
                        account_state(|owned|owned.trend_chart.set(mode));update(Hook::Leaderboard)
                    },
                    Some(Hook::Session) if account_state(|owned|read_field(&owned.session_section,|s|*s==SessionSection::Analytics))=>{
                        account_state(|owned|owned.balance_chart.set(mode));update(Hook::Session)
                    },
                    _=>Ok(()),
                }
            },
            (Hook::SessionReview | Hook::SessionAnalytics | Hook::SessionJournal, Event::Press) => {
                if PAGE.with_borrow(|p|p.as_ref().is_some_and(|p|p.screen==Hook::Session)){
                    if let Some((_,section,_))=SESSION_SECTIONS.iter().find(|(h,_,_)|*h==tag){account_state(|owned|*owned.session_section.borrow_mut()=*section);}
                    update(Hook::Session)
                }else{Ok(())}
            },
            (Hook::BoardHits | Hook::BoardCoins | Hook::BoardPelted | Hook::Board15m | Hook::Board1h | Hook::Board6h | Hook::Board24h | Hook::BoardAll, Event::Press) => {
                if PAGE.with_borrow(|p|p.as_ref().is_some_and(|p|p.screen==Hook::Leaderboard)){
                    if let Some((_,metric))=METRIC_TABS.iter().find(|(h,_)|*h==tag){
                        if account_state(|owned|read_field(&owned.board_metric,|m|*m))!=*metric{account_state(|owned|owned.rank_page.set(0));}
                        account_state(|owned|*owned.board_metric.borrow_mut()=*metric);
                    }
                    if let Some((_,window))=WINDOW_TABS.iter().find(|(h,_)|*h==tag){
                        if account_state(|owned|read_field(&owned.board_section,|s|*s==BoardSection::History)){return;}
                        account_state(|owned|*owned.board_window.borrow_mut()=*window);
                    }
                    update(Hook::Leaderboard)
                }else{Ok(())}
            },
            (Hook::BoardScores | Hook::BoardTrends | Hook::BoardHistory, Event::Press) => {
                if PAGE.with_borrow(|p|p.as_ref().is_some_and(|p|p.screen==Hook::Leaderboard)){
                    if let Some((_,section,_))=BOARD_SECTIONS.iter().find(|(h,_,_)|*h==tag){account_state(|owned|*owned.board_section.borrow_mut()=*section);}
                    update(Hook::Leaderboard)
                }else{Ok(())}
            },
            (Hook::EconomyCatalog, Event::Press) => {
                if PAGE.with_borrow(|p|p.as_ref().is_some_and(|p|p.screen==Hook::Economy)){
                    account_state(|owned|*owned.economy_section.borrow_mut()=EconomySection::Catalog);update(Hook::Economy)
                }else{Ok(())}
            },
            (Hook::EconomyShop | Hook::EconomyCompare | Hook::EconomySimulation | Hook::EconomyTiming | Hook::EconomyPlanner | Hook::EconomyEndgame, Event::Press) => {
                let active=PAGE.with_borrow(|p|p.as_ref().is_some_and(|p|p.screen==Hook::Economy));
                if !active{Ok(())}else{
                    if let Some((_,section,_))=ECONOMY_SECTIONS.iter().find(|(hook,_,_)|*hook==tag){
                        account_state(|owned|*owned.economy_section.borrow_mut()=*section);
                    }
                    update(Hook::Economy)
                }
            },
            (Hook::PlannerHits|Hook::PlannerCoins|Hook::PlannerMax|Hook::PlannerIntervalDown|Hook::PlannerIntervalUp|Hook::PlannerHorizonDown|Hook::PlannerHorizonUp|Hook::PlannerReset|Hook::PlannerCalculate|Hook::PlannerStrategyPane|Hook::PlannerForecastPane|Hook::PlannerPaybackPane|Hook::PlannerFindMax|Hook::PlannerForecastCalculate|Hook::PlannerPayback0|Hook::PlannerPayback1|Hook::PlannerPayback2|Hook::PlannerPayback3|Hook::PlannerPaybackCalculate0|Hook::PlannerPaybackCalculate1|Hook::PlannerPaybackCalculate2|Hook::PlannerPaybackCalculate3|Hook::PlannerCollectAny|Hook::PlannerCollectFull|Hook::PlannerFrozenMaxCalculate,Event::Press)=>planner_press(tag),
            (Hook::EndgameIntervalDown|Hook::EndgameIntervalUp|Hook::EndgameHorizonDown|Hook::EndgameHorizonUp|Hook::EndgameBallsDown|Hook::EndgameBallsUp|Hook::EndgameEmpty|Hook::EndgameFull|Hook::EndgameCopyInventory|Hook::EndgameReset|Hook::EndgameCollectAny|Hook::EndgameCollectFull,Event::Press)=>endgame_press(tag),
            (Hook::TimingAMinus | Hook::TimingAPlus | Hook::TimingBMinus | Hook::TimingBPlus | Hook::TimingCMinus | Hook::TimingCPlus | Hook::TimingReset, Event::Press) => {
                let active=PAGE.with_borrow(|p|p.as_ref().is_some_and(|p|p.screen==Hook::Economy));
                if !active||account_state(|owned|read_field(&owned.economy_section,|s|*s!=EconomySection::Timing)){Ok(())}else{
                    account_state(|owned|mutate_field(&owned.timing,|t|match tag{
                        Hook::TimingAMinus=>t.adjust(0,-1),Hook::TimingAPlus=>t.adjust(0,1),
                        Hook::TimingBMinus=>t.adjust(1,-1),Hook::TimingBPlus=>t.adjust(1,1),
                        Hook::TimingCMinus=>t.adjust(2,-1),Hook::TimingCPlus=>t.adjust(2,1),
                        Hook::TimingReset=>*t=Timing::DEFAULT,_=>{}
                    }));
                    update(Hook::Economy)
                }
            },
            (Hook::Refresh, Event::Press) => refresh_or_open(false),
            _ => Ok(()),
        }};
        if let Err(e) = result {
            UI_ERRORS.set(UI_ERRORS.get().saturating_add(1));
            write(Level::Warn, &format!("Snowball Lab {VERSION}: {e}"));
            notify("Snowball Lab UI error; press Refresh or reopen the panel");
        }
    }
}
