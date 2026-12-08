//! Snowball Bot observer, local history and offline economy.
mod core;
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
mod locale;
mod chart_text;
mod performance;
mod bridge;
mod bridge_protocol;
use locale::Language;
use crate::journal::{Journal,BalanceWindow,BalanceCoverage};
use crate::history::{History,Rank,display_rank,clear_exact_live};
use crate::economy::{Shop,ModelCache,Timing,OBSERVED_THROW_COOLDOWN,HORIZON,GAP,MAX_INTERVAL,parse_shop,project};
use crate::board::{Board,Snapshot,Personal,Change,Metric,Window,parse_board,utc,inventory_fill,window_rows,trend_range,trend_coords,tile_path,PlotSize};
use crate::archive::{Archive,Record};
use crate::core::{Stats,Tracker,TrackerView,Response,NAMES,parse_stats,parse_content,classify_update,UpdateDecision,StatsOwner,stats_owner,stats_title};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use exports::sunbird::plugin::ui_handler::Event;
use sunbird::plugin::{
    log::{write, Level},
    types::{Icon, Place},
    ui::{mount, open_page, toast, choose, copy, add_shortcut, Shortcut, Align, Button, ButtonStyle, Choice, Component,
         Mounted, Node, Scroll, Space, Stack, Text, TextStyle},
};
use sunbird_sdk::{Slot, Event as GatewayEvent};
use sunbird::plugin::{gateway::{subscribe, Filter, Payload, Subscription},host::{current_user,now,sunbird_version},json::{Value,Kind},storage};

// Runtime labels come from Cargo; build.ps1 verifies the SDK literal.
const VERSION:&str=env!("CARGO_PKG_VERSION");
const ICE: u32 = 0x93C5FD;
const GOLD: u32 = 0xE9C678;
const GREEN: u32 = 0x86EFAC;
const VIOLET: u32 = 0xB4B5FF;

#[derive(Clone, Copy, PartialEq, Eq, sunbird_sdk::Tag)]
enum Hook { Header, Root, Static, Overview, Leaderboard, Session, Economy, Diagnostics, Refresh, MessageCreate, MessageUpdate, TimingAMinus, TimingAPlus, TimingBMinus, TimingBPlus, TimingCMinus, TimingCPlus, TimingReset, EconomyShop, EconomyCompare, EconomySimulation, EconomyTiming, EconomyCatalog, BoardHistory, SessionJournal, BoardHits, BoardCoins, BoardPelted, Board15m, Board1h, Board6h, Board24h, BoardAll, QuickActions, ExportJournalJson, ExportJournalCsv, BoardScores, BoardTrends, SessionReview, SessionAnalytics, ShortcutToggle, ShortcutOpen, ChartSizeToggle, JournalNewest, JournalNewer, JournalOlder, JournalOldest, RankNewest, RankNewer, RankOlder, RankOldest, ArchiveNewest, ArchiveNewer, ArchiveOlder, ArchiveOldest, CopyDiagnostics, LanguageEnglish, LanguageRussian, ComposerToggle, ComposerRetry, ShortcutSeven, ShortcutEight, ShortcutNine, ShortcutOpenSeven, ShortcutOpenEight, PreferencesReset, ChartTextToggle, BalanceAll, Balance15m, Balance1h, BalanceCurrent, BoardDetails, SessionDetails, EconomyDetails, DiagnosticStatus, DiagnosticStorage, DiagnosticSettings, JournalFilterAll, JournalFilterThrows, JournalFilterCollects, JournalFilterPurchases, JournalFilterStats, ArchiveFilterAll, ArchiveFilterThrows, ChartCompact, DiagnosticDetails, EconomyPlanner, PlannerHits, PlannerCoins, PlannerMax, PlannerIntervalDown, PlannerIntervalUp, PlannerHorizonDown, PlannerHorizonUp, PlannerReset, PlannerCalculate, PlannerStrategyPane, PlannerForecastPane, PlannerPaybackPane, PlannerFindMax, PlannerForecastCalculate, PlannerPayback0, PlannerPayback1, PlannerPayback2, PlannerPayback3, PlannerPaybackCalculate0, PlannerPaybackCalculate1, PlannerPaybackCalculate2, PlannerPaybackCalculate3, EconomyEndgame, EndgameIntervalDown, EndgameIntervalUp, EndgameHorizonDown, EndgameHorizonUp, EndgameBallsDown, EndgameBallsUp, EndgameEmpty, EndgameFull, EndgameCopyInventory, EndgameReset, PlannerCollectAny, PlannerCollectFull, EndgameCollectAny, EndgameCollectFull, PlannerFrozenMaxCalculate, DiagnosticPerformance, PerfToggle, PerfReset, PerfHour, PerfLong, PerfForecast, PerfPayback, BridgeSnapshot, BridgeStart, BridgeStop, BridgeDrain }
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
    (Hook::BoardHistory,BoardSection::History,"My rank history"),
];
const SESSION_SECTIONS:[(Hook,SessionSection,&str);3]=[
    (Hook::SessionReview,SessionSection::Review,"Current segment"),
    (Hook::SessionAnalytics,SessionSection::Analytics,"Saved analytics"),
    (Hook::SessionJournal,SessionSection::Journal,"Event journal"),
];
struct Page {
    _mounted: Mounted,
    _root: Node,
    body_host: Node,
    secondary: Option<Node>,
    body: Node,
    nav: Vec<(Hook, Node)>,
    screen: Hook,
    account: Option<u64>,
    account_epoch: u64,
    view: ui_state::ViewState,
}
thread_local! {
    static HEADER: RefCell<Option<(Node, Mounted)>> = const { RefCell::new(None) };
    static QUICK_ENTRY: RefCell<Option<(Node, Mounted)>> = const { RefCell::new(None) };
    static PREFERENCES: Cell<ui_state::Preferences> = const { Cell::new(ui_state::Preferences::DEFAULT) };
    static PREF_LOAD: Cell<ui_state::PreferenceLoad> = const { Cell::new(ui_state::PreferenceLoad::Missing) };
    static PREF_STATUS: Cell<&'static str> = const { Cell::new("Preferences not loaded") };
    static QUICK_OPEN: Cell<bool> = const { Cell::new(false) };
    static BRIDGE_BUSY: Cell<bool> = const { Cell::new(false) };
    static BRIDGE_SCHEDULED: Cell<bool> = const { Cell::new(false) };
    static BRIDGE_SESSION: RefCell<bridge::Session> = RefCell::new(bridge::Session::default());
    static UI_ERRORS: Cell<u32> = const { Cell::new(0) };
    // Independent in-memory chart choices: (size, text renderer).
    // Trends prioritizes compact visual presentation; Balance defaults to
    // the registry-independent text renderer. Both offer a manual fallback.
    static TREND_CHART: Cell<(PlotSize,bool)> = const { Cell::new((PlotSize::Wide,false)) };
    static BALANCE_CHART: Cell<(PlotSize,bool)> = const { Cell::new((PlotSize::Wide,true)) };
    // Index, not a stored segment ID: resolve Current at render time.
    static BALANCE_SCOPE: Cell<Hook> = const { Cell::new(Hook::BalanceAll) };
    static DIAGNOSTIC_DETAILS: Cell<bool> = const { Cell::new(false) };
    static BOARD_DETAILS: Cell<bool> = const { Cell::new(false) };
    static SESSION_DETAILS: Cell<bool> = const { Cell::new(false) };
    static ECONOMY_DETAILS: Cell<bool> = const { Cell::new(false) };
    static DIAGNOSTIC_SECTION: Cell<Hook> = const { Cell::new(Hook::DiagnosticStatus) };
    static JOURNAL_PAGE: Cell<usize> = const { Cell::new(0) };
    static JOURNAL_FILTER: Cell<journal::EventFilter> = const { Cell::new(journal::EventFilter::All) };
    static ARCHIVE_THROWS: Cell<bool> = const { Cell::new(false) };
    static RANK_PAGE: Cell<usize> = const { Cell::new(0) };
    static ARCHIVE_PAGE: Cell<usize> = const { Cell::new(0) };
    static QUICK_STATUS: RefCell<&'static str> = const { RefCell::new("Not registered") };
    static SHORTCUT_HANDLE: RefCell<Option<Mounted>> = const { RefCell::new(None) };
    static SHORTCUT_STATUS: RefCell<&'static str> = const { RefCell::new("Off (not registered)") };
    static SHORTCUT_PRESSES: Cell<u32> = const { Cell::new(0) };
    static PAGE: RefCell<Option<Page>> = const { RefCell::new(None) };
    static LAST_SCREEN: Cell<ui_state::NavigationMemory<Hook>> = const { Cell::new(ui_state::NavigationMemory::new(Hook::Overview)) };
    static TRACKER: RefCell<Tracker> = RefCell::new(Tracker::default());
    static FRESHNESS: Cell<ui_state::Freshness> = Cell::new(ui_state::Freshness::default());
    static OBSERVATION_SPAN: Cell<ui_state::ObservationSpan> = Cell::new(ui_state::ObservationSpan::default());
    // Counts only in-scope bot updates or updates to a known personal response.
    static UPDATE_IGNORED: Cell<u32> = const { Cell::new(0) };
    static UPDATE_UNCERTAIN: Cell<u32> = const { Cell::new(0) };
    static UPDATE_ROUTED: Cell<u32> = const { Cell::new(0) };
    static OWNER_VERIFIED: Cell<u32> = const { Cell::new(0) };
    static OWNER_FOREIGN: Cell<u32> = const { Cell::new(0) };
    static OWNER_UNVERIFIED: Cell<u32> = const { Cell::new(0) };
    static RESTORED_SKIPPED: Cell<u32> = const { Cell::new(0) };
    static ACCOUNT: RefCell<Option<u64>> = const { RefCell::new(None) };
    static ACTION_EPOCH: Cell<ui_state::ActionEpoch> = Cell::new(ui_state::ActionEpoch::default());
    static ARCHIVE: RefCell<Option<Archive>> = const { RefCell::new(None) };
    static SAVE_STATUS: RefCell<&'static str> = const { RefCell::new("Waiting for account") };
    static BOARD: RefCell<[Option<Rc<Board>>;3]> = const { RefCell::new([None,None,None]) };
    static BOARD_METRIC: RefCell<Metric> = const { RefCell::new(Metric::Hits) };
    static BOARD_WINDOW: RefCell<Window> = const { RefCell::new(Window::H1) };
    static BOARD_STATUS: RefCell<[&'static str;3]> = const { RefCell::new(["Not loaded";3]) };
    static BOARD_REJECTED: RefCell<u32> = const { RefCell::new(0) };
    static JOURNAL: RefCell<Option<Journal>> = const { RefCell::new(None) };
    static JOURNAL_COVERAGE: Cell<endgame::Coverage> = const { Cell::new(endgame::Coverage::new()) };
    static JOURNAL_STATUS: RefCell<&'static str> = const { RefCell::new("Waiting for account") };
    static SESSION_SECTION: RefCell<SessionSection> = const { RefCell::new(SessionSection::Review) };
    static HISTORY: RefCell<Option<History>> = const { RefCell::new(None) };
    static HISTORY_STATUS: RefCell<&'static str> = const { RefCell::new("Waiting for account") };
    static BOARD_SECTION: RefCell<BoardSection> = const { RefCell::new(BoardSection::Scores) };
    static PERSONAL: RefCell<[Option<Rank>;3]> = const { RefCell::new([None,None,None]) };
    static EXTRA_RANK: RefCell<[Option<History>;2]> = const { RefCell::new([None,None]) };
    static EXTRA_RANK_STATUS: RefCell<[&'static str;2]> = const { RefCell::new(["Waiting for account";2]) };
    static SHOP: RefCell<Option<Shop>> = const { RefCell::new(None) };
    static SHOP_EVIDENCE: Cell<catalog::ShopEvidence> = const { Cell::new(catalog::ShopEvidence::new()) };
    static ECONOMY_SECTION: RefCell<EconomySection> = const { RefCell::new(EconomySection::Shop) };
    static TIMING: RefCell<Timing> = const { RefCell::new(Timing::DEFAULT) };
    static MODEL_CACHE: RefCell<Option<ModelCache>> = const { RefCell::new(None) };
    static PLANNER: RefCell<planner::Workspace> = const { RefCell::new(planner::Workspace::new()) };
    static PERF_ENABLED: Cell<bool> = const { Cell::new(false) };
    static PERF: RefCell<performance::Report> = const { RefCell::new(performance::Report::new()) };
    static PLANNER_SETTINGS: Cell<planner::Settings> = const { Cell::new(planner::Settings::DEFAULT) };
    static PLANNER_OBJECTIVE: Cell<optimizer::Objective> = const { Cell::new(optimizer::Objective::Hits) };
    static PLANNER_PANE: Cell<PlannerPane> = const { Cell::new(PlannerPane::Strategy) };
    static PLANNER_PAYBACK: Cell<usize> = const { Cell::new(0) };
    static ENDGAME_SETTINGS: Cell<endgame::Settings> = const { Cell::new(endgame::Settings::DEFAULT) };
    static SHOP_STATUS: RefCell<&'static str> = const { RefCell::new("Waiting for shop") };
    static SUBS: RefCell<Vec<Subscription>> = const { RefCell::new(Vec::new()) };
}
fn russian()->bool{PREFERENCES.get().language==Language::Russian}
fn tr(value:&str)->&str{locale::text(PREFERENCES.get().language,value)}
fn display_span(ms:u64)->String{locale::duration(PREFERENCES.get().language,ms)}
fn decimal_ui(value:String)->String{locale::decimal(PREFERENCES.get().language,value)}
fn grouped(value:u128)->String{locale::grouped(PREFERENCES.get().language,value)}
fn signed_ui(value:i64)->String{locale::signed_integer(PREFERENCES.get().language,value)}
fn display_effect(i:usize,v:u32)->String{locale::effect(PREFERENCES.get().language,i,v)}
fn effect_change(i:usize,from:u32,to:u32)->String{locale::effect_change(PREFERENCES.get().language,i,from,to)}
macro_rules! lf {
    ($en:literal,$ru:literal $(,$arg:expr)* $(,)?) => {
        if russian(){format!($ru $(,$arg)*)}else{format!($en $(,$arg)*)}
    };
}
fn notify(value:&str){toast(tr(value));}
fn node(tag: Hook, component: Component) -> Result<Node, String> {
    Node::create(tag.into(), &component).map_err(|e| e.name().to_owned())
}
fn stack(gap: Space, align: Align, wrap: bool) -> Stack { Stack { gap, align, wrap } }
fn column() -> Result<Node, String> {
    node(Hook::Static, Component::Column(stack(Space::Sm, Align::Start, false)))
}
fn compact_column() -> Result<Node,String>{
    node(Hook::Static,Component::Column(stack(Space::Xs,Align::Start,false)))
}
fn metric_column()->Result<Node,String>{
    node(Hook::Static,Component::Column(stack(Space::None,Align::Start,false)))
}
fn row() -> Result<Node, String> {
    node(Hook::Static, Component::Row(stack(Space::Sm, Align::Center, true)))
}
fn text(parent: &Node, value: &str, style: TextStyle, color: Option<u32>) -> Result<(), String> {
    parent.insert(&node(Hook::Static, Component::Text(Text { value: tr(value).to_owned(), style, color }))?, None);
    Ok(())
}
fn divider(parent: &Node) -> Result<(), String> {
    parent.insert(&node(Hook::Static, Component::Divider)?, None);
    Ok(())
}
fn button(label: &str, active: bool) -> Component {
    Component::Button(Button {
        label: tr(label).to_owned(), icon: None,
        style: if active { ButtonStyle::Primary } else { ButtonStyle::Secondary },
        active, disabled: false,
    })
}
fn grid(parent: &Node, values: &[(&str, &str, u32)]) -> Result<(), String> {
    grid_metrics(parent,2,values)
}
fn grid_metrics(parent:&Node,columns:u8,values:&[(&str,&str,u32)])->Result<(),String>{
    let grid=grid_node(columns)?;
    for (label, value, color) in values {
        let c = metric_column()?;
        text(&c, label, TextStyle::Label, None)?;
        text(&c, value, TextStyle::Heading, Some(*color))?;
        grid.insert(&c, None);
    }
    parent.insert(&grid, None);
    Ok(())
}
// Identical outer bounds for all progress states, using a fixed palette
// rather than one unique SVG asset per thousandth of a cell.
const SEGMENT_FULL: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><rect x="3" y="8" width="18" height="8" rx="1" fill="currentColor" stroke="currentColor" stroke-width="1.5"/></svg>"#;
const SEGMENT_EMPTY: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><rect x="3" y="8" width="18" height="8" rx="1" fill="none" stroke="currentColor" stroke-width="1.5"/></svg>"#;
fn segment_svg(fill:u32)->String{
    match ui_state::segment_palette(fill){
        0=>SEGMENT_EMPTY.to_owned(),
        20=>SEGMENT_FULL.to_owned(),
        n=>format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><rect x="3" y="8" width="18" height="8" rx="1" fill="none" stroke="currentColor" stroke-width="1.5"/><rect x="3.75" y="8.75" width="{:.3}" height="6.5" rx="0.5" fill="currentColor"/></svg>"#,16.5*f64::from(n)/20.0)
    }
}
fn segment_count(value: u32, max: u32, slots: u32) -> u32 {
    if max == 0 { return 0; }
    ((u64::from(value.min(max)) * u64::from(slots) + u64::from(max)/2) / u64::from(max)) as u32
}
fn segments(parent: &Node, value: u32, max: u32, slots: u32) -> Result<(), String> {
    let slots = slots.min(10);
    let filled = segment_count(value, max, slots);
    let r = node(Hook::Static, Component::Row(stack(Space::None, Align::Center, false)))?;
    for i in 0..slots {
        let svg = if i < filled { SEGMENT_FULL } else { SEGMENT_EMPTY };
        if let Ok(n) = node(Hook::Static, Component::Icon(Icon::Svg(svg.to_owned()))) {
            r.insert(&n, None);
        }
    }
    parent.insert(&r, None);
    Ok(())
}
fn icon(parent: &Node, path: &str) {
    let svg = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 24 24\"><path fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\" d=\"{path}\"/></svg>");
    if let Ok(n) = node(Hook::Static, Component::Icon(Icon::Svg(svg))) { parent.insert(&n, None); }
}
fn grid_node(columns: u8) -> Result<Node, String> {
    node(Hook::Static, Component::Scroll(Scroll { max_height: None, columns }))
}
fn upgrade(parent:&Node,name:&str,level:u32,max:u32,path:&str,effect:&str)->Result<(),String>{
    let c=compact_column()?;
    let heading=node(Hook::Static,Component::Row(stack(Space::Xs,Align::Center,true)))?;
    icon(&heading,path);
    text(&heading,name,TextStyle::Body,None)?;
    c.insert(&heading,None);
    text(&c,&lf!("Level {level} / {max}","Уровень {level} / {max}"),TextStyle::Label,Some(ICE))?;
    segments(&c,level,max,max)?;
    text(&c,effect,TextStyle::Muted,None)?;
    parent.insert(&c,None);Ok(())
}
const POCKET_ICON: &str = "M6 8h12l2 13H4L6 8z M9 8V5a3 3 0 0 1 6 0v3 M8 14h8";
const SHOVEL_ICON: &str = "M14 4l6 6 M17 7L8 16 M4 13l7 7-5 1-3-3 1-5z";
const AIM_ICON: &str = "M12 3v4 M12 17v4 M3 12h4 M17 12h4 M12 7a5 5 0 1 0 0 10 5 5 0 0 0 0-10z";
const MITTEN_ICON: &str = "M6 15V8a2 2 0 0 1 4 0V5a2 2 0 0 1 4 0v3a2 2 0 0 1 4 0v8l-3 5H8l-2-6z";
const BOT:u64=1572007031743713323;
// get(None) and an empty key list are ambiguous in the host contract.
// A positive result is sufficient to block an uncertain first write;
// two negative results are not a transactional absence guarantee.
fn storage_key_present(key:&str)->bool{
    storage::get(key).is_some()||storage::keys().iter().any(|k|k==key)
}
fn archive_key(me:u64)->String{format!("snowball-archive-v1-{me}")}
fn sync_account()->Option<u64>{
    let user=current_user();
    ACCOUNT.with_borrow_mut(|old|{
        if *old==user{return;}
        let mut epoch=ACTION_EPOCH.get();epoch.account_changed();ACTION_EPOCH.set(epoch);
        BRIDGE_SESSION.with_borrow_mut(|s|{if s.live(){s.fail("Bridge stopped: account changed");}});
        UPDATE_IGNORED.set(0);UPDATE_UNCERTAIN.set(0);UPDATE_ROUTED.set(0);
        OWNER_VERIFIED.set(0);OWNER_FOREIGN.set(0);OWNER_UNVERIFIED.set(0);RESTORED_SKIPPED.set(0);
        PERF_ENABLED.set(false);PERF.set(performance::Report::new());
        FRESHNESS.set(ui_state::Freshness::default());
        OBSERVATION_SPAN.set(ui_state::ObservationSpan::default());
        TREND_CHART.set((PlotSize::Wide,false));BALANCE_CHART.set((PlotSize::Wide,true));BALANCE_SCOPE.set(Hook::BalanceAll);BOARD_DETAILS.set(false);DIAGNOSTIC_DETAILS.set(false);SESSION_DETAILS.set(false);ECONOMY_DETAILS.set(false);DIAGNOSTIC_SECTION.set(Hook::DiagnosticStatus);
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
fn persist_journal(me:u64,event:journal::Event,outcome:&str,message:u64,time:u64){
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
fn update_history(me:u64,f:impl FnOnce(&mut History)->bool){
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
fn persist(me:u64,message:u64,time:u64){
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
fn named(v:&Value,key:&str)->Option<String>{v.get(key)?.text()}
fn id(v:&Value,key:&str)->Option<u64>{v.get(key)?.unsigned()}
fn embed(v:&Value,title:&str)->Option<Value>{
    v.get("embeds")?.items().into_iter().find(|e|named(e,"title").is_some_and(|t|t.contains(title)))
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
fn record_rank(me:u64,metric:Metric,p:&Personal,message:u64,time:u64){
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
fn invalidate_rank(me:u64,metric:Metric,message:u64){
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
fn load_board(){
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
fn observe_board(v:&Value,meta:&Value,me:u64,flags:u64){
    if flags&64!=0{return;}
    let Some(message)=id(v,"id") else{return;};
    let Some(embeds)=v.get("embeds") else{return;};
    let mut recognized=embeds.items().into_iter().filter_map(|e|{
        let metric=Metric::from_title(&named(&e,"title")?)?;Some((metric,e))
    });
    let Some((metric,e))=recognized.next() else{return;};
    if recognized.next().is_some(){return;}
    let i=metric.index();
    let Some(parsed)=named(&e,"description").and_then(|d|parse_board(metric,&d)) else{
        BOARD_REJECTED.with_borrow_mut(|n|*n=n.saturating_add(1));
        // A routed, recognized bot response with invalid rows no longer
        // supports an exact personal rank. Preserve previously accepted
        // public snapshots as historical observations, not live proof.
        if message!=0{
            invalidate_rank(me,metric,message);
            PERSONAL.with_borrow_mut(|slot|{clear_exact_live(&mut slot[i],message);});
        }
        write(Level::Warn,"Snowball: invalid leaderboard rows");return;
    };
    let scores=parsed.scores;
    let time=now();
    let (change,observed_at)=BOARD.with_borrow_mut(|slot|{
        let Some(b)=slot[i].as_mut() else{return (Change::Invalid,time);};
        let initial_missing=BOARD_STATUS.with_borrow(|s|ui_state::needs_initial_storage_check(s[i]));
        if initial_missing&&storage_key_present(metric.key()){
            slot[i]=None;BOARD_STATUS.with_borrow_mut(|s|s[i]="Storage changed; reload required");
            return (Change::Invalid,time);
        }
        let change=Rc::make_mut(b).push(Snapshot{id:message,time,scores});
        let observed_at=b.rows.last().map_or(time,|s|s.time);
        if matches!(change,Change::Added|Change::Replaced){
            let status=match storage::set(metric.key(),&b.encode()){
                Ok(())=>"Write queued by host",
                Err(_) if initial_missing=>{slot[i]=None;"Initial write uncertain; reload required"},
                Err(_)=>"Board storage error; disk not confirmed",
            };
            BOARD_STATUS.with_borrow_mut(|s|s[i]=status);
        }
        (change,observed_at)
    });
    if matches!(change,Change::Added|Change::Replaced|Change::Duplicate){
        // A public footer belongs to its verified interaction caller, not to
        // every viewer. Top-ten membership must independently agree.
        let own=meta.get("user").and_then(|u|id(&u,"id"))==Some(me);
        let p=if own{e.get("footer").and_then(|f|named(&f,"text")).and_then(|s|parsed.personal(metric,&s,me))}else{None};
        if let Some(p)=p{
            record_rank(me,metric,&p,message,observed_at);
            PERSONAL.with_borrow_mut(|slot|slot[i]=Some(Rank{message,time:observed_at,rank:p.rank,hits:p.hits}));
        }else{
            // Same-message edits can invalidate an old rank even if the
            // numeric position totals were unchanged.
            if own||matches!(change,Change::Replaced|Change::Duplicate){
                invalidate_rank(me,metric,message);
                PERSONAL.with_borrow_mut(|slot|{
                    if own{slot[i]=None;}else{clear_exact_live(&mut slot[i],message);}
                });
            }
        }
    }
    if matches!(change,Change::Added|Change::Replaced){write(Level::Info,&format!("Snowball: {} leaderboard snapshot accepted",metric.label()));}
}
// Select one exact stats embed; the same resource supplies subject and fields.
fn stats_embed(v:&Value)->Option<Value>{
    let mut matches=v.get("embeds")?.items().into_iter()
        .filter(|e|named(e,"title").is_some_and(|t|stats_title(&t)));
    let e=matches.next()?;
    if matches.next().is_some(){return None;}
    Some(e)
}
fn verify_stats_owner(v:&Value,e:Option<&Value>,me:u64)->StatsOwner{
    let description=e.and_then(|e|named(e,"description"));
    let mut targets=Vec::new();
    for field in ["interaction_metadata","interaction"]{
        if let Some(target)=v.get(field).and_then(|m|m.get("target_user")){
            // Null/absent does not establish a subject. Non-null malformed
            // values do not silently become absent.
            let parsed=match target.kind(){
                Kind::Null=>continue,
                Kind::Object=>id(&target,"id"),
                Kind::Text|Kind::Number=>target.unsigned(),
                _=>None,
            };
            targets.push(parsed);
        }
    }
    stats_owner(me,description.as_deref(),&targets)
}
fn response(v:&Value,command:&str,stats:Option<&Value>)->Response{
    match command {
        "stats"=>{
            let Some(e)=stats else{return Response::Invalid("missing stats embed");};
            let Some(f)=e.get("fields") else{return Response::Invalid("missing stats fields");};
            let fields:Option<Vec<_>>=f.items().iter().map(|x|Some((named(x,"name")?,named(x,"value")?))).collect();
            let Some(fields)=fields else{return Response::Invalid("stats field name/value missing");};
            match parse_stats(&fields) {
                Ok(s)=>Response::Stats(s),
                Err(field)=>{
                    // Fixed schema labels only, not account IDs, raw messages or personal values.
                    write(Level::Warn,&format!("Snowball {VERSION}: invalid stats field: {field}"));
                    Response::Invalid(field)
                }
            }
        }
        "upgrade" if embed(v,"Upgrade Shop").is_some()=>{
            let e=embed(v,"Upgrade Shop").expect("checked");
            let fields:Option<Vec<_>>=e.get("fields").map(|f|f.items()).and_then(|f|f.iter().map(|x|Some((named(x,"name")?,named(x,"value")?))).collect());
            let footer=e.get("footer").and_then(|f|named(&f,"text"));
            match fields.zip(footer).and_then(|(f,footer)|parse_shop(&f,&footer)){
                Some(s)=>Response::ShopQuote(s),
                None=>Response::Invalid("invalid shop; refresh stats and shop"),
            }
        },
        _=>parse_content(command,&named(v,"content").unwrap_or_default()),
    }
}
fn gate_update(v:&Value,me:u64)->bool{
    let Some(message)=id(v,"id").filter(|n|*n!=0) else{return false;};
    let known=TRACKER.with_borrow(|t|t.knows_message(message));
    let author=v.get("author").and_then(|a|id(&a,"id"));
    if !known&&author!=Some(BOT){return false;}
    let meta=v.get("interaction_metadata").filter(|x|named(x,"name").is_some()).or_else(||v.get("interaction"));
    let command=meta.as_ref().and_then(|m|named(m,"name"));
    let caller=meta.as_ref().and_then(|m|m.get("user")).and_then(|u|id(&u,"id"));
    let key=meta.as_ref().and_then(|m|id(m,"id")).filter(|n|*n!=0);
    let flags=id(v,"flags");
    let content=v.get("content");
    let embeds=v.get("embeds");
    let body_touched=content.is_some()||embeds.is_some();
    let has_content=content.as_ref().and_then(|c|c.text()).is_some();
    let nonempty_content=content.as_ref().and_then(|c|c.text()).is_some_and(|s|!s.trim().is_empty());
    let has_embeds=embeds.is_some();
    let (context,body)=match command.as_deref(){
        Some("leaderboard")=>(!known&&flags.is_some_and(|f|f&64==0),has_embeds),
        Some("stats")=>(caller==Some(me)&&key.is_some()&&flags.is_some_and(|f|f&64!=0),has_embeds),
        Some("collect")=>(caller==Some(me)&&key.is_some()&&flags.is_some_and(|f|f&64!=0),has_content),
        Some("throw")=>(caller==Some(me)&&key.is_some()&&flags.is_some(),has_content),
        Some("upgrade")=>(caller==Some(me)&&key.is_some()&&flags.is_some_and(|f|f&64!=0),nonempty_content||has_embeds),
        _=>(false,false),
    };
    match classify_update(known,body_touched,context&&author==Some(BOT),body){
        UpdateDecision::Route=>{
            UPDATE_ROUTED.set(UPDATE_ROUTED.get().saturating_add(1));true
        }
        UpdateDecision::Ignore=>{
            UPDATE_IGNORED.set(UPDATE_IGNORED.get().saturating_add(1));false
        }
        UpdateDecision::Uncertain=>{
            if TRACKER.with_borrow_mut(|t|t.note_partial_update(message)){
                UPDATE_UNCERTAIN.set(UPDATE_UNCERTAIN.get().saturating_add(1));
                SHOP.set(None);MODEL_CACHE.set(None);PLANNER.with_borrow_mut(|w|w.clear());SHOP_STATUS.set("State stale; refresh stats and shop");
                write(Level::Warn,"Snowball Lab: incomplete update to known response; refresh stats");
            }
            false
        }
    }
}
fn observe(tag:Hook,payload:&Payload)->Option<(bridge_protocol::Command,bridge_protocol::ResultCode)>{
    let Some(me)=sync_account() else{return None;};
    let v=payload.json();
    if !core::game_channel(id(&v,"channel_id")){return None;}
    // Loading placeholders are not final bot results.
    if id(&v,"flags").is_some_and(|f|f&128!=0){return None;}
    if tag==Hook::MessageUpdate&&!gate_update(&v,me){return None;}
    if v.get("author").and_then(|a|id(&a,"id"))!=Some(BOT){return None;}
    let Some(meta)=v.get("interaction_metadata").filter(|x|named(x,"name").is_some()).or_else(||v.get("interaction")) else{return None;};
    let Some(command)=named(&meta,"name") else{return None;};
    let Some(flags)=id(&v,"flags") else{return None;};
    if command=="leaderboard"{observe_board(&v,&meta,me,flags);return None;}
    if !matches!(command.as_str(),"stats"|"collect"|"throw"|"upgrade"){return None;}
    if meta.get("user").and_then(|u|id(&u,"id"))!=Some(me){return None;}
    if command!="throw" && flags&64==0{return None;}
    let Some(message)=id(&v,"id").filter(|n|*n!=0) else{return None;};
    if TRACKER.with_borrow(|t|t.predates_saved(message)){
        RESTORED_SKIPPED.set(RESTORED_SKIPPED.get().saturating_add(1));return None;
    }
    let stats=if command=="stats"{
        let e=stats_embed(&v);
        let owner=verify_stats_owner(&v,e.as_ref(),me);
        match owner{
            StatsOwner::Verified=>OWNER_VERIFIED.set(OWNER_VERIFIED.get().saturating_add(1)),
            StatsOwner::Foreign=>OWNER_FOREIGN.set(OWNER_FOREIGN.get().saturating_add(1)),
            StatsOwner::Unverified=>OWNER_UNVERIFIED.set(OWNER_UNVERIFIED.get().saturating_add(1)),
        }
        if owner!=StatsOwner::Verified{
            if TRACKER.with_borrow_mut(|t|t.note_stats_owner_conflict(message)){
                SHOP.set(None);MODEL_CACHE.set(None);PLANNER.with_borrow_mut(|w|w.clear());SHOP_STATUS.set("State stale; refresh stats and shop");
            }
            write(Level::Info,if owner==StatsOwner::Foreign{"Snowball Lab: foreign stats subject ignored"}else{"Snowball Lab: unverified stats subject ignored"});
            return None;
        }
        e
    }else{None};
    let key=id(&meta,"id").unwrap_or(message);
    let result=response(&v,&command,stats.as_ref());
    let parsed=match &result{
        Response::Collect{..}=>bridge_protocol::ResultCode::Collected,
        Response::Throw{hit:true,..}=>bridge_protocol::ResultCode::Hit,
        Response::Throw{hit:false,..}=>bridge_protocol::ResultCode::Miss,
        Response::Purchase(_)=>bridge_protocol::ResultCode::Purchase,
        _=>bridge_protocol::ResultCode::None,
    };
    let event=if let Response::Purchase(p)=&result{
        TRACKER.with_borrow(|t|t.state.as_ref().and_then(|s|s.coins.checked_sub(p.balance)))
            .filter(|cost|*cost>0).and_then(|cost|u8::try_from(p.index).ok().map(|index|journal::Event::Purchase{index,cost}))
    }else{journal::Event::from_response(&result,&command)};
    let is_purchase=matches!(&result,Response::Purchase(_));
    let needs_quote=is_purchase||matches!(&result,Response::InsufficientCoins{..});
    let quote=if let Response::ShopQuote(s)=&result{Some(s.clone())}else{None};
    let outcome=TRACKER.with_borrow_mut(|t|{
        if needs_quote{SHOP.with_borrow(|q|t.apply_with_shop(message,key,result,q.as_ref()))}
        else{t.apply(message,key,result)}
    });
    if is_purchase&&outcome=="event accepted"{
        SHOP.set(None);MODEL_CACHE.set(None);SHOP_STATUS.set("Purchase verified; refresh shop for next quote");
    }
    if outcome=="shop observed; not imported" {
        if let Some(q)=quote{
            // The legacy quote slot still follows the original validation
            // rules. The reference models retain a separate conflict latch.
            let mut evidence=SHOP_EVIDENCE.get();
            TRACKER.with_borrow(|t|evidence.observe(t.state.as_ref().filter(|_|t.stale.is_none()),&q));
            SHOP_EVIDENCE.set(evidence);
            let valid=TRACKER.with_borrow(|t|t.stale.is_none()&&t.state.as_ref().is_some_and(|s|q.input(s).is_some()&&q.coins==s.coins));
            if valid{update_history(me,|h|h.observe_shop(&q,message,now()));}
            SHOP.set(if valid{Some(q)}else{None});
            SHOP_STATUS.set(if valid{"Validated shop quote"}else{"Shop differs from stats; refresh both"});
            // Identical validated model inputs can reuse results; changed
            // input (including coins/inventory/offers) misses the cache.
            if !valid{MODEL_CACHE.set(None);PLANNER.with_borrow_mut(|w|w.clear());}
        }
    }
    if TRACKER.with_borrow(|t|t.stale.is_some()) {
        SHOP.set(None);MODEL_CACHE.set(None);PLANNER.with_borrow_mut(|w|w.clear());SHOP_STATUS.set("State stale; refresh stats and shop");
    }else if outcome=="stats accepted"{
        let valid=SHOP.with_borrow(|q|q.as_ref().is_some_and(|q|TRACKER.with_borrow(|t|t.state.as_ref().is_some_and(|s|q.input(s).is_some()))));
        if !valid{SHOP.set(None);MODEL_CACHE.set(None);SHOP_STATUS.set("Waiting for fresh shop");}
    }
    let receipt=now();
    if matches!(outcome,"stats accepted"|"event accepted"){
        let mut freshness=FRESHNESS.get();freshness.observe(outcome,receipt);FRESHNESS.set(freshness);
        let mut span=OBSERVATION_SPAN.get();
        span.observe(TRACKER.with_borrow(|t|t.segment),outcome,receipt);
        OBSERVATION_SPAN.set(span);
        persist(me,message,receipt);
    }
    if let Some(event)=event{persist_journal(me,event,outcome,message,receipt);}
    planner_observe();
    if outcome!="duplicate" {write(Level::Info,&format!("Snowball {VERSION}: {command}: {outcome}"));}
    bridge::classify(bridge_protocol::Command::from_name(&command),parsed,outcome)
}
fn cell(parent:&Node,value:&str,style:TextStyle,color:Option<u32>)->Result<(),String>{
    let c=column()?;text(&c,value,style,color)?;parent.insert(&c,None);Ok(())
}
fn inventory_bar(parent:&Node,value:u32,max:u32)->Result<(),String>{
    fractional_bar(parent,value,max,max.min(10))
}
fn fractional_bar(parent:&Node,value:u32,max:u32,slots:u32)->Result<(),String>{
    let r=node(Hook::Static,Component::Row(stack(Space::None,Align::Center,false)))?;
    for i in 0..slots{
        let fill=inventory_fill(value,max,slots,i);
        let svg=segment_svg(fill);
        r.insert(&node(Hook::Static,Component::Icon(Icon::Svg(svg)))?,None);
    }
    parent.insert(&r,None);Ok(())
}
fn chart_size_button(root:&Node,size:PlotSize,is_text:bool)->Result<(),String>{
    let controls=row()?;
    for (tag,label,active) in [(Hook::ChartSizeToggle,"Wide",!is_text&&size==PlotSize::Wide),(Hook::ChartCompact,"Compact",!is_text&&size==PlotSize::Compact),(Hook::ChartTextToggle,"Text",is_text)]{
        controls.insert(&node(tag,button(label,active))?,None);
    }
    root.insert(&controls,None);
    if is_text{text(root,"Text charts · approximate resolution",TextStyle::Muted,None)?;}
    else{text(root,"SVG may disappear during long sessions. Switch to Text if blank.",TextStyle::Muted,Some(GOLD))?;}
    Ok(())
}
/// The renderer fixes each SVG icon at 20px, so compose a bounded tile grid.
/// Zero gap in both axes; host layout/seams still require live verification.
fn plot_grid(parent:&Node,size:PlotSize,mut tile:impl FnMut(u32,u32)->String)->Result<(),String>{
    let chart=node(Hook::Static,Component::Column(stack(Space::None,Align::Start,false)))?;
    for y in 0..size.rows(){
        let row=node(Hook::Static,Component::Row(stack(Space::None,Align::Center,false)))?;
        for x in 0..size.columns(){
            let svg=format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">{}</svg>"#,tile(x,y));
            row.insert(&node(Hook::Static,Component::Icon(Icon::Svg(svg)))?,None);
        }
        chart.insert(&row,None);
    }
    parent.insert(&chart,None);Ok(())
}
fn trend(parent:&Node,rows:&[Snapshot],rank:usize,lo:i64,hi:i64,size:PlotSize,is_text:bool)->Result<(),String>{
    let points=trend_coords(rows,rank,lo,hi,size);
    if is_text{
        let (cols,lines)=match size{PlotSize::Compact=>(42,3),PlotSize::Wide=>(42,4)};
        let graph=chart_text::render(std::slice::from_ref(&points),(size.width(),size.height()),cols,lines);
        text(parent,&graph,TextStyle::Code,None)
    }else{
        plot_grid(parent,size,|x,y|format!(r#"<path d="{}" stroke="currentColor" stroke-width="2" stroke-linecap="round" fill="none"/>"#,tile_path(&points,size,x,y)))
    }
}
const METRIC_TABS:[(Hook,Metric);3]=[(Hook::BoardHits,Metric::Hits),(Hook::BoardCoins,Metric::Coins),(Hook::BoardPelted,Metric::Pelted)];
const WINDOW_TABS:[(Hook,Window);5]=[(Hook::Board15m,Window::ALL[0]),(Hook::Board1h,Window::ALL[1]),(Hook::Board6h,Window::ALL[2]),(Hook::Board24h,Window::ALL[3]),(Hook::BoardAll,Window::ALL[4])];
#[derive(Clone,Copy,PartialEq,Eq)]
enum HistoryKind{Journal,Rank,Archive}
impl HistoryKind{
    fn page(self)->usize{match self{Self::Journal=>JOURNAL_PAGE.get(),Self::Rank=>RANK_PAGE.get(),Self::Archive=>ARCHIVE_PAGE.get()}}
    fn set(self,index:usize){match self{Self::Journal=>JOURNAL_PAGE.set(index),Self::Rank=>RANK_PAGE.set(index),Self::Archive=>ARCHIVE_PAGE.set(index)}}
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
    if p.total==0{return Ok(());}
    let controls=row()?;
    text(&controls,&lf!("Page {} / {} · {}–{} of {}","Стр. {} / {} · {}–{} из {}",p.index+1,p.pages,p.start+1,p.end,p.total),TextStyle::Label,Some(ICE))?;
    if p.pages>1{
        for (i,(tag,label)) in kind.hooks().into_iter().zip(["Newest","Newer","Older","Oldest"]).enumerate(){
            // The desktop host may not visually distinguish disabled buttons.
            // Only offer valid moves; page handlers still clamp stale requests.
            let disabled=if i<2{p.index==0}else{p.index+1==p.pages};
            if !disabled{controls.insert(&node(tag,button(label,false))?,None);}
        }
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
fn journal_count(j:&Journal)->usize{let f=JOURNAL_FILTER.get();j.entries.iter().filter(|r|f.matches(r.event)).count()}
fn archive_count(a:&Archive)->usize{let only=ARCHIVE_THROWS.get();a.records.iter().filter(|r|!only||r.has_throws()).count()}
fn rank_count(metric:Metric)->usize{
    if metric==Metric::Hits{HISTORY.with_borrow(|h|h.as_ref().map_or(0,|h|h.ranks.len()))}
    else{EXTRA_RANK.with_borrow(|h|h[metric.index()-1].as_ref().map_or(0,|h|h.ranks.len()))}
}
fn move_history(tag:Hook)->Result<(),String>{
    // Do not apply a queued body action to a different account.
    let previous=ACCOUNT.with_borrow(|a|*a);
    let account=sync_account();
    let screen=PAGE.with_borrow(|p|p.as_ref().map(|p|p.screen));
    if account!=previous{return if let Some(screen)=screen{update(screen)}else{Ok(())};}
    if account.is_none(){return Ok(());}
    let kind=match screen{
        Some(Hook::Leaderboard) if BOARD_SECTION.with_borrow(|s|*s==BoardSection::History)=>HistoryKind::Rank,
        Some(Hook::Session) if SESSION_SECTION.with_borrow(|s|*s==SessionSection::Journal)=>HistoryKind::Journal,
        Some(Hook::Session) if SESSION_SECTION.with_borrow(|s|*s==SessionSection::Review)=>HistoryKind::Archive,
        _=>return Ok(()),
    };
    let Some(i)=kind.hooks().iter().position(|&h|h==tag)else{return Ok(());};
    let total=match kind{
        HistoryKind::Journal=>JOURNAL.with_borrow(|j|j.as_ref().map_or(0,journal_count)),
        HistoryKind::Rank=>rank_count(BOARD_METRIC.with_borrow(|m|*m)),
        HistoryKind::Archive=>ARCHIVE.with_borrow(|a|a.as_ref().map_or(0,archive_count)),
    };
    let current=kind.slice(total);
    let p=current.moved([ui_state::PageMove::Newest,ui_state::PageMove::Newer,ui_state::PageMove::Older,ui_state::PageMove::Oldest][i]);
    if p.index==current.index{return Ok(());}
    kind.set(p.index);
    update(screen.expect("active history"))
}
fn rank_history_view(root:&Node,metric:Metric)->Result<(),String>{
    let kind=HistoryKind::Rank;
    text(root,"My rank history",TextStyle::Heading,Some(ICE))?;
    let rows=if metric==Metric::Hits{
        HISTORY.with_borrow(|h|h.as_ref().map(|h|h.ranks.clone()).unwrap_or_default())
    }else{
        EXTRA_RANK.with_borrow(|h|h[metric.index()-1].as_ref().map(|h|h.ranks.clone()).unwrap_or_default())
    };
    let p=kind.slice(rows.len());
    if rows.is_empty(){
        let status=if metric==Metric::Hits{HISTORY_STATUS.with_borrow(|s|*s)}else{EXTRA_RANK_STATUS.with_borrow(|s|s[metric.index()-1])};
        text(root,status,TextStyle::Muted,None)?;
        text(root,if ui_state::storage_count_known(status){"No saved personal rank in this category yet. Run /leaderboard for yourself."}else{"Saved personal rank history unavailable."},TextStyle::Muted,None)?;return Ok(());
    }
    if let Some(s)=history::rank_summary(&rows){
        let last=format!("#{}",s.last);let best=format!("#{}",s.best);let worst=format!("#{}",s.worst);
        let change=s.change.map_or("—".to_owned(),|v|if v==0{"0".into()}else{format!("{v:+}")});
        grid_metrics(root,4,&[("LAST OBSERVED",&last,ICE),("BEST OBSERVED",&best,GREEN),("WORST OBSERVED",&worst,GOLD),("RANK CHANGE",&change,match s.change{Some(v) if v>0=>GREEN,Some(v) if v<0=>GOLD,_=>ICE})])?;
        text(root,&lf!("{} retained observations · + means improved rank","Сохранено наблюдений: {} · плюс означает улучшение места",rows.len()),TextStyle::Muted,None)?;
    }
    let table=grid_node(4)?;
    for label in ["OBSERVED UTC","RANK",metric.label(),"RANK CHANGE"]{cell(&table,label,TextStyle::Label,None)?;}
    for (offset,r) in p.newest_first(&rows).enumerate(){
        let index=rows.len()-1-p.start-offset;
        let change=index.checked_sub(1).map(|k|i64::from(rows[k].rank)-i64::from(r.rank));
        cell(&table,&utc(r.time),TextStyle::Body,None)?;
        cell(&table,&format!("#{}",r.rank),TextStyle::Body,Some(ICE))?;
        cell(&table,&r.hits.to_string(),TextStyle::Body,None)?;
        cell(&table,&change.map_or("—".to_owned(),|v|if v==0{"0".into()}else{format!("{v:+}")}),TextStyle::Body,match change{Some(v) if v>0=>Some(GREEN),Some(v) if v<0=>Some(GOLD),_=>None})?;
    }
    history_controls(root,kind,p)?;
    root.insert(&table,None);text(root,"Historical personal responses · newest first. Refresh may shift rows as new observations arrive.",TextStyle::Muted,None)?;Ok(())
}
fn receipt_label(time:u64,clock:u64)->String{
    match clock.checked_sub(time){
        Some(age)=>lf!("{} · {} ago","{} · {} назад",utc(time),display_span(age)),
        None=>lf!("{} · receipt ahead of local clock","{} · получение позже местных часов",utc(time)),
    }
}
fn personal_rank_view(root:&Node,metric:Metric,latest:Option<u64>)->Result<(),String>{
    let live=PERSONAL.with_borrow(|p|p[metric.index()].clone());
    let saved=if metric==Metric::Hits{
        HISTORY.with_borrow(|h|h.as_ref().and_then(|h|h.ranks.last()).cloned())
    }else{
        EXTRA_RANK.with_borrow(|h|h[metric.index()-1].as_ref().and_then(|h|h.ranks.last()).cloned())
    };
    if let Some((r,current))=display_rank(live.as_ref(),saved.as_ref(),latest){
        let rank=format!("#{}",r.rank);let score=r.hits.to_string();
        grid(root,&[(if current{"YOUR RANK"}else{"YOUR RANK · HISTORICAL"},&rank,if current{ICE}else{GOLD}),(metric.label(),&score,if current{GREEN}else{GOLD})])?;
        let receipt=if BOARD_DETAILS.get(){receipt_label(r.time,now())}else{now().checked_sub(r.time).map_or_else(||tr("Receipt time is ahead of local clock").to_owned(),|ms|lf!("{} ago","{} назад",display_span(ms)))};
        text(root,&format!("{} · {}",tr(if current{"From latest observed own response"}else{"Last known own rank; not verified for current table"}),receipt),TextStyle::Muted,None)?;
    }else{text(root,"Your rank unavailable until an own leaderboard response in this category is observed.",TextStyle::Muted,None)?;}
    Ok(())
}
fn board_methodology(root:&Node,trends:bool)->Result<(),String>{
    text(root,"Position scores, not individual player trajectories.",TextStyle::Muted,None)?;
    if BOARD_DETAILS.get(){
        if trends{text(root,"Lines connect retained observations; intermediate values are not measured. Window ends at last receipt.",TextStyle::Muted,None)?;}
        text(root,"Position totals, not individual player trajectories. Coins are balance, not lifetime earnings. Dense history is thinned at the retention limit.",TextStyle::Muted,None)?;
    }
    Ok(())
}
fn board_view(root:&Node)->Result<(),String>{
    let metric=BOARD_METRIC.with_borrow(|m|*m);
    let window=BOARD_WINDOW.with_borrow(|w|*w);
    let section=BOARD_SECTION.with_borrow(|v|*v);
    if section==BoardSection::History{return rank_history_view(root,metric);}
    text(root,metric.title(),TextStyle::Heading,Some(ICE))?;
    // Cheap immutable render snapshot; no RefCell borrow across host UI calls.
    let b=BOARD.with_borrow(|b|b[metric.index()].as_ref().map(Rc::clone));
    let status=BOARD_STATUS.with_borrow(|s|s[metric.index()]);
    let Some(b)=b else{text(root,status,TextStyle::Body,Some(GOLD))?;if section==BoardSection::Scores{personal_rank_view(root,metric,None)?;}return Ok(());};
    let Some(last)=b.rows.last() else{text(root,status,TextStyle::Muted,None)?;text(root,"Waiting for a public leaderboard response in this category. Refresh redraws local data only.",TextStyle::Body,None)?;if section==BoardSection::Scores{personal_rank_view(root,metric,None)?;}return Ok(());};
    let age=now().checked_sub(last.time).map_or_else(||tr("Receipt time is ahead of local clock").to_owned(),|ms|lf!("Received {} ago","Получено {} назад",display_span(ms)));
    text(root,&age,TextStyle::Muted,None)?;
    if BOARD_DETAILS.get(){text(root,&lf!("{} · {} / {} snapshots","{} · {} / {} снимков",utc(last.time),b.rows.len(),board::LIMIT),TextStyle::Muted,None)?;}
    let rows=window_rows(&b.rows,window);
    let first=rows.first().filter(|s|s.time<last.time);
    if let Some(first)=first{
        let span=last.time-first.time;
        let details=BOARD_DETAILS.get();
        let coverage=match window.millis(){
            Some(ms) if span<ms&&(details||ms-span>=60_000)=>" · partial coverage",
            Some(ms) if span>ms&&(details||span-ms>=60_000)=>" · baseline older than requested window",
            _=>"",
        };
        let duration=if details{locale::precise_duration(PREFERENCES.get().language,span)}else{display_span(span)};
        text(root,&lf!("{} window · actual {}{}","Период {} · фактически {}{}",tr(window.label()),duration,tr(coverage)),TextStyle::Muted,None)?;
        if details{text(root,&lf!("Baseline: {}","База: {}",utc(first.time)),TextStyle::Muted,None)?;}
    }else{text(root,"Not enough distinct timestamps for changes in this window.",TextStyle::Muted,None)?;}
    if metric==Metric::Coins{text(root,"Coins are current balances, not lifetime earnings.",TextStyle::Muted,None)?;}
    text(root,"Window ends at last receipt.",TextStyle::Muted,None)?;
    if section==BoardSection::Trends{
    if let Some(first)=first{
        divider(root)?;text(root,"Score trends",TextStyle::Heading,Some(ICE))?;
        let (size,is_text)=TREND_CHART.get();chart_size_button(root,size,is_text)?;
        let ranks=[0,1,2,4,9];let (lo,hi)=trend_range(rows,&ranks);
        text(root,&lf!("Shared scale: {lo:+} to {hi:+} {}","Общая шкала: {lo:+}…{hi:+} {}",tr(metric.unit())),TextStyle::Label,Some(ICE))?;
        let scope=lf!("Elapsed: 0 → {} · {} observations","Время: 0 → {} · наблюдений: {}",display_span(last.time-first.time),rows.len());
        text(root,&scope,TextStyle::Muted,None)?;
        let plots=grid_node(if size==PlotSize::Wide&&!is_text{2}else{1})?;
        for i in ranks{
            let panel=compact_column()?;
            let d=i64::from(last.scores[i])-i64::from(first.scores[i]);
            text(&panel,&format!("#{} · {} {}",i+1,signed_ui(d),tr(metric.unit())),TextStyle::Label,Some(if d>0{GREEN}else if d<0{GOLD}else{ICE}))?;
            trend(&panel,rows,i,lo,hi,size,is_text)?;
            plots.insert(&panel,None);
        }
        // Keep the odd final tiled chart at the same width; no technical text in the grid.
        if size==PlotSize::Wide&&!is_text{plots.insert(&compact_column()?,None);}
        root.insert(&plots,None);
    }
        board_methodology(root,true)?;
        return Ok(());
    }
    personal_rank_view(root,metric,Some(last.id))?;
    divider(root)?;
    let table=grid_node(4)?;
    for label in ["RANK",metric.label(),"RELATIVE SCORE","CHANGE"]{cell(&table,label,TextStyle::Label,None)?;}
    for (i,n) in last.scores.iter().enumerate(){
        cell(&table,&format!("#{:02}",i+1),TextStyle::Body,Some(if i==0{GOLD}else{ICE}))?;
        cell(&table,&grouped(u128::from(*n)),TextStyle::Heading,None)?;
        let c=metric_column()?;fractional_bar(&c,*n,last.scores[0],5)?;table.insert(&c,None);
        let d=first.map(|p|i64::from(*n)-i64::from(p.scores[i]));
        cell(&table,&d.map_or("—".to_owned(),signed_ui),TextStyle::Body,match d{Some(v) if v>0=>Some(GREEN),Some(v) if v<0=>Some(GOLD),_=>None})?;
    }
    root.insert(&table,None);divider(root)?;
    board_methodology(root,false)?;
    if BOARD_DETAILS.get(){text(root,status,TextStyle::Muted,None)?;}Ok(())
}
fn remaining_view(root:&Node,t:&TrackerView)->Result<(),String>{
    text(root,"Road to MAX",TextStyle::Heading,Some(ICE))?;
    let Some(s)=t.state.as_ref().filter(|_|t.stale.is_none()) else{
        text(root,"Fresh stats required for remaining cost.",TextStyle::Muted,None)?;
        return Ok(());
    };
    let q=SHOP.with_borrow(Clone::clone);
    let result=SHOP_EVIDENCE.get().check().and_then(|_|HISTORY.with_borrow(|h|{
        let account=ACCOUNT.with_borrow(|a|*a);
        let quotes=h.as_ref().filter(|h|Some(h.account)==account).map(|h|h.quotes.as_slice()).unwrap_or(&[]);
        catalog::remaining(s,q.as_ref(),quotes)
    }));
    let r=match result{
        Ok(r)=>r,
        Err(e)=>{
            let reason=match e{
                catalog::RemainingError::Caps=>tr("Upgrade caps differ from reference.").to_owned(),
                catalog::RemainingError::Effects=>tr("Current effects differ from reference.").to_owned(),
                catalog::RemainingError::ShopMismatch=>tr("Shop no longer matches stats. Refresh both.").to_owned(),
            catalog::RemainingError::ShopBalanceMismatch=>tr("Shop balance differs from stats. Refresh stats and shop.").to_owned(),
            catalog::RemainingError::ShopNeedsStats=>tr("Shop could not be verified. Refresh stats and shop.").to_owned(),
                catalog::RemainingError::RemainingConflict{index,level}=>lf!(
                    "{} Lv {} differs from reference.","{} ур. {} отличается от справочника.",tr(NAMES[index]),level),
            };
            text(root,"Full upgrade estimate unavailable.",TextStyle::Body,Some(GOLD))?;
            text(root,&reason,TextStyle::Muted,None)?;
            return Ok(());
        }
    };
    let count=r.count();
    text(root,&lf!("{} / 30 levels completed","{} / 30 уровней куплено",30-count),TextStyle::Label,Some(ICE))?;
    segments(root,30-count,30,10)?;
    if count==0{
        text(root,"All upgrades maxed.",TextStyle::Body,Some(GREEN))?;
        return Ok(());
    }
    let table=grid_node(3)?;
    for label in ["UPGRADE","LEVELS LEFT","PRICE (COINS)"]{cell(&table,label,TextStyle::Label,None)?;}
    for i in 0..4{
        cell(&table,NAMES[i],TextStyle::Body,Some(ICE))?;
        cell(&table,&r.levels[i].to_string(),TextStyle::Body,None)?;
        cell(&table,&grouped(u128::from(r.costs[i])),TextStyle::Body,Some(GOLD))?;
    }
    root.insert(&table,None);
    text(root,&lf!("Estimated remaining cost: {} coins","Остаточная стоимость: ≈ {} монет",grouped(u128::from(r.total))),TextStyle::Heading,Some(GOLD))?;
    text(root,&lf!("Balance: {} coins","Баланс: {} монет",grouped(u128::from(s.coins))),TextStyle::Body,None)?;
    if r.missing==0{
        text(root,"Balance covers the estimated remaining cost.",TextStyle::Body,Some(GREEN))?;
    }else{
        text(root,&lf!("Estimated additional coins needed: {}","Примерно не хватает: {} монет",grouped(u128::from(r.missing))),TextStyle::Body,Some(GOLD))?;
    }
    text(root,&lf!("{} reference · {} saved · {} matching shop","{} справочных · {} сохранённых · {} из магазина",r.reference_count,r.saved_count,r.shop_count),TextStyle::Muted,None)?;
    text(root,"Reference estimate, not a guarantee of future prices.",TextStyle::Muted,None)?;
    if !r.shovel_checked{
        text(root,"Shovel yield assumed from level; no matching shop.",TextStyle::Muted,None)?;
    }
    if !ui_state::storage_count_known(HISTORY_STATUS.with_borrow(|s|*s)){
        text(root,"Saved catalog unavailable.",TextStyle::Muted,None)?;
    }
    Ok(())
}
fn catalog_view(root:&Node,t:&TrackerView)->Result<(),String>{
    let quotes=HISTORY.with_borrow(|h|h.as_ref().map(|h|h.quotes.clone()).unwrap_or_default());
    let q=SHOP.with_borrow(Clone::clone);
    let matching=q.as_ref().zip(t.state.as_ref().filter(|_|t.stale.is_none()));
    let rows=catalog::rows(&quotes,matching);
    remaining_view(root,t)?;
    divider(root)?;
    text(root,"Upgrade catalog",TextStyle::Heading,Some(ICE))?;
    text(root,&lf!("Reference snapshot: {} · 30 levels","Справочник от {} · 30 уровней",catalog::REFERENCE_DATE),TextStyle::Muted,None)?;
    let reference_count=rows.iter().filter(|r|r.source==catalog::Source::Reference).count();
    let differences=rows.iter().filter(|r|r.differs).count();
    text(root,&lf!("{} reference · {} observed","{} справочных · {} наблюдаемых",reference_count,rows.len()-reference_count),TextStyle::Label,None)?;
    if differences>0{
        text(root,&lf!("{} observed rows differ from reference.","{} наблюдаемых строк отличаются от справочника.",differences),TextStyle::Body,Some(GOLD))?;
    }
    let status=HISTORY_STATUS.with_borrow(|s|*s);
    if !ui_state::storage_count_known(status){
        text(root,"Saved catalog unavailable.",TextStyle::Muted,None)?;
    }
    for index in 0..4{
        if index>0{divider(root)?;}
        text(root,NAMES[index],TextStyle::Heading,Some(ICE))?;
        let table=grid_node(2)?;
        for label in ["LEVEL / EFFECT","PRICE / SOURCE"]{cell(&table,label,TextStyle::Label,None)?;}
        for r in rows.iter().filter(|r|r.value.index==index){
            let v=r.value;
            let effect=compact_column()?;
            text(&effect,&lf!("Lv {}","Ур. {}",v.level),TextStyle::Body,Some(ICE))?;
            text(&effect,&effect_change(v.index,v.from,v.to),TextStyle::Body,None)?;
            table.insert(&effect,None);
            let price=compact_column()?;
            text(&price,&lf!("{} coins","{} монет",grouped(u128::from(v.cost))),TextStyle::Body,Some(GOLD))?;
            let source=match r.source{
                catalog::Source::Reference=>tr("Reference").to_owned(),
                catalog::Source::MatchingShop=>tr("Matching shop").to_owned(),
                catalog::Source::Saved{time}=>{
                    let stamp=utc(time);
                    lf!("Saved · {stamp}","Сохранено · {stamp}")
                }
            };
            let source=if r.differs{lf!("{source} · differs","{source} · отличие")}else{source};
            text(&price,&source,TextStyle::Muted,if r.differs{Some(GOLD)}else{None})?;
            table.insert(&price,None);
        }
        root.insert(&table,None);
    }
    text(root,"Matching shop first, then saved quotes, then reference. Prices may change.",TextStyle::Muted,None)?;
    if ECONOMY_DETAILS.get(){
        text(root,"Saved times are receipts, not purchases. Reference rows are not live offers or journal entries.",TextStyle::Muted,None)?;
        text(root,"The existing comparison and simulation still use validated next-level offers only.",TextStyle::Muted,None)?;
    }
    Ok(())
}
fn economy_delta_cell(parent:&Node,value:i64,best:Option<i64>)->Result<(),String>{
    let mut label=decimal_ui(ui_state::delta_label(value));
    if best==Some(value){label.push_str(" ★");}
    cell(parent,&label,TextStyle::Body,Some(if value>0{GREEN}else if value<0{GOLD}else{ICE}))
}
fn planner_context(t:&TrackerView)->Result<planner::Context,planner::ContextError>{
    let account=ACCOUNT.with_borrow(|a|*a).ok_or(planner::ContextError::NoAccount)?;
    let scope=planner::Scope{account,epoch:ACTION_EPOCH.get().account};
    SHOP.with_borrow(|q|HISTORY.with_borrow(|h|{
        let quotes=h.as_ref().filter(|h|h.account==account).map(|h|h.quotes.as_slice()).unwrap_or(&[]);
        let saved_available=h.as_ref().is_some_and(|h|h.account==account)&&
            ui_state::storage_count_known(HISTORY_STATUS.with_borrow(|s|*s));
        planner::Context::from_evidence(scope,t,q.as_ref(),quotes,PLANNER_SETTINGS.get(),
            SHOP_EVIDENCE.get(),saved_available)
    }))
}
// No new heavy work or automatic redraw on gateway events. Discard invalid
// evidence even with the panel closed; retain valid same-account snapshots.
fn perf_begin()->Option<(u64,u64)>{
    PERF_ENABLED.get().then(||(now(),ACTION_EPOCH.get().account))
}
fn perf_end(ticket:Option<(u64,u64)>,metric:performance::Metric,ok:bool,actions:u64){
    if let Some((start,epoch))=ticket{
        if PERF_ENABLED.get()&&epoch==ACTION_EPOCH.get().account{
            let end=now();
            PERF.with_borrow_mut(|r|r.record(metric,start,end,ok,actions));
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
    if !PLANNER.with_borrow(|w|w.has_snapshot()){return;}
    let ticket=perf_begin();
    let c=TRACKER.with_borrow(|t|planner_context(&t.view())).ok();
    PLANNER.with_borrow_mut(|w|w.observe(c.as_ref()));
    // A revalidation that clears invalid evidence still completed its work.
    perf_end(ticket,performance::Metric::Revalidate,true,0);
}
fn planner_reason(e:planner::ContextError)->String{
    use planner::ContextError::*;
    match e{
        NoAccount=>tr("Waiting for account").to_owned(),
        NoFreshStats=>tr("Run /stats with no target, then press Refresh.").to_owned(),
        Reference(e)=>match e{
            catalog::RemainingError::Caps=>tr("Upgrade caps differ from reference.").to_owned(),
            catalog::RemainingError::Effects=>tr("Current effects differ from reference.").to_owned(),
            catalog::RemainingError::ShopMismatch=>tr("Shop no longer matches stats. Refresh both.").to_owned(),
            catalog::RemainingError::ShopBalanceMismatch=>tr("Shop balance differs from stats. Refresh stats and shop.").to_owned(),
            catalog::RemainingError::ShopNeedsStats=>tr("Shop could not be verified. Refresh stats and shop.").to_owned(),
            catalog::RemainingError::RemainingConflict{index,level}=>lf!(
                "{} Lv {} differs from reference.","{} ур. {} отличается от справочника.",tr(NAMES[index]),level),
        }
    }
}
fn planner_button(parent:&Node,tag:Hook,label:&str,active:bool,disabled:bool)->Result<(),String>{
    let mut component=button(label,active&&!disabled);
    if let Component::Button(b)=&mut component{b.disabled=disabled;}
    parent.insert(&node(tag,component)?,None);Ok(())
}
fn collect_policy_label(policy:progression::CollectPolicy)->&'static str{
    match policy{
        progression::CollectPolicy::AnySpace=>"Any space",
        progression::CollectPolicy::FullYield=>"Full yield",
    }
}
fn collect_policy_summary(root:&Node,policy:progression::CollectPolicy)->Result<(),String>{
    text(root,&lf!("Collect policy: {}","Правило сбора: {}",tr(collect_policy_label(policy))),TextStyle::Muted,None)
}
fn collect_policy_controls(root:&Node,policy:progression::CollectPolicy,any:Hook,full:Hook)->Result<(),String>{
    use progression::CollectPolicy;
    let controls=row()?;
    text(&controls,"Collect policy",TextStyle::Label,None)?;
    planner_button(&controls,any,"Any space",policy==CollectPolicy::AnySpace,false)?;
    planner_button(&controls,full,"Full yield",policy==CollectPolicy::FullYield,false)?;
    root.insert(&controls,None);
    text(root,match policy{
        CollectPolicy::AnySpace=>"Collect whenever any space is available (legacy).",
        CollectPolicy::FullYield=>"Collect when the full available shovel yield fits.",
    },TextStyle::Muted,None)?;
    Ok(())
}
/// Use direct sibling rows, not columns containing wrapping rows inside
/// another wrapping row. The latter overlapped subsequent controls in
/// Phoenix during dev.17 host acceptance (H04).
fn scenario_stepper(parent:&Node,label:&str,value:&str,down:Hook,up:Hook,min:bool,max:bool)->Result<(),String>{
    let controls=row()?;
    text(&controls,label,TextStyle::Label,None)?;
    planner_button(&controls,down,"−",false,min)?;
    text(&controls,value,TextStyle::Body,Some(ICE))?;
    planner_button(&controls,up,"+",false,max)?;
    parent.insert(&controls,None);
    Ok(())
}
fn scenario_controls(root:&Node,interval:u32,horizon:u32,interval_down:Hook,interval_up:Hook,
    horizon_down:Hook,horizon_up:Hook,min_horizon:u32,max_horizon:u32)->Result<(),String>{
    scenario_stepper(root,"Throw interval",&lf!("{}s","{} с",interval),
        interval_down,interval_up,interval<=OBSERVED_THROW_COOLDOWN,interval>=MAX_INTERVAL)?;
    scenario_stepper(root,"Planning horizon",&display_span(u64::from(horizon)*1000),
        horizon_down,horizon_up,horizon==min_horizon,horizon==max_horizon)?;
    Ok(())
}
fn planner_snapshot(root:&Node,c:planner::Context)->Result<(),String>{
    let start=c.start();let s=c.settings();let levels=start.levels();
    let line=format!("{} · {} · {} · {}",levels[0],levels[1],levels[2],levels[3]);
    text(root,&lf!("Levels (pockets / shovel / aim / mittens): {line}","Уровни (карманы / лопата / меткость / варежки): {line}"),TextStyle::Body,Some(ICE))?;
    text(root,&lf!("Balance: {} · Snowballs: {}","Баланс: {} · Снежки: {}",grouped(u128::from(start.coins())),start.balls()),TextStyle::Body,None)?;
    text(root,&lf!("Interval: {}s · Horizon: {}","Интервал: {} с · Горизонт: {}",s.interval(),display_span(u64::from(s.horizon())*1000)),TextStyle::Body,None)?;
    collect_policy_summary(root,s.collect_policy())?;
    let r=c.remaining();
    text(root,&lf!("{} reference · {} saved · {} matching shop","{} справочных · {} сохранённых · {} из магазина",r.reference_count,r.saved_count,r.shop_count),TextStyle::Muted,None)?;
    if !r.shovel_checked{text(root,"Shovel yield assumed from level; no matching shop.",TextStyle::Muted,None)?;}
    if !c.saved_available(){text(root,"Saved catalog unavailable; reference estimate may miss changes.",TextStyle::Muted,Some(GOLD))?;}
    Ok(())
}
fn planner_goal_description(o:optimizer::Objective)->&'static str{
    use optimizer::Objective;
    match o{
        Objective::Hits=>"Maximize hits over the horizon; ending balance breaks ties.",
        Objective::Coins=>"Maximize ending balance after upgrade costs, not gross earnings.",
        Objective::FastestMax=>"Prefer more MAX completions, then shorter time; if none complete, reduce the funding deficit.",
    }
}
fn planner_plan_summary(root:&Node,c:planner::Context,r:&optimizer::SearchResult)->Result<(),String>{
    let summary=planner::plan_summary(c.start(),&r.plan).map_err(|_|"Invalid cached planner sequence".to_owned())?;
    text(root,&lf!("Plan: {} of {} remaining levels · listed cost {} coins",
        "План: {} из {} оставшихся уровней · стоимость {} монет",
        summary.planned,summary.planned+summary.omitted,grouped(u128::from(summary.planned_cost))),TextStyle::Body,Some(ICE))?;
    if summary.omitted>0{
        text(root,&lf!("{} levels omitted; this fixed plan cannot reach MAX.",
            "Не включено уровней: {}. Этот фиксированный план не достигает MAX.",summary.omitted),TextStyle::Body,Some(GOLD))?;
        text(root,"A longer horizon or a different goal may select a different plan.",TextStyle::Muted,None)?;
    }else if summary.planned>0{
        text(root,"All levels included; affordability and time can still stop purchases.",TextStyle::Muted,None)?;
    }
    text(root,"Listed plan cost is not necessarily the amount spent within the horizon.",TextStyle::Muted,None)?;
    Ok(())
}
fn planner_result(root:&Node,c:planner::Context,r:&optimizer::SearchResult)->Result<(),String>{
    use optimizer::Objective;
    let a=r.held_out;let b=r.held_out_baseline;
    let mean=|sum:u64,n:u32|decimal_ui(format!("{:.1}",sum as f64/f64::from(n.max(1))));
    let table=grid_node(3)?;
    for label in ["MODEL","PLAN","NO PURCHASES"]{cell(&table,label,TextStyle::Label,None)?;}
    for (label,x,y) in [
        ("Mean hits",mean(a.hits,a.samples),mean(b.hits,b.samples)),
        ("Mean ending coins",mean(a.coins,a.samples),mean(b.coins,b.samples)),
        ("MAX reached",format!("{}/{}",a.completed,a.samples),format!("{}/{}",b.completed,b.samples)),
        ("Mean remaining deficit",mean(a.deficit,a.samples),mean(b.deficit,b.samples)),
    ]{
        cell(&table,label,TextStyle::Body,None)?;
        cell(&table,&x,TextStyle::Body,Some(ICE))?;
        cell(&table,&y,TextStyle::Body,None)?;
    }
    if r.objective==Objective::FastestMax{
        cell(&table,"Mean MAX time (completed only)",TextStyle::Body,None)?;
        for v in [a,b]{
            let time=planner::completed_mean(v,c.settings().horizon()).map(|s|planner_time(Some(s)))
                .unwrap_or_else(||"—".to_owned());
            cell(&table,&time,TextStyle::Body,Some(ICE))?;
        }
    }
    text(root,"Plan vs no purchases · independent 16 runs",TextStyle::Label,None)?;
    root.insert(&table,None);
    text(root,"Ending balance includes starting coins and subtracts purchases. Funding deficit is remaining upgrade cost minus balance, floored at zero.",TextStyle::Muted,None)?;
    if r.objective==Objective::FastestMax{
        text(root,"MAX time mean includes only completed runs; compare completion counts as well.",TextStyle::Muted,None)?;
        if r.training.completed==0{
            text(root,"No training run reached MAX; the search selected a funding-deficit fallback.",TextStyle::Body,Some(GOLD))?;
        }
    }
    if planner::validation_weaker(r){
        text(root,"The selected plan underperforms the no-purchase baseline on the evaluated goal. No reselection on validation runs.",TextStyle::Body,Some(GOLD))?;
    }
    if r.objective==Objective::FastestMax&&a.completed==0{
        text(root,"MAX not reached in validation runs.",TextStyle::Body,Some(GOLD))?;
    }
    let steps=planner::plan_steps(c.start(),&r.plan).map_err(|_|"Invalid cached planner sequence".to_owned())?;
    planner_plan_summary(root,c,r)?;
    if let Some(first)=steps.first(){
        text(root,&lf!("First planned purchase: {} Lv {} · {} coins","Первая покупка в плане: {} ур. {} · {} монет",
            tr(NAMES[first.index]),first.level,grouped(u128::from(first.cost))),TextStyle::Body,None)?;
    }
    text(root,"Planned purchase order",TextStyle::Heading,Some(ICE))?;
    if steps.is_empty(){text(root,"No purchases selected.",TextStyle::Body,None)?;}
    else{
        let table=grid_node(3)?;
        for label in ["UPGRADE","LEVEL","PRICE (COINS)"]{cell(&table,label,TextStyle::Label,None)?;}
        for (i,s) in steps.iter().enumerate(){
            cell(&table,&format!("{}. {}",i+1,tr(NAMES[s.index])),TextStyle::Body,None)?;
            cell(&table,&s.level.to_string(),TextStyle::Body,Some(ICE))?;
            cell(&table,&grouped(u128::from(s.cost)),TextStyle::Body,Some(GOLD))?;
        }
        root.insert(&table,None);
    }
    text(root,if r.exhaustive_training{"Exact on four search seeds only."}else{"Bounded heuristic, not globally optimal."},TextStyle::Muted,None)?;
    if r.reduced_search{
        text(root,&lf!("Reduced search · beam {} · {} training runs","Сокращённый поиск · ширина {} · {} поисковых прогонов",r.beam_width,r.training.samples),TextStyle::Label,Some(GOLD))?;
        text(root,"Reduced search may find a weaker plan; full horizon and validation unchanged.",TextStyle::Muted,None)?;
    }
    if ECONOMY_DETAILS.get(){
        text(root,&lf!("{} candidates · beam {} · {} training actions","{} вариантов · ширина {} · {} поисковых действий",r.candidates,r.beam_width,grouped(u128::from(r.training_actions))),TextStyle::Muted,None)?;
        text(root,"No forecast of rank or guaranteed rewards.",TextStyle::Muted,None)?;
    }
    Ok(())
}
fn planner_time(t:Option<u32>)->String{
    match t{
        Some(s)=>locale::precise_duration(PREFERENCES.get().language,u64::from(s)*1000),
        None=>tr("Not reached").to_owned(),
    }
}
fn planner_timing_table(root:&Node,rows:&[(&str,forecast::TimingDistribution)])->Result<(),String>{
    let language=PREFERENCES.get().language;
    for (label,t) in rows{
        text(root,label,TextStyle::Body,Some(ICE))?;
        text(root,&lf!("Reached: {}/{} runs","Достигли: {}/{} прогонов",t.reached,t.samples),TextStyle::Muted,None)?;
        let table=grid_node(3)?;
        for label in ["P10","P50","P90"]{cell(&table,label,TextStyle::Label,None)?;}
        for v in planner::timing_values(*t){
            cell(&table,&locale::forecast_quantile(language,v),TextStyle::Body,if v.is_some(){Some(ICE)}else{None})?;
        }
        root.insert(&table,None);
    }
    text(root,"— = not reached by horizon. Times are from scenario start; all runs count.",TextStyle::Muted,None)?;
    text(root,"P10 / P50 / P90 are model outcome quantiles, not confidence intervals.",TextStyle::Muted,None)?;
    Ok(())
}
fn planner_max_result(root:&Node,r:&planner::Results)->Result<(),String>{
    if let Some(strategy)=r.strategy(optimizer::Objective::FastestMax){
        planner_plan_summary(root,r.context(),strategy)?;
        text(root,&lf!("Strategy validation: {}/{} MAX completions","Проверка стратегии: {}/{} достигли MAX",
            strategy.held_out.completed,strategy.held_out.samples),TextStyle::Body,None)?;
    }
    let Some(f)=r.max_forecast()else{
        text(root,"No MAX forecast for this snapshot.",TextStyle::Muted,None)?;return Ok(());
    };
    text(root,"Time to MAX",TextStyle::Heading,Some(ICE))?;
    if !f.plan_can_reach_max{
        text(root,"Selected plan cannot reach MAX: some levels are not included.",TextStyle::Body,Some(GOLD))?;
        text(root,&lf!("Completed: {}/{} model runs","Завершено: {}/{} прогонов",f.timing.reached,f.timing.samples),TextStyle::Body,None)?;
    }else{
        planner_timing_table(root,&[("MAX reached",f.timing)])?;
    }
    text(root,&lf!("Horizon: {} · {} forecast runs","Горизонт: {} · {} прогнозных прогонов",display_span(u64::from(f.horizon)*1000),f.timing.samples),TextStyle::Muted,None)?;
    text(root,"Fixed Fastest MAX plan; no new search or guaranteed completion.",TextStyle::Muted,None)?;
    Ok(())
}
fn planner_payback_result(root:&Node,r:&planner::Results,index:usize)->Result<(),String>{
    let Some(f)=r.payback(index)else{
        text(root,"No payback calculation for this upgrade in this snapshot.",TextStyle::Muted,None)?;return Ok(());
    };
    let u=f.upgrade;
    text(root,&lf!("{} · Lv {} · {} coins","{} · ур. {} · {} монет",tr(NAMES[u.index]),u.level,grouped(u128::from(u.cost))),TextStyle::Heading,Some(ICE))?;
    text(root,&effect_change(u.index,u.from,u.to),TextStyle::Body,None)?;
    planner_timing_table(root,&[("Purchase",f.purchase),("First recovery",f.first_recovery),
        ("Sustained recovery",f.sustained_recovery)])?;
    let mean=|sum:i64|planner::signed_mean(sum,f.purchase.samples)
        .map(|x|decimal_ui(format!("{x:+.1}"))).unwrap_or_else(||"—".to_owned());
    let coins=mean(f.ending_delta_sum);let hits=mean(f.hits_delta_sum);
    grid(root,&[("Mean balance difference",&coins,if f.ending_delta_sum<0{GOLD}else{GREEN}),
        ("Mean hit difference",&hits,if f.hits_delta_sum<0{GOLD}else{GREEN})])?;
    text(root,&lf!("Positive / equal / negative final difference: {} / {} / {}","Итоговая разница + / = / −: {} / {} / {}",f.profitable,f.tied,f.unprofitable),TextStyle::Body,None)?;
    if f.purchase.reached==0{text(root,"Upgrade not purchased in any model run.",TextStyle::Body,Some(GOLD))?;}
    for (label,sum,n) in [
        ("Mean time after purchase to first recovery",f.first_after_purchase_sum,f.first_recovery.reached),
        ("Mean time after purchase to sustained recovery",f.sustained_after_purchase_sum,f.sustained_recovery.reached),
    ]{
        let value=planner::recovered_mean(sum,n).map(|s|planner_time(Some(s)))
            .unwrap_or_else(||"—".to_owned());
        text(root,&lf!("{}: {} ({} recovered runs)","{}: {} (прогонов с возвратом: {})",tr(label),value,n),TextStyle::Body,None)?;
    }
    text(root,"Recovery means are conditional on recovery, not all runs.",TextStyle::Muted,None)?;
    text(root,"An equal ending balance may mean the upgrade was never purchased.",TextStyle::Muted,None)?;
    text(root,"Sustained recovery means no later loss through this horizon, not forever.",TextStyle::Muted,None)?;
    text(root,"One next-level purchase vs no purchases; price and saving time included.",TextStyle::Muted,None)?;
    Ok(())
}
fn planner_view(root:&Node,t:&TrackerView)->Result<(),String>{
    use optimizer::Objective;
    text(root,"Strategy planner",TextStyle::Heading,Some(ICE))?;
    text(root,"Hypothetical scheduling rule; does not control game actions.",TextStyle::Muted,None)?;
    let pane=PLANNER_PANE.get();
    let nav=row()?;
    for (tag,label,p) in [(Hook::PlannerStrategyPane,"Strategy",PlannerPane::Strategy),
        (Hook::PlannerForecastPane,"MAX forecast",PlannerPane::Forecast),
        (Hook::PlannerPaybackPane,"Payback",PlannerPane::Payback)]{
        planner_button(&nav,tag,label,pane==p,false)?;
    }
    root.insert(&nav,None);
    let objective=PLANNER_OBJECTIVE.get();
    if pane==PlannerPane::Strategy{
        let controls=row()?;
        for (tag,label,o) in [(Hook::PlannerHits,"Maximum hits",Objective::Hits),
            (Hook::PlannerCoins,"Maximum coins",Objective::Coins),(Hook::PlannerMax,"Fastest MAX",Objective::FastestMax)]{
            planner_button(&controls,tag,label,objective==o,false)?;
        }
        root.insert(&controls,None);
        text(root,planner_goal_description(objective),TextStyle::Muted,None)?;
    }
    let s=PLANNER_SETTINGS.get();
    scenario_controls(root,s.interval(),s.horizon(),Hook::PlannerIntervalDown,Hook::PlannerIntervalUp,
        Hook::PlannerHorizonDown,Hook::PlannerHorizonUp,planner::Settings::HORIZONS[0],planner::Settings::HORIZONS[5])?;
    collect_policy_controls(root,s.collect_policy(),Hook::PlannerCollectAny,Hook::PlannerCollectFull)?;
    planner_button(root,Hook::PlannerReset,"Reset planner",false,s==planner::Settings::DEFAULT&&objective==Objective::Hits)?;
    text(root,"Offline model · Refresh does not calculate.",TextStyle::Muted,None)?;
    let current=match planner_context(t){
        Ok(c)=>c,
        Err(e)=>{
            PLANNER.with_borrow_mut(|w|w.observe(None));
            text(root,"Planner reference estimate unavailable.",TextStyle::Body,Some(GOLD))?;
            text(root,&planner_reason(e),TextStyle::Muted,None)?;
            return Ok(());
        }
    };
    PLANNER.with_borrow_mut(|w|w.observe(Some(&current)));
    let index=PLANNER_PAYBACK.get();
    let task=match pane{
        PlannerPane::Strategy=>planner::Task::Strategy(objective),
        PlannerPane::Forecast=>planner::Task::MaxForecast,
        PlannerPane::Payback=>planner::Task::Payback(index),
    };
    let bound=planner::task_bound(current,task);
    let allowed=bound<=planner::INTERACTIVE_ACTION_LIMIT;
    match pane{
        PlannerPane::Strategy=>{
            if let Some(profile)=planner::strategy_profile(current).filter(|p|p.reduced){
                text(root,&lf!("Reduced search · beam {} · {} training runs","Сокращённый поиск · ширина {} · {} поисковых прогонов",profile.beam_width,profile.training_samples),TextStyle::Label,Some(GOLD))?;
                text(root,"Reduced search may find a weaker plan; full horizon and validation unchanged.",TextStyle::Muted,None)?;
            }
            planner_button(root,Hook::PlannerCalculate,"Calculate strategy",true,!allowed)?;
        },
        PlannerPane::Forecast=>{
            let (ready,frozen)=PLANNER.with_borrow(|w|(planner::max_ready(w,&current),planner::frozen_max_ready(w,&current)));
            if current.remaining().count()==0{
                text(root,"Current account already MAX.",TextStyle::Body,Some(GREEN))?;
            }else if !ready{
                text(root,"Calculate Fastest MAX for these exact inputs first.",TextStyle::Body,Some(GOLD))?;
                planner_button(root,Hook::PlannerFindMax,"Open Fastest MAX strategy",false,false)?;
                if frozen{text(root,"Alternatively, calculate from the retained original snapshot below.",TextStyle::Muted,None)?;}
            }
            if current.remaining().count()!=0{
                planner_button(root,Hook::PlannerForecastCalculate,"Calculate MAX forecast",true,!ready||!allowed)?;
            }
        },
        PlannerPane::Payback=>{
            let controls=row()?;
            for (i,tag) in [Hook::PlannerPayback0,Hook::PlannerPayback1,Hook::PlannerPayback2,Hook::PlannerPayback3].into_iter().enumerate(){
                planner_button(&controls,tag,NAMES[i],index==i,false)?;
            }
            root.insert(&controls,None);
            let maxed=current.remaining().levels[index]==0;
            if maxed{
                text(root,"Selected upgrade already MAX.",TextStyle::Body,Some(GREEN))?;
            }else{
                let tag=[Hook::PlannerPaybackCalculate0,Hook::PlannerPaybackCalculate1,Hook::PlannerPaybackCalculate2,Hook::PlannerPaybackCalculate3][index];
                planner_button(root,tag,"Calculate payback",true,!allowed)?;
            }
        },
    }
    if !allowed{text(root,"Choose a shorter horizon: synchronous work limit.",TextStyle::Body,Some(GOLD))?;}
    text(root,"Both cooldowns initially ready; network delay excluded.",TextStyle::Muted,None)?;
    if ECONOMY_DETAILS.get(){
        text(root,&lf!("Work bound: {} / {} simulated actions","Оценка нагрузки: {} / {} действий модели",grouped(u128::from(bound)),grouped(u128::from(planner::INTERACTIVE_ACTION_LIMIT))),TextStyle::Muted,None)?;
    }
    divider(root)?;
    let render=|c:planner::Context,r:&planner::Results|->Result<(),String>{
        match pane{
            PlannerPane::Strategy=>{
                if let Some(result)=r.strategy(objective){planner_result(root,c,result)}
                else{text(root,"Planner has no calculation for this goal.",TextStyle::Muted,None)}
            },
            PlannerPane::Forecast=>{
                if c.remaining().count()==0{text(root,"Snapshot starts at MAX.",TextStyle::Body,Some(GREEN))}
                else{planner_max_result(root,r)}
            },
            PlannerPane::Payback=>planner_payback_result(root,r,index),
        }
    };
    PLANNER.with_borrow(|w|{
        match w.view(Some(&current)){
            planner::View::Empty=>{text(root,"Planner reference snapshot",TextStyle::Label,None)?;planner_snapshot(root,current)?;text(root,match pane{
                PlannerPane::Strategy=>"Planner has no calculation for this goal.",
                PlannerPane::Forecast if current.remaining().count()==0=>"Current account already MAX.",
                PlannerPane::Forecast=>"No MAX forecast for this snapshot.",
                PlannerPane::Payback=>"No payback calculation for this upgrade in this snapshot.",
            },TextStyle::Muted,None)?;},
            planner::View::Current(r)=>{
                text(root,"Planner snapshot · matches at last redraw",TextStyle::Label,Some(ICE))?;
                planner_snapshot(root,current)?;
                render(current,r)?;
            },
            planner::View::Outdated(r)=>{
                text(root,"Planner snapshot · outdated",TextStyle::Heading,Some(GOLD))?;
                text(root,"Planner input changed; calculate again for current data.",TextStyle::Muted,None)?;
                text(root,"A calculation with new inputs replaces all results in the previous snapshot.",TextStyle::Muted,None)?;
                planner_snapshot(root,r.context())?;
                if pane==PlannerPane::Forecast&&planner::frozen_max_ready(w,&current){
                    text(root,"Only balance or inventory changed. Forecast uses the original inputs shown here, not the current account balance.",TextStyle::Body,Some(GOLD))?;
                    planner_button(root,Hook::PlannerFrozenMaxCalculate,"Calculate MAX for this snapshot",false,false)?;
                }
                render(r.context(),r)?;
            }
        }
        Ok::<(),String>(())
    })?;
    text(root,"No automatic game actions.",TextStyle::Muted,None)?;
    Ok(())
}
fn planner_active()->bool{economy_section_active(EconomySection::Planner)}
fn economy_section_active(section:EconomySection)->bool{
    let account=ACCOUNT.with_borrow(|a|*a);
    ECONOMY_SECTION.with_borrow(|s|*s==section)&&
        PAGE.with_borrow(|p|p.as_ref().is_some_and(|p|p.screen==Hook::Economy&&p.view.body_valid()
            &&p.account==account&&p.account_epoch==ACTION_EPOCH.get().account))
}
fn planner_press(tag:Hook)->Result<(),String>{
    if !planner_active(){return Ok(());}
    let mut s=PLANNER_SETTINGS.get();
    use optimizer::Objective;
    match tag{
        Hook::PlannerStrategyPane=>PLANNER_PANE.set(PlannerPane::Strategy),
        Hook::PlannerForecastPane=>PLANNER_PANE.set(PlannerPane::Forecast),
        Hook::PlannerPaybackPane=>PLANNER_PANE.set(PlannerPane::Payback),
        Hook::PlannerFindMax if PLANNER_PANE.get()==PlannerPane::Forecast=>{
            PLANNER_PANE.set(PlannerPane::Strategy);PLANNER_OBJECTIVE.set(Objective::FastestMax);
        },
        Hook::PlannerHits|Hook::PlannerCoins|Hook::PlannerMax if PLANNER_PANE.get()==PlannerPane::Strategy=>{
            PLANNER_OBJECTIVE.set(match tag{Hook::PlannerHits=>Objective::Hits,Hook::PlannerCoins=>Objective::Coins,_=>Objective::FastestMax});
        },
        Hook::PlannerPayback0|Hook::PlannerPayback1|Hook::PlannerPayback2|Hook::PlannerPayback3 if PLANNER_PANE.get()==PlannerPane::Payback=>{
            PLANNER_PAYBACK.set(match tag{Hook::PlannerPayback0=>0,Hook::PlannerPayback1=>1,Hook::PlannerPayback2=>2,_=>3});
        },
        Hook::PlannerIntervalDown=>s.adjust_interval(-1),
        Hook::PlannerIntervalUp=>s.adjust_interval(1),
        Hook::PlannerHorizonDown=>s.adjust_horizon(-1),
        Hook::PlannerHorizonUp=>s.adjust_horizon(1),
        Hook::PlannerCollectAny=>s.set_collect_policy(progression::CollectPolicy::AnySpace),
        Hook::PlannerCollectFull=>s.set_collect_policy(progression::CollectPolicy::FullYield),
        Hook::PlannerReset=>{s=planner::Settings::DEFAULT;PLANNER_OBJECTIVE.set(Objective::Hits);},
        Hook::PlannerFrozenMaxCalculate if PLANNER_PANE.get()==PlannerPane::Forecast=>{
            let current=TRACKER.with_borrow(|t|planner_context(&t.view())).ok();
            let ticket=perf_begin();
            let result=PLANNER.with_borrow_mut(|w|w.calculate_frozen_max(current.as_ref()));
            perf_task(ticket,planner::Task::MaxForecast,&result,true);
            match result{
                Ok(planner::RunStatus::Computed{actions})=>write(Level::Info,&format!("Snowball Lab: frozen MAX calculation actions={actions}")),
                Ok(planner::RunStatus::Reused)=>{},
                Err(planner::RequestError::InteractiveBudget)=>notify("Choose a shorter horizon: synchronous work limit."),
                Err(_)=>notify("Original snapshot forecast unavailable; calculate a current strategy."),
            }
        },
        Hook::PlannerCalculate|Hook::PlannerForecastCalculate|Hook::PlannerPaybackCalculate0|Hook::PlannerPaybackCalculate1|Hook::PlannerPaybackCalculate2|Hook::PlannerPaybackCalculate3=>{
            let task=match (PLANNER_PANE.get(),tag){
                (PlannerPane::Strategy,Hook::PlannerCalculate)=>planner::Task::Strategy(PLANNER_OBJECTIVE.get()),
                (PlannerPane::Forecast,Hook::PlannerForecastCalculate)=>planner::Task::MaxForecast,
                (PlannerPane::Payback,tag)=>{
                    let i=match tag{Hook::PlannerPaybackCalculate0=>0,Hook::PlannerPaybackCalculate1=>1,
                        Hook::PlannerPaybackCalculate2=>2,Hook::PlannerPaybackCalculate3=>3,_=>return Ok(())};
                    if i!=PLANNER_PAYBACK.get(){return Ok(());}
                    planner::Task::Payback(i)
                },
                _=>return Ok(()),
            };
            let c=TRACKER.with_borrow(|t|planner_context(&t.view()));
            match c{
                Ok(c)=>{
                    if task==planner::Task::MaxForecast&&c.remaining().count()==0{return update(Hook::Economy);}
                    if let planner::Task::Payback(i)=task{
                        if c.remaining().levels[i]==0{return update(Hook::Economy);}
                    }
                    let ticket=perf_begin();
                    let result=PLANNER.with_borrow_mut(|w|match task{
                        planner::Task::Strategy(o)=>w.calculate_strategy_interactive(c,o),
                        _=>w.calculate_interactive(c,task),
                    });
                    perf_task(ticket,task,&result,false);
                    match result{
                        Ok(planner::RunStatus::Computed{actions})=>write(Level::Info,&format!("Snowball Lab: planner calculation actions={actions}")),
                        Ok(planner::RunStatus::Reused)=>{},
                        Err(planner::RequestError::InteractiveBudget)=>notify("Choose a shorter horizon: synchronous work limit."),
                        Err(planner::RequestError::MissingMaxStrategy)=>notify("Calculate Fastest MAX for these exact inputs first."),
                        Err(_)=>notify("Planner calculation unavailable."),
                    }
                },
                Err(_)=>{PLANNER.with_borrow_mut(|w|w.observe(None));notify("Planner calculation unavailable.");}
            }
        },
        _=>return Ok(()),
    }
    PLANNER_SETTINGS.set(s);
    update(Hook::Economy)
}

fn endgame_inventory(t:&TrackerView)->Option<u32>{
    // Only copy an explicitly verified, reference-compatible MAX inventory.
    let c=planner_context(t).ok()?;
    (c.remaining().count()==0).then(||c.start().balls())
}
fn endgame_observation(interval:u32,policy:progression::CollectPolicy)->Result<endgame::Comparison,endgame::ObservationError>{
    let account=ACCOUNT.with_borrow(|a|*a).ok_or(endgame::ObservationError::NoFreshStats)?;
    let observed=TRACKER.with_borrow(|t|SHOP.with_borrow(|q|HISTORY.with_borrow(|h|{
        let quotes=h.as_ref().filter(|h|h.account==account).map(|h|h.quotes.as_slice()).unwrap_or(&[]);
        JOURNAL.with_borrow(|j|endgame::observe_with_evidence(account,t,j.as_ref(),q.as_ref(),quotes,
            SHOP_EVIDENCE.get(),JOURNAL_COVERAGE.get()))
    })))?;
    endgame::compare_with_policy(observed,interval,policy)
}
fn endgame_reason(e:endgame::ObservationError)->String{
    use endgame::ObservationError::*;
    match e{
        NoFreshStats=>tr("Run /stats with no target, then press Refresh.").to_owned(),
        NotMax=>tr("Personal comparison requires a MAX account.").to_owned(),
        ReferenceConflict(e)=>planner_reason(planner::ContextError::Reference(e)),
        NoJournal=>tr("Personal journal unavailable.").to_owned(),
        WrongAccount|InconsistentJournal=>tr("Retained observations do not match verified state.").to_owned(),
        JournalGap=>tr("Known journal retention gap in this segment; personal comparison unavailable.").to_owned(),
        InsufficientSample=>lf!("Need at least {} accepted throws and {}s of eligible receipts.","Нужно не менее {} принятых бросков и {} с подходящих наблюдений.",endgame::MIN_THROWS,endgame::MIN_SPAN_MS/1000),
        InvalidInterval=>tr("Invalid throw interval.").to_owned(),
    }
}
fn endgame_number(value:f64)->String{decimal_ui(format!("{value:.1}"))}
fn endgame_comparison(root:&Node,c:endgame::Comparison)->Result<(),String>{
    let o=c.observed;let p=c.reference;
    text(root,"Observed MAX activity",TextStyle::Heading,Some(ICE))?;
    text(root,&lf!("Receipt span: {} · {} throws · {} retained events","Интервал получения: {} · {} бросков · {} записей",locale::precise_duration(PREFERENCES.get().language,o.span_ms),o.throws(),o.events),TextStyle::Body,None)?;
    text(root,&lf!("From {} to {}","С {} до {}",utc(o.first_ms),utc(o.last_ms)),TextStyle::Muted,None)?;
    text(root,&lf!("Last receipt: {}","Последнее наблюдение: {}",receipt_label(o.last_ms,now())),TextStyle::Muted,None)?;
    text(root,"Receipt span includes pauses; not active play time.",TextStyle::Muted,None)?;
    text(root,"Retained receipts only; complete coverage is not verified.",TextStyle::Muted,None)?;
    if ECONOMY_DETAILS.get(){text(root,"Retained receipts only; missing activity is not reconstructed.",TextStyle::Muted,None)?;}
    let table=grid_node(3)?;
    for label in ["PER HOUR","OBSERVED","MODEL"]{cell(&table,label,TextStyle::Label,None)?;}
    for (label,a,b,r) in [
        ("Throws",o.throws_per_hour(),p.throws_per_hour(),c.throw_rate_pct),
        ("Hits",o.hits_per_hour(),p.hits_per_hour(),c.hit_rate_pct_of_model),
        ("Gross coins",o.coins_per_hour(),p.coins_per_hour(),c.coin_rate_pct),
    ]{
        cell(&table,label,TextStyle::Body,None)?;
        let actual=metric_column()?;
        text(&actual,&endgame_number(a),TextStyle::Body,Some(ICE))?;
        text(&actual,&lf!("{}% of model","{}% от модели",endgame_number(r)),TextStyle::Muted,None)?;
        table.insert(&actual,None);
        cell(&table,&endgame_number(b),TextStyle::Body,None)?;
    }
    root.insert(&table,None);
    text(root,&lf!("Observed accuracy: {}% · {} hits / {} misses","Наблюдаемая точность: {}% · {} попад. / {} пром.",endgame_number(o.hit_rate_pct()),o.hits,o.misses),TextStyle::Body,None)?;
    text(root,&lf!("Earned: {} coins · Collected: {} in {} collects","Заработано: {} монет · Собрано: {} за {} сборов",grouped(u128::from(o.earned)),o.gathered,o.collects),TextStyle::Body,None)?;
    text(root,&lf!("Model uses the receipt span (rounded up), {}s interval and {} starting snowballs.","Модель использует интервал наблюдений (с округлением вверх), шаг {} с и {} начальных снежков.",p.interval,o.starting_balls),TextStyle::Muted,None)?;
    collect_policy_summary(root,p.collect_policy)?;
    text(root,"Ratios may exceed 100%; the model is not a hard limit.",TextStyle::Muted,None)?;
    if !o.shovel_checked{text(root,"Shovel yield assumed from level; no matching shop.",TextStyle::Muted,None)?;}
    if ECONOMY_DETAILS.get(){
        text(root,&lf!("Cooldown responses: throw {} · collect {} · empty {}","Ответы: кулдаун броска {} · сбора {} · пусто {}",o.throw_cooldowns,o.collect_cooldowns,o.empty),TextStyle::Body,None)?;
        text(root,&lf!("Largest receipt gap: {} · ending snowballs: {}","Наибольший разрыв наблюдений: {} · снежков в конце: {}",display_span(o.longest_receipt_gap_ms),o.ending_balls),TextStyle::Muted,None)?;
    }
    Ok(())
}
fn endgame_view(root:&Node,t:&TrackerView)->Result<(),String>{
    text(root,"Endgame analytics",TextStyle::Heading,Some(ICE))?;
    text(root,"Hypothetical scheduling rule; does not control game actions.",TextStyle::Muted,None)?;
    text(root,&lf!("Hypothetical reference MAX · {}","Справочный сценарий MAX · {}",catalog::REFERENCE_DATE),TextStyle::Label,None)?;
    let effects:[u32;4]=std::array::from_fn(|i|catalog::reference_effect(i,catalog::CAPS[i]).expect("reference MAX"));
    grid(root,&[("Capacity",&effects[0].to_string(),ICE),("Per collect",&effects[1].to_string(),ICE),
        ("Hit chance",&format!("{}%",effects[2]),GREEN),("Collect cooldown",&lf!("{}s","{} с",effects[3]),ICE)])?;
    let s=ENDGAME_SETTINGS.get();
    scenario_controls(root,s.interval(),s.horizon(),Hook::EndgameIntervalDown,Hook::EndgameIntervalUp,
        Hook::EndgameHorizonDown,Hook::EndgameHorizonUp,endgame::Settings::HORIZONS[0],endgame::Settings::HORIZONS[5])?;
    scenario_stepper(root,"Starting snowballs",&format!("{} / {}",s.balls(),effects[0]),
        Hook::EndgameBallsDown,Hook::EndgameBallsUp,s.balls()==0,s.balls()==effects[0])?;
    let controls=row()?;
    planner_button(&controls,Hook::EndgameEmpty,"Empty inventory",false,s.balls()==0)?;
    planner_button(&controls,Hook::EndgameFull,"Full inventory",false,s.balls()==effects[0])?;
    planner_button(&controls,Hook::EndgameCopyInventory,"Copy MAX inventory",false,endgame_inventory(t).is_none())?;
    planner_button(&controls,Hook::EndgameReset,"Reset endgame",false,s==endgame::Settings::DEFAULT)?;
    root.insert(&controls,None);
    collect_policy_controls(root,s.collect_policy(),Hook::EndgameCollectAny,Hook::EndgameCollectFull)?;
    let ticket=perf_begin();
    let p=s.project();
    perf_end(ticket,performance::Metric::EndgameProjection,true,u64::from(p.actions));
    divider(root)?;
    text(root,&lf!("Projected totals · {}","Расчётные итоги · {}",display_span(u64::from(p.horizon)*1000)),TextStyle::Heading,Some(ICE))?;
    grid(root,&[("Throws",&grouped(u128::from(p.throws)),ICE),
        ("Expected hits",&endgame_number(p.expected_hits_x100 as f64/100.0),GREEN),
        ("Expected gross coins",&endgame_number(p.expected_coins_x100 as f64/100.0),GOLD),
        ("Collects",&grouped(u128::from(p.collects)),ICE)])?;
    text(root,&lf!("Gathered: {} · Ending snowballs: {}","Собрано: {} · Снежков в конце: {}",p.gathered,p.ending_balls),TextStyle::Body,None)?;
    text(root,&lf!("Per hour: {} throws · {} hits · {} coins","За час: {} бросков · {} попад. · {} монет",endgame_number(p.throws_per_hour()),endgame_number(p.hits_per_hour()),endgame_number(p.coins_per_hour())),TextStyle::Muted,None)?;
    text(root,"Both cooldowns initially ready; network delay excluded.",TextStyle::Muted,None)?;
    text(root,"Expected rewards, not guaranteed results.",TextStyle::Muted,None)?;
    if ECONOMY_DETAILS.get(){text(root,&lf!("Modeled actions: {} · No purchases","Действий модели: {} · Без покупок",p.actions),TextStyle::Muted,None)?;}
    divider(root)?;
    let ticket=perf_begin();
    let observed=endgame_observation(s.interval(),s.collect_policy());
    perf_end(ticket,performance::Metric::EndgameCompare,observed.is_ok(),observed.as_ref().map_or(0,|c|u64::from(c.reference.actions)));
    match observed{
        Ok(c)=>endgame_comparison(root,c)?,
        Err(e)=>{
            text(root,"Observed MAX activity",TextStyle::Heading,Some(ICE))?;
            text(root,&endgame_reason(e),TextStyle::Body,Some(GOLD))?;
            text(root,"Reference projection does not require personal history.",TextStyle::Muted,None)?;
        },
    }
    let (status,warning)=ui_state::storage_display(JOURNAL_STATUS.with_borrow(|s|*s));
    text(root,&lf!("Journal storage: {}","Хранилище журнала: {}",tr(status)),TextStyle::Muted,if warning{Some(GOLD)}else{None})?;
    text(root,"Refresh updates the local snapshot; no automatic game actions.",TextStyle::Muted,None)?;
    Ok(())
}
fn endgame_press(tag:Hook)->Result<(),String>{
    if !economy_section_active(EconomySection::Endgame){return Ok(());}
    let mut s=ENDGAME_SETTINGS.get();
    match tag{
        Hook::EndgameIntervalDown=>s.adjust_interval(-1),
        Hook::EndgameIntervalUp=>s.adjust_interval(1),
        Hook::EndgameHorizonDown=>s.adjust_horizon(-1),
        Hook::EndgameHorizonUp=>s.adjust_horizon(1),
        Hook::EndgameBallsDown=>s.adjust_balls(-1),
        Hook::EndgameBallsUp=>s.adjust_balls(1),
        Hook::EndgameEmpty=>s.adjust_balls(i32::MIN),
        Hook::EndgameFull=>s.adjust_balls(i32::MAX),
        Hook::EndgameCopyInventory=>{
            if let Some(balls)=TRACKER.with_borrow(|t|endgame_inventory(&t.view())){s.copy_inventory(balls);}
        },
        Hook::EndgameCollectAny=>s.set_collect_policy(progression::CollectPolicy::AnySpace),
        Hook::EndgameCollectFull=>s.set_collect_policy(progression::CollectPolicy::FullYield),
        Hook::EndgameReset=>s=endgame::Settings::DEFAULT,
        _=>return Ok(()),
    }
    ENDGAME_SETTINGS.set(s);update(Hook::Economy)
}

fn economy_view(root:&Node,t:&TrackerView)->Result<(),String>{
    let section=ECONOMY_SECTION.with_borrow(|s|*s);

    if section==EconomySection::Planner{return planner_view(root,t);}
    if section==EconomySection::Endgame{return endgame_view(root,t);}
    if section==EconomySection::Catalog{
        return catalog_view(root,t);
    }
    if section==EconomySection::Timing{
    text(root,"Timing · Observations and assumptions",TextStyle::Heading,Some(ICE))?;
    let collect=t.state.as_ref().filter(|_|t.stale.is_none()).map(|s|lf!("{}s","{} с",s.cooldown)).unwrap_or_else(||tr("Unknown").to_owned());
    text(root,&lf!("Throw: {}s (manual observation) · Collect: {} (from /stats)","Бросок: {} с (ручное наблюдение) · Сбор: {} (из /stats)",OBSERVED_THROW_COOLDOWN,collect),TextStyle::Body,Some(ICE))?;
    text(root,"Slow mode and network delay not modeled.",TextStyle::Muted,None)?;
    if ECONOMY_DETAILS.get(){text(root,"Separate cooldowns observed manually; channel slow mode and network delay not modeled.",TextStyle::Muted,None)?;}
    let timing=TIMING.with_borrow(|t|*t);
    let intervals=timing.intervals();
    text(root,&lf!("Hypothetical throw intervals · {}–{}s · {}s assumed action gap","Гипотетические интервалы бросков · {}–{} с · допущение между действиями {} с",OBSERVED_THROW_COOLDOWN,MAX_INTERVAL,GAP),TextStyle::Label,None)?;
    let table=grid_node(3)?;
    for (j,(minus,plus)) in [(Hook::TimingAMinus,Hook::TimingAPlus),(Hook::TimingBMinus,Hook::TimingBPlus),(Hook::TimingCMinus,Hook::TimingCPlus)].into_iter().enumerate(){
        let controls=compact_column()?;
        text(&controls,&lf!("Scenario {}","Сценарий {}",["A","B","C"][j]),TextStyle::Label,None)?;
        text(&controls,&lf!("{}s","{} с",intervals[j]),TextStyle::Heading,Some(ICE))?;
        let buttons=row()?;
        for (tag,label,disabled) in [(minus,"-1s",intervals[j]<=OBSERVED_THROW_COOLDOWN),(plus,"+1s",intervals[j]>=MAX_INTERVAL)]{
            let mut component=button(label,false);
            if let Component::Button(b)=&mut component{b.disabled=disabled;}
            buttons.insert(&node(tag,component)?,None);
        }
        controls.insert(&buttons,None);table.insert(&controls,None);
    }
    root.insert(&table,None);
    root.insert(&node(Hook::TimingReset,button("Reset scenarios",false))?,None);
    text(root,"Both analysis screens use these settings. Reset on restart or account change.",TextStyle::Muted,None)?;

        return Ok(());
    }
    let Some(s)=t.state.as_ref().filter(|_|t.stale.is_none()) else{
        text(root,if ACCOUNT.with_borrow(|a|a.is_some()){"Run /stats for yourself, then Refresh."}else{"Waiting for account"},TextStyle::Body,Some(GOLD))?;return Ok(());
    };
    if section==EconomySection::Shop{
        remaining_view(root,t)?;
        divider(root)?;
    }
    let q=SHOP.with_borrow(Clone::clone);
    let Some(q)=q else{text(root,"Run /upgrade, then Refresh.",TextStyle::Body,Some(GOLD))?;return Ok(());};
    let Some(i)=q.input(s) else{text(root,"Shop no longer matches stats. Refresh both.",TextStyle::Body,Some(GOLD))?;return Ok(());};
    if section==EconomySection::Shop{
        text(root,"Your upgrades",TextStyle::Heading,Some(ICE))?;
    text(root,&lf!("Balance: {} coins","Баланс: {} монет",s.coins),TextStyle::Body,Some(GOLD))?;
    let cards=grid_node(2)?;
    for (j,path) in [POCKET_ICON,SHOVEL_ICON,AIM_ICON,MITTEN_ICON].into_iter().enumerate(){
        let c=compact_column()?;let heading=node(Hook::Static,Component::Row(stack(Space::Xs,Align::Center,true)))?;icon(&heading,path);text(&heading,NAMES[j],TextStyle::Body,None)?;c.insert(&heading,None);
        text(&c,&lf!("Level {} / {}","Уровень {} / {}",q.levels[j].0,q.levels[j].1),TextStyle::Label,Some(ICE))?;
        segments(&c,q.levels[j].0,q.levels[j].1,q.levels[j].1)?;
        if let Some(o)=q.offers.iter().find(|o|o.index==j){
            let effect=effect_change(j,q.current[j],o.value);
            text(&c,&match j{0=>lf!("Capacity: {effect}","Вместимость: {effect}"),3=>lf!("Collect cooldown: {effect}","Задержка сбора: {effect}"),_=>effect},TextStyle::Body,Some(ICE))?;
            let price=row()?;
            text(&price,&lf!("Price: {} coins","Цена: {} монет",o.cost),TextStyle::Body,Some(GOLD))?;
            if s.coins>=o.cost{text(&price,"Affordable",TextStyle::Label,Some(GREEN))?;}
            else{text(&price,&lf!("Need {} more coins","Не хватает {} монет",o.cost-s.coins),TextStyle::Label,Some(GOLD))?;}
            c.insert(&price,None);
        }else{text(&c,&lf!("Max level · {}","Макс. уровень · {}",display_effect(j,q.current[j])),TextStyle::Body,Some(GREEN))?;}
        cards.insert(&c,None);
    }
    root.insert(&cards,None);
    let total=q.offers.iter().map(|o|u64::from(o.cost)).sum::<u64>();
    if !q.offers.is_empty(){
        text(root,&lf!("All listed offers: {total} coins","Все указанные предложения: {total} монет"),TextStyle::Body,Some(GOLD))?;
        let missing=total.saturating_sub(u64::from(s.coins));
        if missing>0{text(root,&lf!("{} more coins for all at listed prices","Для всех по указанным ценам не хватает {} монет",missing),TextStyle::Muted,None)?;}
    }
    text(root,"Affordability is per offer. Observed prices may change.",TextStyle::Muted,None)?;
    if ECONOMY_DETAILS.get(){text(root,"Prices and effects are observed offers, not purchase actions. Refresh redraws local state only.",TextStyle::Muted,None)?;}

        return Ok(());
    }
    let timing=TIMING.with_borrow(|t|*t);
    let intervals=timing.intervals();
    text(root,&lf!("Offline estimates · {} / {} / {}s scenarios","Локальные оценки · сценарии {} / {} / {} с",intervals[0],intervals[1],intervals[2]),TextStyle::Muted,None)?;
    text(root,"Collect whenever any space is available (legacy).",TextStyle::Muted,None)?;
    if section==EconomySection::Compare{
        text(root,&lf!("Upgrade comparison · {} hour (offline)","Сравнение улучшений · {} ч (локально)",HORIZON/3600),TextStyle::Heading,Some(ICE))?;
        text(root,"Hypothetical upfront purchase, even if not affordable.",TextStyle::Muted,None)?;
        let scenarios=timing.scenarios();
        let baseline=scenarios.map(|scenario|project(i.current,i.balls,scenario));
        let table=grid_node(4)?;
        cell(&table,"BASELINE",TextStyle::Label,None)?;
        for (j,interval) in intervals.into_iter().enumerate(){cell(&table,&lf!("{} · {interval}s","{} · {interval} с",["A","B","C"][j]),TextStyle::Label,None)?;}
        cell(&table,"Baseline hits",TextStyle::Body,None)?;
        for p in baseline{cell(&table,&decimal_ui(format!("{:.1}",p.hits)),TextStyle::Body,None)?;}
        cell(&table,"Baseline gross coins",TextStyle::Body,None)?;
        for p in baseline{cell(&table,&decimal_ui(format!("{:.1}",p.earned)),TextStyle::Body,None)?;}
        root.insert(&table,None);
        if i.offers.is_empty(){text(root,"No next-level offers to compare.",TextStyle::Muted,None)?;return Ok(());}
        let deltas:Vec<_>=i.offers.iter().map(|o|{
            let mut p=i.current;p[o.index]=o.value;
            let rows=scenarios.map(|scenario|project(p,i.balls,scenario));
            let hits=std::array::from_fn::<_,3,_>(|j|ui_state::delta_tenths(rows[j].hits-baseline[j].hits));
            let net=std::array::from_fn::<_,3,_>(|j|ui_state::delta_tenths(rows[j].earned-baseline[j].earned-f64::from(o.cost)));
            (o,hits,net)
        }).collect();
        let best_hits=std::array::from_fn::<_,3,_>(|j|ui_state::best_positive(deltas.iter().map(|(_,hits,_)|hits[j])));
        let best_net=std::array::from_fn::<_,3,_>(|j|ui_state::best_positive(deltas.iter().map(|(_,_,net)|net[j])));
        divider(root)?;text(root,"Change versus no purchase",TextStyle::Heading,Some(ICE))?;
        let table=grid_node(4)?;
        cell(&table,"UPGRADE / METRIC",TextStyle::Label,None)?;
        for (j,interval) in intervals.into_iter().enumerate(){cell(&table,&lf!("{} · {interval}s","{} · {interval} с",["A","B","C"][j]),TextStyle::Label,None)?;}
        if best_net.iter().all(Option::is_none){text(root,"No positive coin change at displayed precision in these scenarios.",TextStyle::Muted,None)?;}
        for (o,hits,net) in deltas{
            cell(&table,&lf!("{} · Δ hits","{} · Δ попаданий",tr(NAMES[o.index])),TextStyle::Body,Some(ICE))?;
            for j in 0..3{economy_delta_cell(&table,hits[j],best_hits[j])?;}
            cell(&table,&lf!("Δ coins · cost {}","Δ монет · цена {}",o.cost),TextStyle::Label,None)?;
            for j in 0..3{economy_delta_cell(&table,net[j],best_net[j])?;}
        }
        root.insert(&table,None);
        text(root,"★ Largest positive change per metric and scenario; ties shown.",TextStyle::Muted,None)?;
        if ECONOMY_DETAILS.get(){
            text(root,"Coin change = upgraded gross earnings − baseline gross earnings − purchase price. Stars compare observed next-level offers at displayed precision, not overall optimal strategies.",TextStyle::Muted,None)?;
        }
        return Ok(());
    }
    text(root,"Monte Carlo · Offline comparison",TextStyle::Heading,Some(ICE))?;
    text(root,"Hypothetical sequences · not a live forecast.",TextStyle::Muted,None)?;
    text(root,"Goal: most simulated hits, then ending coins.",TextStyle::Body,Some(ICE))?;
    if ECONOMY_DETAILS.get(){
        text(root,"16 screening / 64 held-out runs per scenario. Each observed offer at most once; no unknown levels. Independent hits; existing collection deadline unchanged.",TextStyle::Muted,None)?;
        text(root,"Screening ties prefer shorter plans. Purchases require coins and consume the assumed action gap; comparison assumes an immediate purchase without that gap.",TextStyle::Muted,None)?;
    }
    let result=MODEL_CACHE.with_borrow_mut(|cache|ModelCache::evaluate(cache,&i,timing));
    let count=(0..=i.offers.len()).map(|k|(0..k).fold(1usize,|a,j|a*(i.offers.len()-j))).sum::<usize>();
    text(root,&lf!("{count} candidate sequences · {} hour horizon","Вариантов: {count} · горизонт {} ч",HORIZON/3600),TextStyle::Label,None)?;
    for (j,m) in result.iter().enumerate(){
        let sequence=m.sequence.iter().map(|o|tr(NAMES[o.index])).collect::<Vec<_>>().join(" → ");
        text(root,&lf!("Scenario {} · {}s","Сценарий {} · {} с",["A","B","C"][j],intervals[j]),TextStyle::Heading,Some(ICE))?;
        text(root,&lf!("Model-selected sequence: {}","Выбранный моделью план: {}",if sequence.is_empty(){tr("No purchase")}else{&sequence}),TextStyle::Body,None)?;
        let a=decimal_ui(format!("{:.1}",m.baseline.mean_hits()));let b=decimal_ui(format!("{:.1}",m.result.mean_hits()));
        let difference=ui_state::delta_tenths(m.result.mean_hits()-m.baseline.mean_hits());
        let delta=decimal_ui(ui_state::delta_label(difference));let coins=decimal_ui(format!("{:.1}",m.result.mean_coins()));
        grid_metrics(root,4,&[("MODEL HITS",&b,GREEN),("HIT CHANGE",&delta,if difference>0{GREEN}else if difference<0{GOLD}else{ICE}),("BASELINE HITS",&a,ICE),("ENDING COINS",&coins,GOLD)])?;
        let coin_difference=ui_state::delta_tenths(m.result.mean_coins()-m.baseline.mean_coins());
        text(root,&decimal_ui(lf!("Baseline balance: {:.1} · Δ ending coins: {}","Баланс без покупки: {:.1} · Δ итоговых монет: {}",m.baseline.mean_coins(),ui_state::delta_label(coin_difference))),TextStyle::Body,Some(if coin_difference>0{GREEN}else if coin_difference<0{GOLD}else{ICE}))?;
        text(root,&lf!("P10–P90: {}–{} hits · Plan completed: {:.0}%","P10–P90: {}–{} попад. · План выполнен: {:.0}%",m.result.p10,m.result.p90,100.0*f64::from(m.result.completed)/f64::from(m.result.count)),TextStyle::Body,None)?;
        divider(root)?;
    }
    text(root,"Selected plans are not proven optimal.",TextStyle::Muted,None)?;
    if ECONOMY_DETAILS.get(){
        text(root,"Screen-selected hypothetical sequences, not proven optimal or live forecasts. Refresh redraws local state only.",TextStyle::Muted,None)?;
        text(root,"P10–P90 summarizes held-out trial hit counts; plan completion is the share of trials purchasing every selected offer.",TextStyle::Muted,None)?;
    }Ok(())
}
const BALANCE_SCOPES:[(Hook,&str);4]=[(Hook::Balance15m,"15m"),(Hook::Balance1h,"1h"),(Hook::BalanceAll,"All"),(Hook::BalanceCurrent,"Current segment")];
fn balance_scope()->BalanceWindow{
    match BALANCE_SCOPE.get(){
        Hook::Balance15m=>BalanceWindow::Minutes15,
        Hook::Balance1h=>BalanceWindow::Hour1,
        Hook::BalanceCurrent=>BalanceWindow::Current(TRACKER.with_borrow(|t|t.segment)),
        _=>BalanceWindow::All,
    }
}
fn journal_summary_view(root:&Node)->Result<(),String>{
    let (size,is_text)=BALANCE_CHART.get();let window=balance_scope();let details=SESSION_DETAILS.get();
    let data=JOURNAL.with_borrow(|j|j.as_ref().map(|j|(j.cumulative(),j.summary(),
        if window==BalanceWindow::All{j.balance_plot(size)}else{j.balance_plot_window(size,window)},j.balance_coverage(window))));
    let Some((total,s,plot,coverage))=data else{
        text(root,JOURNAL_STATUS.with_borrow(|s|*s),TextStyle::Muted,None)?;text(root,"Journal unavailable; no historical totals inferred.",TextStyle::Muted,None)?;return Ok(());
    };
    let status=JOURNAL_STATUS.with_borrow(|s|*s);
    if s.observations==0{
        text(root,status,TextStyle::Muted,None)?;
        text(root,if ui_state::storage_count_known(status){"No retained observations yet."}else{"Journal unavailable; no historical totals inferred."},TextStyle::Muted,None)?;
        return Ok(());
    }
    if ui_state::storage_display(status).1{text(root,status,TextStyle::Muted,Some(GOLD))?;}
    let all_retained=ui_state::all_events_retained(total.observations,s.observations);
    text(root,if all_retained{"Journal analytics"}else{"Cumulative journal analytics"},TextStyle::Heading,Some(ICE))?;
    let earned=format!("+{}",total.earned());let spent=format!("−{}",total.spent);let net=format!("{:+}",total.net());
    let purchases=total.purchases.to_string();
    grid_metrics(root,4,&[("EARNED",&earned,GREEN),("SPENT",&spent,GOLD),("NET OBSERVED FLOW",&net,ICE),("PURCHASES",&purchases,VIOLET)])?;
    let throws=u128::from(total.hits)+u128::from(total.misses);
    let accuracy=if throws==0{"—".to_owned()}else{decimal_ui(format!("{:.1}%",100.0*total.hits as f64/throws as f64))};
    let throw_count=grouped(throws);let hits=grouped(u128::from(total.hits));let collected=grouped(u128::from(total.collected));
    grid_metrics(root,4,&[("THROWS",&throw_count,ICE),("HITS",&hits,GREEN),("ACCURACY",&accuracy,VIOLET),("COLLECTED",&collected,GREEN)])?;
    text(root,&lf!("{} recorded observations","Записано наблюдений: {}",grouped(u128::from(total.observations))),TextStyle::Muted,None)?;
    text(root,"Accepted journal events only · not lifetime history.",TextStyle::Muted,None)?;
    if details{text(root,"Cumulative from accepted events in the new journal generation. Older journals are not imported. Missing observations and gaps cannot be reconstructed. This is not lifetime account history.",TextStyle::Muted,None)?;}
    if !all_retained{
        divider(root)?;
        text(root,"Retained journal analytics",TextStyle::Heading,Some(ICE))?;
        let earned=format!("+{}",s.earned);let spent=format!("−{}",s.spent);let net=format!("{:+}",s.net());
        let purchases=s.purchases.to_string();
        grid_metrics(root,4,&[("EARNED",&earned,GREEN),("SPENT",&spent,GOLD),("NET OBSERVED FLOW",&net,ICE),("PURCHASES",&purchases,VIOLET)])?;
        let throws=(u64::from(s.hits)+u64::from(s.misses)).to_string();
        let hits=s.hits.to_string();let accuracy=ui_state::accuracy(s.hits,s.misses).map_or("—".to_owned(),|v|decimal_ui(format!("{v:.1}%")));let collected=s.collected.to_string();
        grid_metrics(root,4,&[("THROWS",&throws,ICE),("HITS",&hits,GREEN),("ACCURACY",&accuracy,VIOLET),("COLLECTED",&collected,GREEN)])?;
        text(root,&lf!("{} retained events · {} evicted","Сохранено событий: {} · вытеснено: {}",s.observations,total.observations.saturating_sub(s.observations as u64)),TextStyle::Body,None)?;
    }
    text(root,&lf!("{} retained segments · net flow excludes unobserved changes","Сохранено сегментов: {} · поток не учитывает ненаблюдаемые изменения",s.segments),TextStyle::Muted,None)?;
    if details{text(root,"Retained totals exclude evicted entries. Cumulative totals include recorded evictions, not unobserved activity. Net flow is not the difference between arbitrary balance snapshots.",TextStyle::Muted,None)?;}
    divider(root)?;
    text(root,"Balance history",TextStyle::Heading,Some(ICE))?;
    let scopes=row()?;
    for (tag,label) in BALANCE_SCOPES{scopes.insert(&node(tag,button(label,BALANCE_SCOPE.get()==tag))?,None);}
    root.insert(&scopes,None);
    text(root,"Chart periods end at last receipt; totals unchanged.",TextStyle::Muted,None)?;
    if matches!(window,BalanceWindow::Current(_))&&TRACKER.with_borrow(|t|t.stale.is_some()){
        text(root,"Current segment paused; saved observations only.",TextStyle::Muted,Some(GOLD))?;
    }
    if let Some(p)=plot{
        text(root,&lf!("{} observations · {} plotted segments","Наблюдений: {} · сегментов на графике: {}",p.count,p.segment_count()),TextStyle::Body,None)?;
        chart_size_button(root,size,is_text)?;
        text(root,&lf!("Upper bound: {} coins","Верхняя граница: {} монет",p.max),TextStyle::Label,Some(ICE))?;
        if is_text{
            let (cols,lines)=match size{PlotSize::Compact=>(42,4),PlotSize::Wide=>(72,8)};
            let graph=chart_text::render(&p.runs,(size.width(),size.height()),cols,lines);
            text(root,&graph,TextStyle::Code,None)?;
        }else{plot_grid(root,size,|x,y|p.tile(x,y))?;}
        text(root,&lf!("Lower bound: {} coins · elapsed {}","Нижняя граница: {} монет · интервал {}",p.min,display_span(p.last-p.first)),TextStyle::Label,Some(ICE))?;
        text(root,if is_text{"Segment gaps · small gaps may merge at text resolution."}else{"Segment gaps · large dots mark boundaries."},TextStyle::Muted,None)?;
        if details{
            text(root,&format!("{} → {}",utc(p.first),utc(p.last)),TextStyle::Muted,None)?;
            text(root,if is_text{"Separate observation segments; small gaps may merge at text resolution. Latest nondecreasing receipt-time range only."}else{"Large dots mark segment boundaries; gaps are not connected. Only the latest nondecreasing receipt-time range is plotted."},TextStyle::Muted,None)?;
            text(root,"Time filters end at the last saved receipt, not now; no synthetic baseline.",TextStyle::Muted,None)?;
        }
    }else{
        text(root,match coverage{BalanceCoverage::Empty=>"No retained observations in this scope.",_=>"Balance graph needs two distinct receipt times."},TextStyle::Muted,None)?;
    }
    divider(root)?;
    text(root,"Retained accuracy by listed chance",TextStyle::Heading,Some(ICE))?;
    if !s.chance_groups.is_empty(){
        let table=grid_node(4)?;
        for label in ["LISTED","HITS / THROWS","OBSERVED","95% WILSON"]{cell(&table,label,TextStyle::Label,None)?;}
        for (chance,hits,misses) in s.chance_groups{
            let n=u64::from(hits)+u64::from(misses);
            let observed=ui_state::accuracy(hits,misses).map_or("—".to_owned(),|p|decimal_ui(format!("{p:.1}%")));
            let interval=ui_state::wilson95(hits,misses).map_or("—".to_owned(),|(lo,hi)|decimal_ui(format!("{lo:.1}–{hi:.1}%")));
            for value in [format!("{chance}%"),format!("{hits}/{n}"),observed,interval]{
                cell(&table,&value,TextStyle::Body,None)?;
            }
        }
        root.insert(&table,None);
        text(root,"95% Wilson · assumes independent throws; not a fairness test.",TextStyle::Muted,None)?;
        if details{
            text(root,"Each interval assumes independent throws with a common underlying probability within that listed-chance group. These are separate marginal intervals, not a simultaneous test. Small samples have wide uncertainty; retained observations may be incomplete or selected.",TextStyle::Muted,None)?;
            text(root,"Grouped by reported chance, not inferred upgrade level. These intervals do not establish the true game probability or test fairness.",TextStyle::Muted,None)?;
        }
    }else{text(root,"No retained throws to estimate accuracy.",TextStyle::Muted,None)?;}
    Ok(())
}
fn export_journal(tag:Hook)->Result<(),String>{
    // Only an explicit press on the journal screen may copy this account's data.
    if !PAGE.with_borrow(|p|p.as_ref().is_some_and(|p|p.screen==Hook::Session))
        ||SESSION_SECTION.with_borrow(|v|*v!=SessionSection::Journal){return Ok(());}
    let previous=ACCOUNT.with_borrow(|a|*a);
    let account=sync_account();
    if account.is_none()||account!=previous{
        notify("Account changed; reopen the journal");
        return Ok(());
    }
    let data=JOURNAL.with_borrow(|j|j.as_ref().filter(|j|Some(j.account)==account&&!j.entries.is_empty()).map(|j|{
        if tag==Hook::ExportJournalJson{j.export_json()}else{j.export_csv()}
    }));
    if let Some(data)=data{
        copy(&data);
        notify(if tag==Hook::ExportJournalJson{"Journal JSON copy requested"}else{"Journal CSV copy requested"});
    }else{notify("No retained journal entries to export");}
    Ok(())
}
fn journal_view(root:&Node)->Result<(),String>{
    let kind=HistoryKind::Journal;
    let filter=JOURNAL_FILTER.get();
    let (p,rows,total)=JOURNAL.with_borrow(|j|{
        let p=kind.slice(j.as_ref().map_or(0,journal_count));
        let rows=j.as_ref().map(|j|p.newest_matching(&j.entries,|r|filter.matches(r.event)).cloned().collect::<Vec<_>>()).unwrap_or_default();
        (p,rows,j.as_ref().map_or(0,|j|j.entries.len()))
    });
    let heading=row()?;
    text(&heading,"Retained observations",TextStyle::Heading,Some(ICE))?;
    for (tag,label) in [(Hook::ExportJournalJson,"Copy JSON"),(Hook::ExportJournalCsv,"Copy CSV")]{
        let mut component=button(label,false);
        if let Component::Button(b)=&mut component{b.disabled=total==0;}
        heading.insert(&node(tag,component)?,None);
    }
    root.insert(&heading,None);
    text(root,"Export includes all retained entries · no account/message IDs.",TextStyle::Muted,None)?;
    let filters=node(Hook::Static,Component::Row(stack(Space::Xs,Align::Center,true)))?;
    for (tag,f,label) in JOURNAL_FILTERS{filters.insert(&node(tag,button(label,filter==f))?,None);}
    root.insert(&filters,None);
    if total>0{text(root,&lf!("{} of {} retained","{} из {} сохранённых",p.total,total),TextStyle::Muted,None)?;}
    if filter==journal::EventFilter::Throws{text(root,"Includes cooldown and empty-inventory responses.",TextStyle::Muted,None)?;}
    history_controls(root,kind,p)?;
    if rows.is_empty(){
        let status=JOURNAL_STATUS.with_borrow(|s|*s);
        text(root,if total>0{"No observations match this filter."}else if ui_state::storage_count_known(status){"No saved observations yet."}else{"Journal history unavailable."},TextStyle::Muted,None)?;
    }
    else{
        let table=grid_node(4)?;
        for label in ["RECEIVED UTC","EVENT","SNOWBALLS","COINS"]{cell(&table,label,TextStyle::Label,None)?;}
        let mut previous=None;
        for e in rows{
            let boundary=previous.is_some_and(|s|s!=e.segment);
            previous=Some(e.segment);
            cell(&table,&utc(e.time),TextStyle::Body,if boundary{Some(ICE)}else{None})?;
            let event=locale::event(PREFERENCES.get().language,e.event);
            let event=if boundary{format!("│ {event}")}else{event};
            let color=match e.event{journal::Event::Hit=>GREEN,journal::Event::Collect(_)=>ICE,journal::Event::Miss=>VIOLET,journal::Event::Purchase{..}|journal::Event::CollectCooldown|journal::Event::ThrowCooldown|journal::Event::Empty=>GOLD,_=>ICE};
            cell(&table,&event,TextStyle::Body,Some(color))?;
            cell(&table,&format!("{}/{}",e.balls,e.capacity),TextStyle::Body,None)?;
            cell(&table,&e.coins.to_string(),TextStyle::Body,Some(GOLD))?;
        }
        root.insert(&table,None);
    }
    text(root,"Newest first · receipt times · │ segment change within page.",TextStyle::Muted,None)?;
    text(root,"Unobserved events are not reconstructed; older recorded events may be evicted.",TextStyle::Muted,None)?;
    let status=JOURNAL_STATUS.with_borrow(|s|*s);
    if ui_state::storage_display(status).1{text(root,status,TextStyle::Muted,Some(GOLD))?;}
    Ok(())
}
fn copy_diagnostics()->Result<(),String>{
    let account=sync_account();
    if DIAGNOSTIC_SECTION.get()==Hook::DiagnosticSettings||!PAGE.with_borrow(|p|p.as_ref().is_some_and(|p|p.screen==Hook::Diagnostics&&p.view.body_valid()&&p.account==account&&p.account_epoch==ACTION_EPOCH.get().account)){return Ok(());}
    if DIAGNOSTIC_SECTION.get()==Hook::DiagnosticPerformance{
        let data=PERF.with_borrow(|r|r.render(VERSION,&sunbird_version(),PERF_ENABLED.get()));
        copy(&data);notify("Redacted diagnostics copy requested");return Ok(());
    }
    let t=TRACKER.with_borrow(|t|t.view());
    let board_counts=BOARD.with_borrow(|b|std::array::from_fn(|i|b[i].as_ref().map_or(0,|b|b.rows.len())));
    let rank_counts=Metric::ALL.map(rank_count);
    let (journal_count,journal_total)=JOURNAL.with_borrow(|j|j.as_ref().map_or((0,0),|j|(j.entries.len(),j.cumulative().observations)));
    let report=ui_state::DiagnosticReport{
        account_available:account.is_some(),live_state:t.state.is_some(),stale:t.stale.is_some(),rejection_present:t.last_rejection.is_some(),
        parser:[u64::from(t.accepted),u64::from(t.duplicates),u64::from(t.rejected),t.seen_len() as u64,u64::from(t.cooldowns)],
        updates:[UPDATE_ROUTED.get(),UPDATE_IGNORED.get(),UPDATE_UNCERTAIN.get()],
        owners:[OWNER_VERIFIED.get(),OWNER_FOREIGN.get(),OWNER_UNVERIFIED.get()],
        restored_skipped:RESTORED_SKIPPED.get(),board_rejected:BOARD_REJECTED.with_borrow(|n|*n),
        board_counts,rank_counts,archive_count:ARCHIVE.with_borrow(|a|a.as_ref().map_or(0,|a|a.records.len())),
        journal_count,journal_total,quote_count:HISTORY.with_borrow(|h|h.as_ref().map_or(0,|h|h.quotes.len())),
        ui_errors:UI_ERRORS.get(),composer_registered:QUICK_ENTRY.with_borrow(|q|q.is_some()),
        shortcut_registered:SHORTCUT_HANDLE.with_borrow(|h|h.is_some()),shortcut_callbacks:SHORTCUT_PRESSES.get(),
    };
    let statuses=diagnostic_storage_statuses();
    let data=report.render(VERSION,&sunbird_version(),statuses);
    copy(&data);notify("Redacted diagnostics copy requested");
    Ok(())
}
/// Build both figures and their corresponding indicators in the same
/// columns. No cross-grid alignment or assumed host justify/width support.
fn overview_metrics(root:&Node,s:&Stats)->Result<(),String>{
    text(root,"Account statistics",TextStyle::Heading,None)?;
    let indicators=grid_node(2)?;
    for (label,value,color) in [("BALANCE",s.coins,GOLD),("TOTAL HITS",s.hits,GREEN)]{
        let metric=metric_column()?;
        text(&metric,label,TextStyle::Label,None)?;
        text(&metric,&grouped(u128::from(value)),TextStyle::Heading,Some(color))?;
        indicators.insert(&metric,None);
    }
    let inv=compact_column()?;
    text(&inv,"INVENTORY",TextStyle::Label,None)?;
    text(&inv,&format!("{} / {}",s.balls,s.capacity),TextStyle::Heading,Some(ICE))?;
    inventory_bar(&inv,s.balls,s.capacity)?;
    if s.capacity>0{
        text(&inv,&decimal_ui(lf!("{:.1}% filled","Заполнено {:.1}%",100.0*f64::from(s.balls)/f64::from(s.capacity))),TextStyle::Muted,None)?;
    }
    indicators.insert(&inv,None);
    let acc=compact_column()?;
    text(&acc,"ACCURACY",TextStyle::Label,None)?;
    let accuracy=ui_state::accuracy(s.hits,s.misses).map_or("—".to_owned(),|p|decimal_ui(format!("{p:.1}%")));
    text(&acc,&accuracy,TextStyle::Heading,Some(VIOLET))?;
    if let Some(fill)=ui_state::accuracy_fill(s.hits,s.misses){
        inventory_bar(&acc,fill,1000)?;
    }else{text(&acc,"No recorded throws",TextStyle::Muted,None)?;}
    text(&acc,&lf!("Misses: {} · Listed chance: {}%","Промахи: {} · Заявленный шанс: {}%",s.misses,s.chance),TextStyle::Muted,None)?;
    indicators.insert(&acc,None);root.insert(&indicators,None);
    text(root,&lf!("Collected: {} · Times hit by others: {}","Собрано: {} · Попадания по вам: {}",grouped(u128::from(s.collected)),grouped(u128::from(s.times_hit))),TextStyle::Muted,None)?;
    Ok(())
}
fn freshness_details(root:&Node)->Result<(),String>{
    let freshness=FRESHNESS.get();let clock=now();
    let stamp=|t:Option<u64>|t.map_or(tr("Not observed this account session").to_owned(),|ms|receipt_label(ms,clock));
    text(root,&lf!("Last accepted state: {}","Последнее принятое состояние: {}",stamp(freshness.accepted)),TextStyle::Body,None)?;
    text(root,&lf!("Last verified /stats: {}","Последний подтверждённый /stats: {}",stamp(freshness.stats)),TextStyle::Body,None)?;
    text(root,"Receipt age is not a freshness guarantee. Refresh redraws local data only.",TextStyle::Muted,None)?;
    Ok(())
}
fn overview_receipt(root:&Node)->Result<(),String>{
    let (label,color)=match ui_state::receipt_age(FRESHNESS.get().accepted,now()){
        ui_state::ReceiptAge::Elapsed(age)=>(lf!("Accepted snapshot · {} ago","Данные получены · {} назад",display_span(age)),GREEN),
        ui_state::ReceiptAge::Unknown=>(tr("Accepted snapshot · receipt time unavailable").to_owned(),GOLD),
        ui_state::ReceiptAge::ClockReversed=>(tr("Accepted snapshot · clock moved backwards").to_owned(),GOLD),
    };
    text(root,&label,TextStyle::Label,Some(color))
}
fn archive_view(root:&Node,archive:Option<&Archive>,save_status:&str)->Result<(),String>{
        divider(root)?;
        let kind=HistoryKind::Archive;
        let only=ARCHIVE_THROWS.get();
        let p=kind.slice(archive.map_or(0,archive_count));
        if let Some(a)=archive{
            let history=grid_node(5)?;
            for label in ["SAVED UTC","THROWS","HITS","ACCURACY","COINS EARNED"]{
                let c=column()?;text(&c,label,TextStyle::Label,None)?;history.insert(&c,None);
            }
            for r in p.newest_matching(&a.records,|r|!only||r.has_throws()){
                let accuracy=ui_state::accuracy(r.hits,r.misses).map_or("—".to_owned(),|v|decimal_ui(format!("{v:.1}%")));
                for value in [utc(r.time),(u64::from(r.hits)+u64::from(r.misses)).to_string(),r.hits.to_string(),accuracy,r.earned.to_string()]{
                    let c=column()?;text(&c,&value,TextStyle::Body,None)?;history.insert(&c,None);
                }
            }
            if !a.records.is_empty(){
                text(root,"Saved segments",TextStyle::Heading,Some(ICE))?;
                let filters=row()?;
                for (tag,label,active) in [(Hook::ArchiveFilterAll,"All",!only),(Hook::ArchiveFilterThrows,"With throws",only)]{
                    filters.insert(&node(tag,button(label,active))?,None);
                }
                root.insert(&filters,None);
                text(root,&lf!("{} of {} saved segments","{} из {} сохранённых сегментов",p.total,a.records.len()),TextStyle::Muted,None)?;
                text(root,"Newest first · includes current if saved.",TextStyle::Muted,None)?;
                if p.total==0{text(root,"No saved segments with throws.",TextStyle::Muted,None)?;}
                else{
                    history_controls(root,kind,p)?;
                    text(root,"Gross throw earnings · not net flow.",TextStyle::Muted,None)?;
                    root.insert(&history,None);
                }
                if SESSION_DETAILS.get(){text(root,"Archive rows record gross throw earnings only, not net flow or full purchase history.",TextStyle::Muted,None)?;text(root,"Zero throws does not establish zero activity.",TextStyle::Muted,None)?;}
            }else{
                text(root,if ui_state::storage_count_known(save_status){"No saved observation segments yet."}else{"Saved observation segments unavailable."},TextStyle::Muted,None)?;
                if ui_state::storage_display(save_status).1{text(root,save_status,TextStyle::Muted,Some(GOLD))?;}
            }
        }else{text(root,save_status,TextStyle::Muted,None)?;text(root,"Saved observation segments unavailable.",TextStyle::Muted,None)?;}
    Ok(())
}
const DIAGNOSTIC_SECTIONS:[(Hook,&str);4]=[(Hook::DiagnosticStatus,"Status"),(Hook::DiagnosticStorage,"Storage"),(Hook::DiagnosticPerformance,"Performance"),(Hook::DiagnosticSettings,"Settings")];
fn diagnostic_storage_statuses()->[&'static str;8]{
    let boards=BOARD_STATUS.with_borrow(|s|*s);let ranks=EXTRA_RANK_STATUS.with_borrow(|s|*s);
    [SAVE_STATUS.with_borrow(|s|*s),JOURNAL_STATUS.with_borrow(|s|*s),HISTORY_STATUS.with_borrow(|s|*s),
        boards[0],boards[1],boards[2],ranks[0],ranks[1]]
}
fn diagnostics_status_view(root:&Node,t:&TrackerView)->Result<(),String>{
    text(root,"Runtime and observation state",TextStyle::Heading,Some(ICE))?;
    text(root,&lf!("Sunbird host: {} · WASM","Хост Sunbird: {} · WASM",sunbird_version()),TextStyle::Body,None)?;
    let account=ACCOUNT.with_borrow(|a|a.is_some());
    let state=if !account{"Waiting for account"}else if t.stale.is_some(){"STALE · Last accepted snapshot; run /stats again"}else if t.state.is_none(){"Waiting for a fresh self /stats"}else{"Accepted snapshot available"};
    text(root,state,TextStyle::Body,Some(if account&&t.state.is_some()&&t.stale.is_none(){GREEN}else{GOLD}))?;
    text(root,"Incoming gateway only",TextStyle::Muted,None)?;
    freshness_details(root)?;
    divider(root)?;text(root,"Parser",TextStyle::Heading,Some(ICE))?;
    let entries=t.seen_len().to_string();let accepted=t.accepted.to_string();let duplicates=t.duplicates.to_string();let rejected=t.rejected.to_string();let cooldowns=t.cooldowns.to_string();
    grid_metrics(root,4,&[("ACCEPTED",&accepted,GREEN),("REJECTED",&rejected,if t.rejected>0{GOLD}else{ICE}),("DUPLICATES",&duplicates,ICE),("COOLDOWNS",&cooldowns,ICE)])?;
    let limit=core::MAX_SEEN;
    text(root,&lf!("Deduplication: {entries}/{limit} tracked responses","Дедупликация: {entries}/{limit} ответов"),TextStyle::Muted,None)?;
    if t.seen_len()>=limit/2{
        text(root,&lf!("Recent evidence is bounded; older uncertain responses require a fresh /stats.","Хранится ограниченное окно недавних ответов; неопределённые старые события требуют нового /stats."),TextStyle::Muted,None)?;
    }
    text(root,t.stale.unwrap_or("No parser warning"),TextStyle::Body,Some(if t.stale.is_some(){GOLD}else{ICE}))?;
    text(root,&lf!("Reconciliation: {}","Сверка: {}",tr(t.reconciliation)),TextStyle::Muted,None)?;
    if let Some(reason)=t.last_rejection{let reason=tr(reason);text(root,&lf!("Last rejection (this account session): {reason}","Последнее отклонение (сеанс аккаунта): {reason}"),TextStyle::Body,Some(GOLD))?;}
    divider(root)?;text(root,"Message updates",TextStyle::Heading,Some(ICE))?;
    let updates=grid_node(3)?;
    for (label,n) in [("ROUTED",UPDATE_ROUTED.get()),("IGNORED",UPDATE_IGNORED.get()),("UNCERTAIN",UPDATE_UNCERTAIN.get())]{
        let col=metric_column()?;text(&col,label,TextStyle::Label,None)?;text(&col,&n.to_string(),TextStyle::Heading,Some(if label=="UNCERTAIN"&&n>0{GOLD}else{ICE}))?;updates.insert(&col,None);
    }
    root.insert(&updates,None);
    if DIAGNOSTIC_DETAILS.get(){text(root,"Routed is not accepted. Partial patches are not merged; uncertain known edits require fresh stats.",TextStyle::Muted,None)?;}
    text(root,"Stats owner checks",TextStyle::Heading,Some(ICE))?;
    let owners=grid_node(3)?;
    for (label,n) in [("VERIFIED",OWNER_VERIFIED.get()),("FOREIGN",OWNER_FOREIGN.get()),("UNVERIFIED",OWNER_UNVERIFIED.get())]{
        let col=metric_column()?;text(&col,label,TextStyle::Label,None)?;text(&col,&n.to_string(),TextStyle::Heading,Some(if label=="UNVERIFIED"&&n>0{GOLD}else{ICE}))?;owners.insert(&col,None);
    }
    root.insert(&owners,None);
    if DIAGNOSTIC_DETAILS.get(){text(root,"Verified means subject identity matched, not that numeric fields were accepted. No subject IDs are logged.",TextStyle::Muted,None)?;}
    text(root,&lf!("Saved-history boundary · {} old personal responses skipped","Граница истории · пропущено старых личных ответов: {}",RESTORED_SKIPPED.get()),TextStyle::Body,None)?;
    if DIAGNOSTIC_DETAILS.get(){text(root,"On account load, the newer valid archive or journal message sets the boundary. History is not live state; fresh stats are required.",TextStyle::Muted,None)?;}
    divider(root)?;text(root,"UI and storage summary",TextStyle::Heading,Some(ICE))?;
    let errors=UI_ERRORS.get();
    text(root,&lf!("UI errors since plugin load: {errors}","Ошибок интерфейса с загрузки: {errors}"),TextStyle::Body,Some(if errors>0{GOLD}else{ICE}))?;
    let attention=diagnostic_storage_statuses().into_iter().filter(|s|ui_state::storage_display(s).1).count();
    text(root,&lf!("Storage statuses to inspect: {attention} / 8","Состояний хранилищ для проверки: {attention} / 8"),TextStyle::Body,Some(if attention>0{GOLD}else{ICE}))?;
    if DIAGNOSTIC_DETAILS.get(){text(root,"See Storage for counts and write status; queued writes are not disk confirmation.",TextStyle::Muted,None)?;}
    Ok(())
}
fn diagnostics_storage_view(root:&Node)->Result<(),String>{
    text(root,"Local storage",TextStyle::Heading,Some(ICE))?;
    let statuses=diagnostic_storage_statuses();
    let archive=ARCHIVE.with_borrow(|a|a.as_ref().map(|a|a.records.len()));
    let journal=JOURNAL.with_borrow(|j|j.as_ref().map(|j|(j.entries.len(),j.cumulative().observations)));
    let catalog=HISTORY.with_borrow(|h|h.as_ref().map(|h|(h.quotes.len(),h.ranks.len())));
    let boards:[Option<usize>;3]=BOARD.with_borrow(|b|std::array::from_fn(|i|b[i].as_ref().map(|b|b.rows.len())));
    let ranks:[Option<usize>;2]=EXTRA_RANK.with_borrow(|r|std::array::from_fn(|i|r[i].as_ref().map(|r|r.ranks.len())));
    let count=|v:Option<usize>,limit:usize|v.map_or(("—".to_owned(),false),|n|(decimal_ui(format!("{n} / {limit} · {:.0}%",100.0*n as f64/limit as f64)),n.saturating_mul(5)>=limit.saturating_mul(4)));
    let labels=["Segment archive","Event journal","Catalog","Hits rank history","Hits snapshots","Coins snapshots","Pelted snapshots","Coins rank history","Pelted rank history"];
    let row_statuses=[statuses[0],statuses[1],statuses[2],statuses[2],statuses[3],statuses[4],statuses[5],statuses[6],statuses[7]];
    let counts=[
        count(archive,archive::LIMIT),
        count(journal.map(|(n,_)|n),journal::LIMIT),
        count(catalog.map(|(q,_)|q),history::QUOTE_LIMIT),
        count(catalog.map(|(_,r)|r),history::RANK_LIMIT),
        count(boards[0],board::LIMIT),count(boards[1],board::LIMIT),count(boards[2],board::LIMIT),
        count(ranks[0],history::RANK_LIMIT),count(ranks[1],history::RANK_LIMIT),
    ];
    let table=grid_node(3)?;
    for label in ["DATA","IN MEMORY","STATUS"]{cell(&table,label,TextStyle::Label,None)?;}
    for ((label,(n,near_full)),status) in labels.into_iter().zip(counts).zip(row_statuses){
        let (short,attention)=ui_state::storage_display(status);
        cell(&table,label,TextStyle::Body,None)?;
        let known=ui_state::storage_count_known(status);
        cell(&table,if known{&n}else{"—"},TextStyle::Body,if known&&near_full{Some(GOLD)}else{None})?;
        cell(&table,short,TextStyle::Body,Some(if attention{GOLD}else{ICE}))?;
    }
    root.insert(&table,None);
    if DIAGNOSTIC_DETAILS.get(){text(root,"Catalog and Hits rank share one storage record. — means unavailable.",TextStyle::Muted,None)?;}
    else{text(root,"— means unavailable.",TextStyle::Muted,None)?;}
    if let Some((retained,total))=journal.filter(|_|ui_state::storage_count_known(statuses[1])){
        let evicted=total.saturating_sub(retained as u64);
        text(root,&lf!("Journal · cumulative {total} · retained {retained} · evicted {evicted}","Журнал · накоплено {total} · сохранено {retained} · вытеснено {evicted}"),TextStyle::Body,None)?;
    }
    text(root,"Segment archive · prior eviction count unknown.",TextStyle::Muted,None)?;
    for (label,status) in labels.into_iter().zip(row_statuses){
        if ui_state::storage_display(status).1{
            text(root,&format!("{}: {}",tr(label),tr(status)),TextStyle::Muted,Some(GOLD))?;
        }
    }
    text(root,"A missing storage result can mean absent data or a read error; queued writes are not disk confirmation.",TextStyle::Muted,None)?;
    divider(root)?;text(root,"Observation validation",TextStyle::Heading,Some(ICE))?;
    text(root,&lf!("Leaderboard: {} rejected","Рейтинг: отклонено {}",BOARD_REJECTED.with_borrow(|n|*n)),TextStyle::Body,None)?;
    text(root,SHOP_STATUS.with_borrow(|s|*s),TextStyle::Body,None)?;
    Ok(())
}
fn settings_view(root:&Node)->Result<(),String>{
        let p=PREFERENCES.get();
        text(root,"Interface language",TextStyle::Heading,None)?;
        let languages=row()?;
        languages.insert(&node(Hook::LanguageEnglish,button("English",p.language==Language::English))?,None);
        languages.insert(&node(Hook::LanguageRussian,button("Русский",p.language==Language::Russian))?,None);
        root.insert(&languages,None);
        text(root,"Language applies to the interface only; commands and exports stay English.",TextStyle::Muted,None)?;
        divider(root)?;text(root,"Composer button",TextStyle::Heading,None)?;
        let composer=row()?;
        text(&composer,QUICK_STATUS.with_borrow(|s|*s),TextStyle::Body,Some(if p.composer&&!QUICK_ENTRY.with_borrow(|q|q.is_some()){GOLD}else{ICE}))?;
        composer.insert(&node(Hook::ComposerToggle,button(if p.composer{"Disable Composer button"}else{"Enable Composer button"},p.composer))?,None);
        if p.composer&&!QUICK_ENTRY.with_borrow(|q|q.is_some()){
            composer.insert(&node(Hook::ComposerRetry,button("Retry Composer",false))?,None);
        }
        root.insert(&composer,None);
        let enabled=SHORTCUT_HANDLE.with_borrow(|h|h.is_some());
        divider(root)?;text(root,"Keyboard shortcut",TextStyle::Heading,None)?;
        text(root,"Shortcut preset",TextStyle::Label,None)?;
        let options=row()?;
        for (preset,tag) in ui_state::ShortcutPreset::ALL.into_iter().zip([Hook::ShortcutSeven,Hook::ShortcutEight,Hook::ShortcutNine]){
            let mut component=button(preset.label(),p.shortcut==preset);
            if let Component::Button(b)=&mut component{b.disabled=enabled;}
            options.insert(&node(tag,component)?,None);
        }
        root.insert(&options,None);
        let label=format!("{} {}",tr(if enabled{"Disable"}else{"Enable"}),p.shortcut.label());
        root.insert(&node(Hook::ShortcutToggle,button(&label,enabled))?,None);
        text(root,&lf!("{} · callbacks: {}","{} · срабатываний: {}",tr(SHORTCUT_STATUS.with_borrow(|s|*s)),SHORTCUT_PRESSES.get()),TextStyle::Body,None)?;
        text(root,"Desktop only · disable before changing preset. Shortcut off after reload.",TextStyle::Muted,None)?;
        text(root,"Focused client only; shortcut conflicts may go undetected.",TextStyle::Muted,None)?;
        divider(root)?;text(root,"Saved preferences",TextStyle::Heading,None)?;
        text(root,PREF_STATUS.get(),TextStyle::Body,None)?;
        root.insert(&node(Hook::PreferencesReset,button("Reset UI preferences",false))?,None);
        text(root,"Reset: English, Composer on, Ctrl+Alt+9, shortcut off. Game history is untouched.",TextStyle::Muted,None)?;
    Ok(())
}
fn performance_view(root:&Node)->Result<(),String>{
    let enabled=PERF_ENABLED.get();
    text(root,"Economy performance",TextStyle::Heading,Some(ICE))?;
    text(root,"Opt-in local measurements; cleared on account change or reload.",TextStyle::Muted,None)?;
    let controls=row()?;
    planner_button(&controls,Hook::PerfToggle,if enabled{"Disable measurements"}else{"Enable measurements"},enabled,false)?;
    planner_button(&controls,Hook::PerfReset,"Reset measurements",false,false)?;
    root.insert(&controls,None);
    text(root,"Guest timings only; host clock has millisecond resolution and may jump.",TextStyle::Muted,None)?;
    text(root,"Zero means below clock resolution; backward samples and unsuccessful requests are counted separately.",TextStyle::Muted,None)?;
    text(root,"Unavailable Endgame comparisons also count as unsuccessful; this does not imply a calculation error.",TextStyle::Muted,None)?;
    text(root,"Tree construction excludes host layout and visible frame latency.",TextStyle::Muted,None)?;
    divider(root)?;
    text(root,"Isolated synthetic probes",TextStyle::Heading,Some(ICE))?;
    text(root,"One task per press; may briefly block UI. No live account or game actions.",TextStyle::Muted,None)?;
    text(root,"Fixed new-player fixture; strategy = Fastest MAX; 1h at 5s or 12h at 3s. MAX uses a fixed full plan, not a search.",TextStyle::Muted,None)?;
    let controls=row()?;
    for (tag,label) in [(Hook::PerfHour,"Strategy 1h"),(Hook::PerfLong,"Strategy 12h"),(Hook::PerfForecast,"Fixed MAX 12h"),(Hook::PerfPayback,"Payback 12h")]{
        planner_button(&controls,tag,label,false,!enabled)?;
    }
    root.insert(&controls,None);
    divider(root)?;
    PERF.with_borrow(|report|{
        if !performance::Metric::ALL.into_iter().any(|m|report.sample(m).present()){
            text(root,"No measurements yet.",TextStyle::Muted,None)?;
        }
        for m in performance::Metric::ALL{
            let v=report.sample(m);
            if !v.present(){continue;}
            text(root,m.label(),TextStyle::Body,Some(ICE))?;
            let mean=v.mean().map(|n|decimal_ui(format!("{n:.2}"))).unwrap_or_else(||"—".to_owned());
            let max=if v.count==0{"—".to_owned()}else{v.max_ms.to_string()};
            text(root,&lf!("Samples: {} · Mean: {} ms · Max: {} ms","Замеры: {} · Среднее: {} мс · Макс.: {} мс",v.count,mean,max),TextStyle::Muted,None)?;
            text(root,&lf!("Zero: {} · Clock reversed: {} · Unsuccessful: {}","Нулевые: {} · Часы назад: {} · Неуспешные: {}",v.zero,v.reversed,v.unsuccessful),TextStyle::Muted,None)?;
            if v.max_actions>0{text(root,&lf!("Max simulated actions: {}","Макс. действий модели: {}",grouped(u128::from(v.max_actions))),TextStyle::Muted,None)?;}
        }
        Ok::<(),String>(())
    })?;
    text(root,"Copy diagnostics exports timing aggregates, not account values.",TextStyle::Muted,None)?;
    Ok(())
}
fn performance_press(tag:Hook)->Result<(),String>{
    if !diagnostics_active()||DIAGNOSTIC_SECTION.get()!=Hook::DiagnosticPerformance{return Ok(());}
    match tag{
        Hook::PerfToggle=>PERF_ENABLED.set(!PERF_ENABLED.get()),
        Hook::PerfReset=>PERF.set(performance::Report::new()),
        _ if !PERF_ENABLED.get()=>return Ok(()),
        _=>{
            let probe=match tag{
                Hook::PerfHour=>performance::Probe::Hour,
                Hook::PerfLong=>performance::Probe::Long,
                Hook::PerfForecast=>performance::Probe::Forecast,
                Hook::PerfPayback=>performance::Probe::Payback,
                _=>return Ok(()),
            };
            let ok=PERF.with_borrow_mut(|report|performance::run_probe(probe,now,report));
            if !ok{notify("Synthetic probe unsuccessful.");}
        }
    }
    update(Hook::Diagnostics)
}
fn diagnostics_view(root:&Node,t:&TrackerView)->Result<(),String>{

    if DIAGNOSTIC_SECTION.get()!=Hook::DiagnosticSettings&&DIAGNOSTIC_DETAILS.get(){
        text(root,"Copy: aggregate counts only · no IDs, raw messages or paths.",TextStyle::Muted,None)?;
    }
    match DIAGNOSTIC_SECTION.get(){
        Hook::DiagnosticStorage=>diagnostics_storage_view(root),
        Hook::DiagnosticPerformance=>performance_view(root),
        Hook::DiagnosticSettings=>settings_view(root),
        _=>{
            diagnostics_status_view(root,t)?;
            divider(root)?;
            text(root,"Companion bridge (experimental)",TextStyle::Heading,Some(ICE))?;
            text(root,"Opt-in local diagnostic stream. No commands are sent.",TextStyle::Muted,None)?;
            let (live,publishing,status,ack,time)=BRIDGE_SESSION.with_borrow(|s|(s.live(),s.publishing(),s.status,s.last_ack,s.last_ack_time));
            text(root,status,TextStyle::Body,Some(if publishing{ICE}else{GOLD}))?;
            if let Some(seq)=ack{
                text(root,&lf!("Last acknowledged frame: {seq}","Последний подтверждённый кадр: {seq}"),TextStyle::Label,None)?;
            }
            if let Some(time)=time{
                text(root,&lf!("Acknowledged: {} · not a heartbeat","Подтверждение: {} · не проверка связи",receipt_label(time,now())),TextStyle::Muted,None)?;
            }
            let controls=row()?;
            for (tag,label,enabled) in [
                (Hook::BridgeStart,"Start diagnostic stream",!live&&!BRIDGE_BUSY.get()),
                (Hook::BridgeSnapshot,"Send Tracker snapshot",publishing),
                (Hook::BridgeStop,"Stop diagnostic stream",publishing)]{
                let mut c=button(label,false);
                if let Component::Button(b)=&mut c{b.disabled=!enabled;}
                controls.insert(&node(tag,c)?,None);
            }
            root.insert(&controls,None);
            text(root,"Refresh redraws connection status. An idle stream is not proof of connectivity.",TextStyle::Muted,None)?;
            Ok(())
        },
    }
}
// Secondary controls are siblings of the scroll host. A short outer
// modal may still scroll; host layout needs live verification.
fn secondary_navigation(screen:Hook)->Result<Option<Node>,String>{
    if !matches!(screen,Hook::Leaderboard|Hook::Session|Hook::Economy|Hook::Diagnostics){return Ok(None);}
    let root=compact_column()?;
    let nav=row()?;
    match screen{
        Hook::Leaderboard=>{
            let metric=BOARD_METRIC.with_borrow(|m|*m);
            let section=BOARD_SECTION.with_borrow(|s|*s);
            let categories=node(Hook::Static,Component::Row(stack(Space::Xs,Align::Center,true)))?;
            for (tag,m) in METRIC_TABS{categories.insert(&node(tag,button(m.label(),m==metric))?,None);}
            nav.insert(&categories,None);
            let views=node(Hook::Static,Component::Row(stack(Space::Xs,Align::Center,true)))?;
            for (tag,s,label) in BOARD_SECTIONS{views.insert(&node(tag,button(label,s==section))?,None);}
            nav.insert(&views,None);
            root.insert(&nav,None);
            if section!=BoardSection::History{
                let periods=row()?;let window=BOARD_WINDOW.with_borrow(|w|*w);
                for (tag,w) in WINDOW_TABS{periods.insert(&node(tag,button(w.label(),w==window))?,None);}
                periods.insert(&node(Hook::BoardDetails,button(if BOARD_DETAILS.get(){"Hide methodology"}else{"Show methodology"},BOARD_DETAILS.get()))?,None);
                root.insert(&periods,None);
            }
        },
        Hook::Session=>{
            let section=SESSION_SECTION.with_borrow(|s|*s);
            for (tag,s,label) in SESSION_SECTIONS{nav.insert(&node(tag,button(label,s==section))?,None);}
            if section!=SessionSection::Journal{nav.insert(&node(Hook::SessionDetails,button(if SESSION_DETAILS.get(){"Hide methodology"}else{"Show methodology"},SESSION_DETAILS.get()))?,None);}
            root.insert(&nav,None);
        },
        Hook::Economy=>{
            let section=ECONOMY_SECTION.with_borrow(|s|*s);
            // All existing section hooks remain visible and reachable.
            // Separate core workflows from reference/legacy tools.
            for &(tag,s,label) in &ECONOMY_SECTIONS[..3]{
                nav.insert(&node(tag,button(label,s==section))?,None);
            }
            root.insert(&nav,None);
            let tools=node(Hook::Static,Component::Row(stack(Space::Xs,Align::Center,true)))?;
            for &(tag,s,label) in &ECONOMY_SECTIONS[3..]{
                tools.insert(&node(tag,button(label,s==section))?,None);
            }
            tools.insert(&node(Hook::EconomyDetails,button(if ECONOMY_DETAILS.get(){"Hide methodology"}else{"Show methodology"},ECONOMY_DETAILS.get()))?,None);
            root.insert(&tools,None);
        },
        Hook::Diagnostics=>{
            for (tag,label) in DIAGNOSTIC_SECTIONS{nav.insert(&node(tag,button(label,DIAGNOSTIC_SECTION.get()==tag))?,None);}
            if DIAGNOSTIC_SECTION.get()!=Hook::DiagnosticSettings{
                nav.insert(&node(Hook::CopyDiagnostics,button("Copy diagnostics",false))?,None);
                nav.insert(&node(Hook::DiagnosticDetails,button(if DIAGNOSTIC_DETAILS.get(){"Hide details"}else{"Show details"},DIAGNOSTIC_DETAILS.get()))?,None);
            }
            root.insert(&nav,None);
        },
        _=>{},
    }
    Ok(Some(root))
}
fn content(screen: Hook) -> Result<Node,String>{
    sync_account();
    let t=TRACKER.with_borrow(|t|t.view());
    let root=compact_column()?;
    let save_status=SAVE_STATUS.with_borrow(|s|*s);
    // The modal title carries the version; all screens start with their
    // own navigation/content, not a duplicate build label.
    if screen==Hook::Diagnostics{
        diagnostics_view(&root,&t)?;
        return Ok(root);
    }
    if screen==Hook::Leaderboard{board_view(&root)?;return Ok(root);}
    if screen==Hook::Economy{
        economy_view(&root,&t)?;
        return Ok(root);
    }
    if screen==Hook::Session{
        let section=SESSION_SECTION.with_borrow(|v|*v);

        if section==SessionSection::Journal{
            journal_view(&root)?;return Ok(root);
        }
        if section==SessionSection::Analytics{journal_summary_view(&root)?;return Ok(root);}
    }
    let archive=if screen==Hook::Session||t.state.is_none(){ARCHIVE.with_borrow(Clone::clone)}else{None};
    let Some(s)=t.state else{
        if let Some(r)=archive.as_ref().and_then(Archive::last){
            text(&root,"HISTORICAL · Not current · Fresh /stats required",TextStyle::Heading,Some(GOLD))?;
            if screen==Hook::Overview{
                overview_metrics(&root,&r.stats)?;
            }else{
                let coins=r.stats.coins.to_string();let balls=format!("{} / {}",r.stats.balls,r.stats.capacity);
                let hits=r.stats.hits.to_string();let misses=r.stats.misses.to_string();
                grid(&root,&[("BALANCE",&coins,GOLD),("INVENTORY",&balls,ICE),("TOTAL HITS",&hits,GREEN),("TOTAL MISSES",&misses,VIOLET)])?;
            }
            text(&root,&lf!("Saved: {} · Segment: {} hits / {} misses · {} coins earned","Сохранено: {} · сегмент: {} попад. / {} пром. · заработано {} монет",receipt_label(r.time,now()),r.hits,r.misses,r.earned),TextStyle::Body,None)?;
            text(&root,"Historical segment is not resumed or added to the current session.",TextStyle::Muted,None)?;
            divider(&root)?;
        }
        if ACCOUNT.with_borrow(|a|a.is_some()){
            text(&root,"Waiting for a fresh self /stats",TextStyle::Heading,Some(ICE))?;
            text(&root,"Run /stats with no target, then press Refresh.",TextStyle::Body,None)?;
        }else{text(&root,"Waiting for account",TextStyle::Heading,Some(GOLD))?;}
        if let Some(reason)=t.stale{text(&root,reason,TextStyle::Body,Some(GOLD))?;}
        if screen==Hook::Session{archive_view(&root,archive.as_ref(),save_status)?;}
        return Ok(root);
    };
    if let Some(reason)=t.stale{
        text(&root,"STALE · Last accepted snapshot; run /stats again",TextStyle::Heading,Some(GOLD))?;
        text(&root,reason,TextStyle::Body,None)?;
    }else{overview_receipt(&root)?;}
    match screen {
        Hook::Overview=>{
            // Primary snapshot values first, then upgrades; session context
            // stays secondary. Stale and historical warnings remain visible.
            overview_metrics(&root,&s)?;
            divider(&root)?;text(&root,"Upgrades",TextStyle::Heading,None)?;
            let ups=grid_node(2)?;
            let shovel=if t.stale.is_none(){
                SHOP.with_borrow(|q|q.as_ref().and_then(|q|q.input(&s)).map(|i|i.current[1]))
            }else{None};
            let effects=[
                lf!("Capacity: {}","Вместимость: {}",s.capacity),
                shovel.map_or_else(||tr("Current effect unknown · /upgrade").to_owned(),|n|lf!("{} per collect","{} за сбор",n)),
                lf!("{}% listed hit chance","Заявленный шанс: {}%",s.chance),
                lf!("{}s collect cooldown","Задержка сбора: {} с",s.cooldown),
            ];
            for (i,path) in [POCKET_ICON,SHOVEL_ICON,AIM_ICON,MITTEN_ICON].into_iter().enumerate(){
                upgrade(&ups,NAMES[i],s.upgrades[i].0,s.upgrades[i].1,path,&effects[i])?;
            }
            root.insert(&ups,None);divider(&root)?;
            text(&root,"Current segment",TextStyle::Heading,None)?;
            if t.stale.is_some(){
                text(&root,"Review paused until a fresh /stats.",TextStyle::Body,Some(GOLD))?;
            }else{
                if let Some(p)=ui_state::accuracy(t.review.hits,t.review.misses){
                    text(&root,&decimal_ui(lf!("Accuracy: {p:.1}% · {} throws","Точность: {p:.1}% · бросков {}",t.review.throws())),TextStyle::Body,None)?;
                }else{text(&root,"No recorded throws",TextStyle::Muted,None)?;}
            }
         }
        Hook::Session=>{
            let details=SESSION_DETAILS.get();
            (||->Result<(),String>{
            if details{text(&root,t.reconciliation,TextStyle::Body,Some(ICE))?;}
            text(&root,"Current observation segment",TextStyle::Heading,Some(ICE))?;
            let span=OBSERVATION_SPAN.get();
            if let Some((first,last))=span.bounds(){
                if details{text(&root,&lf!("Accepted receipts: {} → {}","Принятые наблюдения: {} → {}",utc(first),utc(last)),TextStyle::Body,None)?;}
                let elapsed=span.elapsed().map_or(tr("Unavailable (clock moved backwards)").to_owned(),display_span);
                text(&root,&lf!("Observation span: {elapsed}{}","Интервал наблюдений: {elapsed}{}",tr(if t.stale.is_some(){" · paused"}else{""})),TextStyle::Body,Some(ICE))?;
            }else{text(&root,"Observation span unavailable.",TextStyle::Muted,None)?;}
            text(&root,"Receipt span · includes idle time",TextStyle::Muted,None)?;
            if details{text(&root,"First to last accepted state receipt; includes idle time, not active play time. Refresh and cooldowns do not extend it.",TextStyle::Muted,None)?;}
            if t.stale.is_some(){text(&root,"Review paused until a fresh /stats.",TextStyle::Body,None)?;return Ok(());}
            let n=t.review.throws();
            if n==0&&t.review.collections==0&&t.review.purchases==0&&t.review.coins==0&&t.review.spent==0&&t.review.collected==0{
                text(&root,&lf!("Balance: {} coins","Баланс: {} монет",grouped(u128::from(s.coins))),TextStyle::Body,Some(GOLD))?;
                text(&root,"No recorded gameplay in this segment yet.",TextStyle::Muted,None)?;
                return Ok(());
            }
            text(&root,&lf!("Opening balance {} · last accepted balance {}","Начальный баланс {} · последний принятый баланс {}",grouped(u128::from(t.review.opening_balance)),grouped(u128::from(s.coins))),TextStyle::Body,None)?;
            let earned=t.review.coins.to_string();let spent=t.review.spent.to_string();let net=format!("{:+}",t.review.net());
            let purchases=t.review.purchases.to_string();
            grid_metrics(&root,4,&[("EARNED",&earned,GREEN),("SPENT",&spent,GOLD),("NET OBSERVED FLOW",&net,ICE),("PURCHASES",&purchases,VIOLET)])?;
            let count=n.to_string();let h=t.review.hits.to_string();let m=t.review.misses.to_string();
            let collected=t.review.collected.to_string();
            grid_metrics(&root,4,&[("THROWS",&count,ICE),("HITS",&h,GREEN),("MISSES",&m,VIOLET),("COLLECTED",&collected,GREEN)])?;
            text(&root,&lf!("{} successful collect actions · observed segment only.","Успешных сборов: {} · только наблюдаемый сегмент.",t.review.collections),TextStyle::Muted,None)?;
            if details{text(&root,"Segment counters exclude earlier history and unobserved activity.",TextStyle::Muted,None)?;}
            if n==0{text(&root,"No verified throws in this segment.",TextStyle::Body,None)?;return Ok(());}
            divider(&root)?;
            let p=ui_state::accuracy(t.review.hits,t.review.misses).expect("nonempty throws");
            let probs=grid_node(2)?;
            let mean=t.review.mean_listed_chance().expect("nonempty throws");
            let mean_units=(mean*100.0).round() as u32;
            for (label,fill,value,color) in [("OBSERVED",ui_state::accuracy_fill(t.review.hits,t.review.misses).expect("nonempty throws"),decimal_ui(format!("{p:.1}%")),VIOLET),("MEAN LISTED DURING THROWS",(mean_units+5)/10,decimal_ui(format!("{mean:.1}%")),ICE)]{
                let c=compact_column()?;text(&c,label,TextStyle::Label,None)?;text(&c,&value,TextStyle::Heading,Some(color))?;inventory_bar(&c,fill,1000)?;probs.insert(&c,None);
            }
            root.insert(&probs,None);
            text(&root,&lf!("Current listed chance: {}% · may differ from earlier throws","Текущий заявленный шанс: {}% · может отличаться от прежних бросков",s.chance),TextStyle::Muted,None)?;
            if t.review.mixed_chance{
                text(&root,"Throws span different listed chances; observed accuracy and the throw-weighted mean are descriptive only. No common-probability interval is shown.",TextStyle::Muted,None)?;
            }else{
                if let Some((lo,hi))=ui_state::wilson95(t.review.hits,t.review.misses){
                    text(&root,&decimal_ui(lf!("95% Wilson interval: {lo:.1}–{hi:.1}% · listed during throws: {}%","95% интервал Уилсона: {lo:.1}–{hi:.1}% · заявлено при бросках: {}%",t.review.throw_chance.unwrap_or(s.chance))),TextStyle::Body,None)?;
                }
                text(&root,"95% Wilson · assumes independent throws; not a fairness test.",TextStyle::Muted,None)?;
                if details{text(&root,"Assumes independent outcomes at a common underlying probability. Small or incomplete samples limit interpretation; this is not a fairness test.",TextStyle::Muted,None)?;}
            }
            Ok(())
            })()?;
            archive_view(&root,archive.as_ref(),save_status)?;
        }
        _=>{}
    }
    if screen==Hook::Session&&SESSION_DETAILS.get(){
        divider(&root)?;text(&root,save_status,TextStyle::Muted,None)?;
    }
    Ok(root)
}
fn remember_screen(screen:Hook){
    let mut n=LAST_SCREEN.get();n.commit(screen);LAST_SCREEN.set(n);
}
fn show() -> Result<(), String> {show_at(None)}
fn show_at(explicit:Option<Hook>) -> Result<(), String> {
    PAGE.set(None);
    sync_account();
    let screen=LAST_SCREEN.get().resolve(explicit);
    let root = node(Hook::Root, Component::Column(stack(Space::Sm, Align::Stretch, false)))?;
    let tabs = node(Hook::Static,Component::Row(stack(Space::Sm,Align::Center,true)))?;
    let mut nav = Vec::new();
    for (tag, label) in TABS {
        let n = node(tag, button(label, tag == screen))?;
        tabs.insert(&n, None);
        nav.push((tag, n));
    }
    let refresh=node(Hook::Refresh,button("Refresh",false))?;
    tabs.insert(&refresh,None);nav.push((Hook::Refresh,refresh));
    root.insert(&tabs, None);
    // Keep navigation outside the independently scrollable screen content.
    // The host exposes no viewport query: a very short window may still scroll
    // the outer modal. Use a fixed, conservative body height.
    let body_host=node(Hook::Static,Component::Scroll(Scroll{max_height:Some(520),columns:1}))?;
    let (body,secondary)=build_screen(screen)?;
    if let Some(nav)=&secondary{root.insert(nav,None);}
    body_host.insert(&body,None);
    root.insert(&body_host,None);
    let mounted = open_page(concat!("Snowball Lab · ",env!("CARGO_PKG_VERSION")), &root).map_err(|e| e.name().to_owned())?;
    PAGE.set(Some(Page { _mounted: mounted, _root:root, body_host, secondary, body, nav, screen, account:ACCOUNT.with_borrow(|a|*a), account_epoch:ACTION_EPOCH.get().account, view:ui_state::ViewState::default() }));
    remember_screen(screen);
    Ok(())
}
fn build_screen(screen:Hook)->Result<(Node,Option<Node>),String>{
    let ticket=if screen==Hook::Economy{perf_begin()}else{None};
    let result=content(screen).and_then(|body|Ok((body,secondary_navigation(screen)?)));
    perf_end(ticket,performance::Metric::EconomyTree,result.is_ok(),0);
    result
}
fn update(screen: Hook) -> Result<(), String> {
    PAGE.with_borrow_mut(|page| {
        let Some(p) = page.as_mut() else { return Ok(()); };
        let next=match build_screen(screen){
            Ok(next)=>next,
            Err(e)=>{
                // Subview preferences or account may already have changed.
                // Detach the obsolete body and block its queued actions until recovery.
                p.body_host.remove(&p.body);
                if let Some(nav)=p.secondary.take(){p._root.remove(&nav);}
                p.view.body_failed();
                return Err(e);
            }
        };
        let (body,secondary)=next;
        p.body_host.remove(&p.body);
        if let Some(nav)=p.secondary.take(){p._root.remove(&nav);}
        if let Some(nav)=&secondary{p._root.insert(nav,Some(&p.body_host));}
        p.secondary=secondary;
        p.body_host.insert(&body, None);
        p.body = body;
        let previous=p.screen;
        p.screen = screen;
        p.account=ACCOUNT.with_borrow(|a|*a);
        p.account_epoch=ACTION_EPOCH.get().account;
        remember_screen(screen);
        p.view.body_ready();
        let mut failure=None;
        for (tag, n) in &p.nav {
            if !p.view.update_nav(*tag,previous,screen){continue;}
            let label = if *tag==Hook::Refresh{"Refresh"}else{TABS.iter().find(|(t, _)| t == tag).map(|(_, l)| *l).unwrap_or("")};
            if let Err(e)=n.update(&button(label,*tag==screen)){
                failure=Some(e.name().to_owned());
            }
        }
        p.view.nav_finished(failure.is_none());
        if let Some(e)=failure{Err(e)}else{Ok(())}
    })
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
    PREFERENCES.set(p);PREF_LOAD.set(loaded);
    PREF_STATUS.set(match loaded{
        ui_state::PreferenceLoad::Loaded=>"Preferences loaded",
        ui_state::PreferenceLoad::Missing=>"Preferences not returned (absent or read error); using defaults",
        ui_state::PreferenceLoad::Invalid=>"Invalid preferences; defaults in memory, writes blocked until explicit reset",
    });
}
fn save_preferences(explicit_reset:bool){
    if !PREF_LOAD.get().may_write(explicit_reset){
        PREF_STATUS.set("Invalid preferences; changes are session only until explicit reset");return;
    }
    match storage::set(PREFERENCES_KEY,&PREFERENCES.get().encode()){
        Ok(())=>{PREF_LOAD.set(ui_state::PreferenceLoad::Loaded);PREF_STATUS.set("Preferences write queued; disk not confirmed");}
        Err(_)=>PREF_STATUS.set("Preferences write failed; session changes remain in memory"),
    }
}
fn diagnostics_active()->bool{
    PAGE.with_borrow(|p|p.as_ref().is_some_and(|p|p.screen==Hook::Diagnostics&&p.view.body_valid()))
}
fn settings_active()->bool{
    diagnostics_active()&&DIAGNOSTIC_SECTION.get()==Hook::DiagnosticSettings
}
fn unmount_quick_entry(){
    if QUICK_ENTRY.with_borrow(|q|q.is_some()){
        QUICK_ENTRY.set(None);
        let mut epoch=ACTION_EPOCH.get();epoch.composer_changed();ACTION_EPOCH.set(epoch);
    }
}
fn reconcile_composer(){
    if !PREFERENCES.get().composer{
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
fn composer_setting(retry:bool)->Result<(),String>{
    if !settings_active(){return Ok(());}
    let mut p=PREFERENCES.get();
    if retry{
        if !p.composer{return Ok(());}
    }else{
        p.composer=!p.composer;PREFERENCES.set(p);save_preferences(false);
    }
    reconcile_composer();update(Hook::Diagnostics)
}
fn shortcut_tag(p:ui_state::ShortcutPreset)->Hook{
    match p{ui_state::ShortcutPreset::Seven=>Hook::ShortcutOpenSeven,ui_state::ShortcutPreset::Eight=>Hook::ShortcutOpenEight,ui_state::ShortcutPreset::Nine=>Hook::ShortcutOpen}
}
fn shortcut_select(preset:ui_state::ShortcutPreset)->Result<(),String>{
    if !settings_active()||SHORTCUT_HANDLE.with_borrow(|h|h.is_some()){return Ok(());}
    let mut p=PREFERENCES.get();
    if p.shortcut!=preset{
        p.shortcut=preset;PREFERENCES.set(p);save_preferences(false);
        SHORTCUT_STATUS.set("Off (not registered)");
    }
    update(Hook::Diagnostics)
}
fn language_changed(){
    // Refresh all top-level labels, not just the previously active tab.
    PAGE.with_borrow_mut(|page|{if let Some(p)=page.as_mut(){p.view.nav_finished(false);}});
    // Reconcile the optional entry in the new language. No shortcut changes.
    unmount_quick_entry();reconcile_composer();
}
fn select_language(language:Language)->Result<(),String>{
    if !settings_active(){return Ok(());}
    let mut p=PREFERENCES.get();
    if p.language!=language{
        p.language=language;PREFERENCES.set(p);save_preferences(false);language_changed();
    }
    update(Hook::Diagnostics)
}
fn preferences_reset()->Result<(),String>{
    if !settings_active(){return Ok(());}
    // Reset only this separate preference key, never game history.
    SHORTCUT_HANDLE.set(None);SHORTCUT_STATUS.set("Off (released)");
    let changed=PREFERENCES.get().language!=Language::English;
    PREFERENCES.set(ui_state::Preferences::DEFAULT);
    if changed{language_changed();}else{reconcile_composer();}
    save_preferences(true);update(Hook::Diagnostics)
}
fn toggle_shortcut()->Result<(),String>{
    if !settings_active(){return Ok(());}
    if SHORTCUT_HANDLE.with_borrow(|h|h.is_some()){
        SHORTCUT_HANDLE.set(None);
        SHORTCUT_STATUS.set("Off (released)");
    }else{
        let preset=PREFERENCES.get().shortcut;
        match add_shortcut(shortcut_tag(preset).into(),&Shortcut{key:preset.key().to_owned(),ctrl:true,shift:false,alt:true}){
            Ok(handle)=>{SHORTCUT_HANDLE.set(Some(handle));SHORTCUT_STATUS.set("Registered; callback not yet verified");}
            Err(e)=>{
                SHORTCUT_STATUS.set("Registration failed");
                write(Level::Warn,&format!("Snowball Lab: optional shortcut: {}",e.name()));
                notify("Shortcut unavailable");
            }
        }
    }
    update(Hook::Diagnostics)
}
fn shortcut_open(tag:Hook)->Result<(),String>{
    if !SHORTCUT_HANDLE.with_borrow(|h|h.is_some())||tag!=shortcut_tag(PREFERENCES.get().shortcut){return Ok(());}
    SHORTCUT_PRESSES.set(SHORTCUT_PRESSES.get().saturating_add(1));
    SHORTCUT_STATUS.set("Callback received");
    if QUICK_OPEN.get(){return Ok(());}
    refresh_or_open(true)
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
struct BridgeGuard{in_flight:bool}
impl Drop for BridgeGuard{
    fn drop(&mut self){
        if self.in_flight{
            BRIDGE_SESSION.with_borrow_mut(|s|{if s.live(){s.fail("Bridge stopped: delivery unknown");}});
        }
        BRIDGE_BUSY.set(false);
    }
}
fn schedule_bridge(){
    if BRIDGE_BUSY.get()||!BRIDGE_SESSION.with_borrow(|s|s.has_pending()){return;}
    if !BRIDGE_SCHEDULED.replace(true){
        sunbird::plugin::host::defer(Hook::BridgeDrain.into(),0);
    }
}
fn bridge_snapshot()->bridge_protocol::Snapshot{
    TRACKER.with_borrow(|t|{
        let snapshot=bridge_protocol::Snapshot::new(t.stale.is_some(),
            t.state.as_ref().map(|s|(s.balls,s.capacity,s.coins)),
            [t.accepted,t.rejected,t.cooldowns,t.duplicates]);
        // Matching shop evidence takes priority; otherwise the dated catalog
        // is usable only with consistent verified levels, caps and effects.
        if let Some(s)=t.state.as_ref(){
            SHOP.with_borrow(|q|bridge::attach_timing(snapshot,s,q.as_ref(),SHOP_EVIDENCE.get().check().is_ok()))
        }else{snapshot}
    })
}
fn bridge_key()->Option<String>{
    match sunbird::plugin::settings::get("companion_bridge_key"){
        sunbird::plugin::settings::Value::Text(key) if bridge_protocol::valid_key(&key)=>Some(key),
        _=>None,
    }
}
async fn drain_bridge(){
    use sunbird::plugin::http;
    if BRIDGE_BUSY.replace(true){return;}
    let mut guard=BridgeGuard{in_flight:false};
    for _ in 0..16{
        let account=sync_account();
        let epoch=ACTION_EPOCH.get().account;
        let key=bridge_key();
        let pending=BRIDGE_SESSION.with_borrow_mut(|s|{
            if !s.live(){return None;}
            if account.is_none()||s.account_epoch!=epoch{
                s.fail("Bridge stopped: account changed");return None;
            }
            if key.as_deref()!=Some(s.key.as_str()){
                s.fail("Bridge stopped: key changed");return None;
            }
            s.pending().map(|f|(f,s.key.clone()))
        });
        let Some((frame,key))=pending else{return;};
        let expected=bridge_protocol::ack(frame.seq);
        guard.in_flight=true;
        let reply=http::fetch(http::Request{
            method:http::Method::Post,url:bridge_protocol::ENDPOINT.to_owned(),
            headers:vec![("Content-Type".to_owned(),"text/plain".to_owned()),
                ("Authorization".to_owned(),format!("Bearer {key}"))],
            body:Some(frame.encode().into_bytes()),
        }).await;
        let current=sync_account();
        let epoch_after=ACTION_EPOCH.get().account;
        let current_key=bridge_key();
        let delay=BRIDGE_SESSION.with_borrow_mut(|s|{
            if !s.live(){return None;}
            if current!=account||epoch_after!=epoch||s.account_epoch!=epoch{
                s.fail("Bridge stopped: account changed");return None;
            }
            if current_key.as_deref()!=Some(key.as_str()){
                s.fail("Bridge stopped: key changed");return None;
            }
            match reply{
                Ok(r) if r.status==200&&r.body.as_slice()==expected.as_bytes()=>{
                    s.acknowledged(frame,now());None
                },
                Ok(r) if r.status==409&&r.body.as_slice()==bridge_protocol::PASSIVE_RESET.as_bytes()=>{
                    if !s.restart_passive(frame,bridge_snapshot()){
                        s.fail("Bridge stopped: invalid passive reset");
                    }
                    None
                },
                Ok(r) if matches!(r.status,408|503)=>s.transport_retry(frame),
                Ok(_)=>{s.fail("Bridge stopped: invalid acknowledgement");None},
                Err(_)=>s.transport_retry(frame),
            }
        });
        guard.in_flight=false;
        if let Some(ms)=delay{
            // The pinned SDK sleep takes milliseconds. The next iteration
            // revalidates account/key and retries only the same observation.
            sunbird::plugin::host::sleep(ms).await;
        }
    }
    // Yield to the host before draining a subsequent bounded slice.
    drop(guard);
    schedule_bridge();
}
async fn bridge_control(tag:Hook)->Result<(),String>{
    if !diagnostics_active()||DIAGNOSTIC_SECTION.get()!=Hook::DiagnosticStatus{return Ok(());}
    let account=sync_account();let epoch=ACTION_EPOCH.get().account;
    if account.is_none(){notify("No active account; snapshot not sent");return Ok(());}
    if !PAGE.with_borrow(|p|p.as_ref().is_some_and(|p|p.screen==Hook::Diagnostics&&p.view.body_valid()&&p.account==account&&p.account_epoch==epoch)){return Ok(());}
    match tag{
        Hook::BridgeStart=>{
            if BRIDGE_BUSY.get()||BRIDGE_SESSION.with_borrow(|s|s.live()){return Ok(());}
            let Some(key)=bridge_key()else{notify("Bridge key must be 32 hexadecimal characters");return Ok(());};
            let snapshot=bridge_snapshot();
            BRIDGE_SESSION.with_borrow_mut(|s|s.start(epoch,key,snapshot));
        }
        Hook::BridgeSnapshot=>{
            let snapshot=bridge_snapshot();
            BRIDGE_SESSION.with_borrow_mut(|s|s.observe(snapshot,None,true));
        }
        Hook::BridgeStop=>BRIDGE_SESSION.with_borrow_mut(|s|s.end()),
        _=>return Ok(()),
    }
    drain_bridge().await;
    if sync_account()==account&&ACTION_EPOCH.get().account==epoch&&diagnostics_active()&&DIAGNOSTIC_SECTION.get()==Hook::DiagnosticStatus{
        update(Hook::Diagnostics)?;
    }
    Ok(())
}
struct QuickGuard;
impl Drop for QuickGuard{fn drop(&mut self){QUICK_OPEN.set(false);}}
async fn quick_actions()->Result<(),String>{
    if !PREFERENCES.get().composer||!QUICK_ENTRY.with_borrow(|q|q.is_some()){return Ok(());}
    if QUICK_OPEN.replace(true){return Ok(());}
    let _guard=QuickGuard;
    sync_account();let ticket=ACTION_EPOCH.get();
    let labels=["Copy /throw","Copy /collect","Open statistics"];
    let options=labels.into_iter().map(|label|Choice{label:tr(label).to_owned(),icon:None,danger:false}).collect();
    let selected=choose(Some(tr("Snowball Lab · Quick Actions").to_owned()),
        Some(tr("Copy command text to clipboard, or open local statistics. Nothing is sent.").to_owned()),
        options).await;
    sync_account();
    if !ACTION_EPOCH.get().accepts(ticket)||!PREFERENCES.get().composer||!QUICK_ENTRY.with_borrow(|q|q.is_some()){return Ok(());}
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
    grants: [gateway, http],
    tags: Hook,
    description: "Snowball Lab observer and offline economy",
    version: "2.2.1-dev.1.auto.3",
    author: "01M",
)]
impl Plugin for Preview {
    async fn init() -> Result<(), String> {
        sunbird::plugin::settings::define(&[sunbird::plugin::settings::Spec{
            key:"companion_bridge_key".to_owned(), title:"Companion bridge key".to_owned(),
            description:Some("Local diagnostic key from Companion; never enter a Discord token.".to_owned()),
            kind:sunbird::plugin::settings::Kind::Secret(String::new()),
        }]);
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
        reconcile_composer();
        write(Level::Info, concat!("Snowball Lab ",env!("CARGO_PKG_VERSION"),": gateway subscriptions active (2 channels, 4 subscriptions); run self /stats"));
        Ok(())
    }
    async fn deferred(tag:Hook,_id:u64){
        if tag==Hook::BridgeDrain{
            BRIDGE_SCHEDULED.set(false);
            drain_bridge().await;
        }
    }
    async fn gateway_event(tag: Hook,payload:&Payload){
        if matches!(tag,Hook::MessageCreate|Hook::MessageUpdate){
            let event=observe(tag,payload);
            if BRIDGE_SESSION.with_borrow(|s|s.publishing()){
                let snapshot=bridge_snapshot();
                let unsolicited=BRIDGE_SESSION.with_borrow_mut(|s|{
                    let unsolicited=event.is_none()&&s.snapshot_changed(snapshot);
                    s.observe(snapshot,event,false);
                    unsolicited
                });
                if unsolicited{
                    // Only fixed classifications and aggregate counters, no
                    // message bodies, identities, paths or pairing secrets.
                    let v=payload.json();
                    let meta=v.get("interaction_metadata").filter(|x|named(x,"name").is_some()).or_else(||v.get("interaction"));
                    let command=match meta.as_ref().and_then(|m|named(m,"name")).as_deref(){
                        Some("leaderboard")=>"leaderboard",
                        Some("stats")=>"stats",
                        Some("collect")=>"collect",
                        Some("throw")=>"throw",
                        Some("upgrade")=>"upgrade",
                        _=>"other",
                    };
                    write(Level::Warn,&format!("Snowball {VERSION}: snapshot changed without classified result; source={command}; state={:?}; counters={:?}",snapshot.status,snapshot.counters));
                }
                schedule_bridge();
            }
        }
    }
    async fn ui_event(tag: Hook, event: Event, _place: Place) {
        // Ignore queued actions from a detached/failed body. Top-level navigation
        // and Refresh remain available for recovery.
        let body_press=matches!(&event,Event::Press)
            && !matches!(tag,Hook::Header|Hook::QuickActions|Hook::ShortcutOpen|Hook::ShortcutOpenSeven|Hook::ShortcutOpenEight|Hook::Overview|Hook::Leaderboard|Hook::Session|Hook::Economy|Hook::Diagnostics|Hook::Refresh);
        if body_press&&!PAGE.with_borrow(|p|p.as_ref().is_some_and(|p|p.view.body_valid())){return;}
        let account_changed=if body_press{
            let account=sync_account();
            !PAGE.with_borrow(|p|p.as_ref().is_some_and(|p|p.account==account&&p.account_epoch==ACTION_EPOCH.get().account))
        }else{false};
        let result = if account_changed{update(Hook::Overview)}else{match (tag, event) {
            (Hook::QuickActions, Event::Press) => quick_actions().await,
            (Hook::BridgeStart|Hook::BridgeSnapshot|Hook::BridgeStop, Event::Press) => bridge_control(tag).await,
            (Hook::ShortcutToggle, Event::Press) => toggle_shortcut(),
            (Hook::ShortcutOpen|Hook::ShortcutOpenSeven|Hook::ShortcutOpenEight, Event::Press) => shortcut_open(tag),
            (Hook::ComposerToggle,Event::Press)=>composer_setting(false),
            (Hook::ComposerRetry,Event::Press)=>composer_setting(true),
            (Hook::ShortcutSeven,Event::Press)=>shortcut_select(ui_state::ShortcutPreset::Seven),
            (Hook::ShortcutEight,Event::Press)=>shortcut_select(ui_state::ShortcutPreset::Eight),
            (Hook::ShortcutNine,Event::Press)=>shortcut_select(ui_state::ShortcutPreset::Nine),
            (Hook::DiagnosticStatus|Hook::DiagnosticStorage|Hook::DiagnosticSettings|Hook::DiagnosticPerformance,Event::Press)=>{
                if diagnostics_active(){DIAGNOSTIC_SECTION.set(tag);update(Hook::Diagnostics)}else{Ok(())}
            },
            (Hook::PerfToggle|Hook::PerfReset|Hook::PerfHour|Hook::PerfLong|Hook::PerfForecast|Hook::PerfPayback,Event::Press)=>performance_press(tag),
            (Hook::PreferencesReset,Event::Press)=>preferences_reset(),
            (Hook::LanguageEnglish,Event::Press)=>select_language(Language::English),
            (Hook::LanguageRussian,Event::Press)=>select_language(Language::Russian),
            (Hook::Root, Event::Dismissed) => { PAGE.set(None); Ok(()) }
            (Hook::Header, Event::Press) => refresh_or_open(true),
            (Hook::Overview | Hook::Leaderboard | Hook::Session | Hook::Economy | Hook::Diagnostics,
             Event::Press) => update(tag),
            (Hook::ExportJournalJson | Hook::ExportJournalCsv, Event::Press) => export_journal(tag),
            (Hook::CopyDiagnostics,Event::Press)=>copy_diagnostics(),
            (Hook::DiagnosticDetails,Event::Press)=>{
                if diagnostics_active()&&DIAGNOSTIC_SECTION.get()!=Hook::DiagnosticSettings{
                    DIAGNOSTIC_DETAILS.set(!DIAGNOSTIC_DETAILS.get());update(Hook::Diagnostics)
                }else{Ok(())}
            },
            (Hook::JournalFilterAll|Hook::JournalFilterThrows|Hook::JournalFilterCollects|Hook::JournalFilterPurchases|Hook::JournalFilterStats,Event::Press)=>{
                if PAGE.with_borrow(|p|p.as_ref().is_some_and(|p|p.screen==Hook::Session))&&SESSION_SECTION.with_borrow(|s|*s==SessionSection::Journal){
                    if let Some((_,f,_))=JOURNAL_FILTERS.iter().find(|(h,_,_)|*h==tag){JOURNAL_FILTER.set(*f);JOURNAL_PAGE.set(0);}
                    update(Hook::Session)
                }else{Ok(())}
            },
            (Hook::ArchiveFilterAll|Hook::ArchiveFilterThrows,Event::Press)=>{
                if PAGE.with_borrow(|p|p.as_ref().is_some_and(|p|p.screen==Hook::Session))&&SESSION_SECTION.with_borrow(|s|*s==SessionSection::Review){
                    ARCHIVE_THROWS.set(tag==Hook::ArchiveFilterThrows);ARCHIVE_PAGE.set(0);update(Hook::Session)
                }else{Ok(())}
            },
            (Hook::JournalNewest | Hook::JournalNewer | Hook::JournalOlder | Hook::JournalOldest |
             Hook::RankNewest | Hook::RankNewer | Hook::RankOlder | Hook::RankOldest |
             Hook::ArchiveNewest | Hook::ArchiveNewer | Hook::ArchiveOlder | Hook::ArchiveOldest,Event::Press)=>move_history(tag),
            (Hook::BalanceAll|Hook::Balance15m|Hook::Balance1h|Hook::BalanceCurrent,Event::Press)=>{
                if PAGE.with_borrow(|p|p.as_ref().is_some_and(|p|p.screen==Hook::Session))
                    &&SESSION_SECTION.with_borrow(|s|*s==SessionSection::Analytics){
                    BALANCE_SCOPE.set(tag);update(Hook::Session)
                }else{Ok(())}
            },
            (Hook::BoardDetails|Hook::SessionDetails|Hook::EconomyDetails,Event::Press)=>{
                let screen=PAGE.with_borrow(|p|p.as_ref().map(|p|p.screen));
                match (tag,screen){
                    (Hook::EconomyDetails,Some(Hook::Economy))=>{
                        ECONOMY_DETAILS.set(!ECONOMY_DETAILS.get());update(Hook::Economy)
                    },
                    (Hook::BoardDetails,Some(Hook::Leaderboard)) if BOARD_SECTION.with_borrow(|s|*s!=BoardSection::History)=>{
                        BOARD_DETAILS.set(!BOARD_DETAILS.get());update(Hook::Leaderboard)
                    },
                    (Hook::SessionDetails,Some(Hook::Session)) if SESSION_SECTION.with_borrow(|s|*s!=SessionSection::Journal)=>{
                        SESSION_DETAILS.set(!SESSION_DETAILS.get());update(Hook::Session)
                    },
                    _=>Ok(()),
                }
            },
            (Hook::ChartSizeToggle|Hook::ChartCompact|Hook::ChartTextToggle,Event::Press)=>{
                let screen=PAGE.with_borrow(|p|p.as_ref().map(|p|p.screen));
                let mode=(if tag==Hook::ChartCompact{PlotSize::Compact}else{PlotSize::Wide},tag==Hook::ChartTextToggle);
                match screen{
                    Some(Hook::Leaderboard) if BOARD_SECTION.with_borrow(|s|*s==BoardSection::Trends)=>{
                        TREND_CHART.set(mode);update(Hook::Leaderboard)
                    },
                    Some(Hook::Session) if SESSION_SECTION.with_borrow(|s|*s==SessionSection::Analytics)=>{
                        BALANCE_CHART.set(mode);update(Hook::Session)
                    },
                    _=>Ok(()),
                }
            },
            (Hook::SessionReview | Hook::SessionAnalytics | Hook::SessionJournal, Event::Press) => {
                if PAGE.with_borrow(|p|p.as_ref().is_some_and(|p|p.screen==Hook::Session)){
                    if let Some((_,section,_))=SESSION_SECTIONS.iter().find(|(h,_,_)|*h==tag){SESSION_SECTION.set(*section);}
                    update(Hook::Session)
                }else{Ok(())}
            },
            (Hook::BoardHits | Hook::BoardCoins | Hook::BoardPelted | Hook::Board15m | Hook::Board1h | Hook::Board6h | Hook::Board24h | Hook::BoardAll, Event::Press) => {
                if PAGE.with_borrow(|p|p.as_ref().is_some_and(|p|p.screen==Hook::Leaderboard)){
                    if let Some((_,metric))=METRIC_TABS.iter().find(|(h,_)|*h==tag){
                        if BOARD_METRIC.with_borrow(|m|*m)!=*metric{RANK_PAGE.set(0);}
                        BOARD_METRIC.set(*metric);
                    }
                    if let Some((_,window))=WINDOW_TABS.iter().find(|(h,_)|*h==tag){
                        if BOARD_SECTION.with_borrow(|s|*s==BoardSection::History){return;}
                        BOARD_WINDOW.set(*window);
                    }
                    update(Hook::Leaderboard)
                }else{Ok(())}
            },
            (Hook::BoardScores | Hook::BoardTrends | Hook::BoardHistory, Event::Press) => {
                if PAGE.with_borrow(|p|p.as_ref().is_some_and(|p|p.screen==Hook::Leaderboard)){
                    if let Some((_,section,_))=BOARD_SECTIONS.iter().find(|(h,_,_)|*h==tag){BOARD_SECTION.set(*section);}
                    update(Hook::Leaderboard)
                }else{Ok(())}
            },
            (Hook::EconomyCatalog, Event::Press) => {
                if PAGE.with_borrow(|p|p.as_ref().is_some_and(|p|p.screen==Hook::Economy)){
                    ECONOMY_SECTION.set(EconomySection::Catalog);update(Hook::Economy)
                }else{Ok(())}
            },
            (Hook::EconomyShop | Hook::EconomyCompare | Hook::EconomySimulation | Hook::EconomyTiming | Hook::EconomyPlanner | Hook::EconomyEndgame, Event::Press) => {
                let active=PAGE.with_borrow(|p|p.as_ref().is_some_and(|p|p.screen==Hook::Economy));
                if !active{Ok(())}else{
                    if let Some((_,section,_))=ECONOMY_SECTIONS.iter().find(|(hook,_,_)|*hook==tag){
                        ECONOMY_SECTION.set(*section);
                    }
                    update(Hook::Economy)
                }
            },
            (Hook::PlannerHits|Hook::PlannerCoins|Hook::PlannerMax|Hook::PlannerIntervalDown|Hook::PlannerIntervalUp|Hook::PlannerHorizonDown|Hook::PlannerHorizonUp|Hook::PlannerReset|Hook::PlannerCalculate|Hook::PlannerStrategyPane|Hook::PlannerForecastPane|Hook::PlannerPaybackPane|Hook::PlannerFindMax|Hook::PlannerForecastCalculate|Hook::PlannerPayback0|Hook::PlannerPayback1|Hook::PlannerPayback2|Hook::PlannerPayback3|Hook::PlannerPaybackCalculate0|Hook::PlannerPaybackCalculate1|Hook::PlannerPaybackCalculate2|Hook::PlannerPaybackCalculate3|Hook::PlannerCollectAny|Hook::PlannerCollectFull|Hook::PlannerFrozenMaxCalculate,Event::Press)=>planner_press(tag),
            (Hook::EndgameIntervalDown|Hook::EndgameIntervalUp|Hook::EndgameHorizonDown|Hook::EndgameHorizonUp|Hook::EndgameBallsDown|Hook::EndgameBallsUp|Hook::EndgameEmpty|Hook::EndgameFull|Hook::EndgameCopyInventory|Hook::EndgameReset|Hook::EndgameCollectAny|Hook::EndgameCollectFull,Event::Press)=>endgame_press(tag),
            (Hook::TimingAMinus | Hook::TimingAPlus | Hook::TimingBMinus | Hook::TimingBPlus | Hook::TimingCMinus | Hook::TimingCPlus | Hook::TimingReset, Event::Press) => {
                let active=PAGE.with_borrow(|p|p.as_ref().is_some_and(|p|p.screen==Hook::Economy));
                if !active||ECONOMY_SECTION.with_borrow(|s|*s!=EconomySection::Timing){Ok(())}else{
                    TIMING.with_borrow_mut(|t|match tag{
                        Hook::TimingAMinus=>t.adjust(0,-1),Hook::TimingAPlus=>t.adjust(0,1),
                        Hook::TimingBMinus=>t.adjust(1,-1),Hook::TimingBPlus=>t.adjust(1,1),
                        Hook::TimingCMinus=>t.adjust(2,-1),Hook::TimingCPlus=>t.adjust(2,1),
                        Hook::TimingReset=>*t=Timing::DEFAULT,_=>{}
                    });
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
