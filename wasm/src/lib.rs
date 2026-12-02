//! Snowball Bot observation; local archive 2.1.0-ui.1.
mod core;
mod archive;
mod board;
mod economy;
mod history;
mod journal;
mod local_summary;
use crate::journal::Journal;
use crate::history::History;
use crate::economy::{Shop,Input,Multi,Timing,OBSERVED_THROW_COOLDOWN,HORIZON,GAP,MAX_INTERVAL,parse_shop,project,multi,effect};
use crate::board::{Board,Snapshot,Personal,Change,parse_scores,parse_personal,utc,inventory_fill,trend_range,trend_points};
use crate::archive::{Archive,Record};
use crate::core::{Tracker,TrackerView,Response,NAMES,parse_stats,parse_content};
use std::cell::RefCell;
use exports::sunbird::plugin::{ui_handler::Event, commands_handler::Outcome};
use sunbird::plugin::commands::{Command, register};
use sunbird::plugin::{
    log::{write, Level},
    types::{Icon, Place},
    ui::{mount, open_page, toast, Align, Button, ButtonStyle, Component,
         Mounted, Node, Scroll, Space, Stack, Text, TextStyle},
};
use sunbird_sdk::{Slot, Event as GatewayEvent};
use sunbird::plugin::{gateway::{subscribe, Filter, Payload, Subscription},host::{current_user,now},json::Value,storage};

const ICE: u32 = 0x93C5FD;
const GOLD: u32 = 0xE9C678;
const GREEN: u32 = 0x86EFAC;
const VIOLET: u32 = 0xB4B5FF;

#[derive(Clone, Copy, PartialEq, Eq, sunbird_sdk::Tag)]
enum Hook { Header, Root, Static, Overview, Leaderboard, Session, Economy, Diagnostics, Refresh, MessageCreate, MessageUpdate, TimingAMinus, TimingAPlus, TimingBMinus, TimingBPlus, TimingCMinus, TimingCPlus, TimingReset, EconomyShop, EconomyCompare, EconomySimulation, EconomyTiming, EconomyCatalog, BoardHistory, SessionJournal, ComposerPanel, LocalSummary }
const TABS: [(Hook, &str); 5] = [
    (Hook::Overview, "Overview"), (Hook::Leaderboard, "Leaderboard"),
    (Hook::Session, "Session"), (Hook::Economy, "Economy"), (Hook::Diagnostics, "Diagnostics"),
];
#[derive(Clone, Copy, PartialEq, Eq)]
enum EconomySection { Shop, Compare, Simulation, Timing, Catalog }
const ECONOMY_SECTIONS: [(Hook, EconomySection, &str);4] = [
    (Hook::EconomyShop, EconomySection::Shop, "Shop"),
    (Hook::EconomyCompare, EconomySection::Compare, "Comparison"),
    (Hook::EconomySimulation, EconomySection::Simulation, "Simulation"),
    (Hook::EconomyTiming, EconomySection::Timing, "Timing"),
];
struct Page {
    _mounted: Mounted,
    root: Node,
    body: Node,
    nav: Vec<(Hook, Node)>,
    screen: Hook,
}
thread_local! {
    static HEADER: RefCell<Option<(Node, Mounted)>> = const { RefCell::new(None) };
    static COMPOSER: RefCell<Option<(Node, Mounted)>> = const { RefCell::new(None) };
    static LOCAL_COMMAND: RefCell<Option<Command>> = const { RefCell::new(None) };
    static PAGE: RefCell<Option<Page>> = const { RefCell::new(None) };
    static TRACKER: RefCell<Tracker> = RefCell::new(Tracker::default());
    static ACCOUNT: RefCell<Option<u64>> = const { RefCell::new(None) };
    static ARCHIVE: RefCell<Option<Archive>> = const { RefCell::new(None) };
    static SAVE_STATUS: RefCell<&'static str> = const { RefCell::new("Waiting for account") };
    static BOARD: RefCell<Option<Board>> = const { RefCell::new(None) };
    static BOARD_STATUS: RefCell<&'static str> = const { RefCell::new("Not loaded") };
    static BOARD_REJECTED: RefCell<u32> = const { RefCell::new(0) };
    static JOURNAL: RefCell<Option<Journal>> = const { RefCell::new(None) };
    static JOURNAL_STATUS: RefCell<&'static str> = const { RefCell::new("Waiting for account") };
    static JOURNAL_OPEN: RefCell<bool> = const { RefCell::new(false) };
    static HISTORY: RefCell<Option<History>> = const { RefCell::new(None) };
    static HISTORY_STATUS: RefCell<&'static str> = const { RefCell::new("Waiting for account") };
    static RANK_HISTORY_OPEN: RefCell<bool> = const { RefCell::new(false) };
    static PERSONAL: RefCell<Option<(u64,Personal)>> = const { RefCell::new(None) };
    static SHOP: RefCell<Option<Shop>> = const { RefCell::new(None) };
    static ECONOMY_SECTION: RefCell<EconomySection> = const { RefCell::new(EconomySection::Shop) };
    static TIMING: RefCell<Timing> = const { RefCell::new(Timing::DEFAULT) };
    static MODEL_CACHE: RefCell<Option<((Input,Timing),[Multi;3])>> = const { RefCell::new(None) };
    static SHOP_STATUS: RefCell<&'static str> = const { RefCell::new("Waiting for shop") };
    static SUBS: RefCell<Vec<Subscription>> = const { RefCell::new(Vec::new()) };
}
fn node(tag: Hook, component: Component) -> Result<Node, String> {
    Node::create(tag.into(), &component).map_err(|e| e.name().to_owned())
}
fn stack(gap: Space, align: Align, wrap: bool) -> Stack { Stack { gap, align, wrap } }
fn column() -> Result<Node, String> {
    node(Hook::Static, Component::Column(stack(Space::Sm, Align::Start, false)))
}
fn row() -> Result<Node, String> {
    node(Hook::Static, Component::Row(stack(Space::Md, Align::Center, true)))
}
fn text(parent: &Node, value: &str, style: TextStyle, color: Option<u32>) -> Result<(), String> {
    parent.insert(&node(Hook::Static, Component::Text(Text { value: value.to_owned(), style, color }))?, None);
    Ok(())
}
fn divider(parent: &Node) -> Result<(), String> {
    parent.insert(&node(Hook::Static, Component::Divider)?, None);
    Ok(())
}
fn button(label: &str, active: bool) -> Component {
    Component::Button(Button {
        label: label.to_owned(), icon: None,
        style: if active { ButtonStyle::Primary } else { ButtonStyle::Secondary },
        active, disabled: false,
    })
}
fn grid(parent: &Node, values: &[(&str, &str, u32)]) -> Result<(), String> {
    let grid = node(Hook::Static, Component::Scroll(Scroll { max_height: None, columns: 2 }))?;
    for (label, value, color) in values {
        let c = column()?;
        text(&c, label, TextStyle::Label, None)?;
        text(&c, value, TextStyle::Heading, Some(*color))?;
        grid.insert(&c, None);
    }
    parent.insert(&grid, None);
    Ok(())
}
// Only two fixed SVG shapes: no URL, data URI, or generated asset churn.
const SEGMENT_FULL: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><rect x="2" y="7" width="20" height="10" rx="2" fill="currentColor"/></svg>"#;
const SEGMENT_EMPTY: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><rect x="3" y="8" width="18" height="8" rx="1" fill="none" stroke="currentColor" stroke-width="1.5"/></svg>"#;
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
fn upgrade(parent: &Node, name: &str, level: u32, max: u32, path: &str) -> Result<(), String> {
    let c = column()?;
    let heading = row()?;
    icon(&heading, path);
    text(&heading, name, TextStyle::Heading, None)?;
    c.insert(&heading, None);
    text(&c, &format!("Level {level} / {max}"), TextStyle::Body, Some(ICE))?;
    segments(&c, level, max, max)?;
    parent.insert(&c, None);
    Ok(())
}
const POCKET_ICON: &str = "M6 8h12l2 13H4L6 8z M9 8V5a3 3 0 0 1 6 0v3 M8 14h8";
const SHOVEL_ICON: &str = "M14 4l6 6 M17 7L8 16 M4 13l7 7-5 1-3-3 1-5z";
const AIM_ICON: &str = "M12 3v4 M12 17v4 M3 12h4 M17 12h4 M12 7a5 5 0 1 0 0 10 5 5 0 0 0 0-10z";
const MITTEN_ICON: &str = "M6 15V8a2 2 0 0 1 4 0V5a2 2 0 0 1 4 0v3a2 2 0 0 1 4 0v8l-3 5H8l-2-6z";
const CHANNEL:u64=1575194420809048094;
const BOT:u64=1572007031743713323;
fn archive_key(me:u64)->String{format!("snowball-archive-v1-{me}")}
fn sync_account()->Option<u64>{
    let user=current_user();
    ACCOUNT.with_borrow_mut(|old|{
        if *old==user{return;}
        TRACKER.set(Tracker::default());ARCHIVE.set(None);JOURNAL.set(None);JOURNAL_STATUS.set("Waiting for account");JOURNAL_OPEN.set(false);HISTORY.set(None);HISTORY_STATUS.set("Waiting for account");RANK_HISTORY_OPEN.set(false);PERSONAL.set(None);SHOP.set(None);ECONOMY_SECTION.set(EconomySection::Shop);TIMING.set(Timing::DEFAULT);MODEL_CACHE.set(None);SHOP_STATUS.set("Waiting for shop");*old=user;
        let Some(me)=user else{SAVE_STATUS.set("Waiting for account");return;};
        load_history(me);
        load_journal(me);
        match storage::get(&archive_key(me)){
            Some(raw)=>match Archive::decode(&raw,me){
                Some(a)=>{ARCHIVE.set(Some(a));SAVE_STATUS.set("Historical archive loaded");}
                None=>{SAVE_STATUS.set("Invalid or unsupported archive; writes blocked");write(Level::Warn,"Snowball 2.1.0-ui.1: archive validation failed; original preserved");}
            },
            None=>{ARCHIVE.set(Some(Archive::new(me)));SAVE_STATUS.set("No archive returned by host");}
        }
    });
    user
}
fn journal_key(me:u64)->String{format!("snowball-journal-v1-{me}")}
fn load_journal(me:u64){
    match storage::get(&journal_key(me)){
        Some(raw)=>match Journal::decode(&raw,me){
            Some(j)=>{JOURNAL.set(Some(j));JOURNAL_STATUS.set("Saved journal loaded");}
            None=>{JOURNAL.set(None);JOURNAL_STATUS.set("Invalid journal; writes blocked");}
        },
        None=>{JOURNAL.set(Some(Journal::new(me)));JOURNAL_STATUS.set("No journal returned by host");}
    }
}
fn persist_journal(me:u64,event:journal::Event,outcome:&str,message:u64){
    let entry=TRACKER.with_borrow(|t|journal::Entry::accepted(t,event,outcome,message,now()));
    let Some(entry)=entry else{return;};
    JOURNAL.with_borrow_mut(|slot|{
        let Some(j)=slot.as_mut() else{return;};
        if j.account!=me||!j.push(entry){return;}
        match storage::set(&journal_key(me),&j.encode()){
            Ok(())=>JOURNAL_STATUS.set("Journal write queued by host"),
            Err(_)=>JOURNAL_STATUS.set("Journal storage error; disk not confirmed"),
        }
    });
}
fn history_key(me:u64)->String{format!("snowball-observations-v1-{me}")}
fn load_history(me:u64){
    match storage::get(&history_key(me)){
        Some(raw)=>match History::decode(&raw,me){
            Some(h)=>{HISTORY.set(Some(h));HISTORY_STATUS.set("Saved observations loaded");}
            None=>{HISTORY.set(None);HISTORY_STATUS.set("Invalid observations archive; writes blocked");}
        },
        None=>{HISTORY.set(Some(History::new(me)));HISTORY_STATUS.set("No observations archive returned");}
    }
}
fn update_history(me:u64,f:impl FnOnce(&mut History)->bool){
    HISTORY.with_borrow_mut(|slot|{
        let Some(h)=slot.as_mut() else{return;};
        if h.account!=me||!f(h){return;}
        match storage::set(&history_key(me),&h.encode()){
            Ok(())=>HISTORY_STATUS.set("Observations write queued by host"),
            Err(_)=>HISTORY_STATUS.set("Observations storage error; disk not confirmed"),
        }
    });
}
fn persist(me:u64,message:u64){
    let r=TRACKER.with_borrow(|t|Record::from_tracker(t,message,now()));
    let Some(r)=r else{return;};
    ARCHIVE.with_borrow_mut(|slot|{
        let Some(a)=slot.as_mut() else{return;};
        if a.account!=me||!a.push(r){SAVE_STATUS.set("Archive rejected non-increasing record");return;}
        match storage::set(&archive_key(me),&a.encode()){
            Ok(())=>SAVE_STATUS.set("Write queued by host"),
            Err(e)=>{SAVE_STATUS.set("Host storage error; disk not confirmed");write(Level::Warn,&format!("Snowball 2.1.0-ui.1: storage error: {e:?}"));}
        }
    });
}
fn named(v:&Value,key:&str)->Option<String>{v.get(key)?.text()}
fn id(v:&Value,key:&str)->Option<u64>{v.get(key)?.unsigned()}
fn embed(v:&Value,title:&str)->Option<Value>{
    v.get("embeds")?.items().into_iter().find(|e|named(e,"title").is_some_and(|t|t.contains(title)))
}
const BOARD_KEY:&str="snowball-board-v1";
fn load_board(){
    match storage::get(BOARD_KEY){
        Some(raw)=>match Board::decode(&raw){
            Some(b)=>{BOARD.set(Some(b));BOARD_STATUS.set("Historical leaderboard loaded");}
            None=>{BOARD.set(None);BOARD_STATUS.set("Invalid board archive; writes blocked");}
        },
        None=>{BOARD.set(Some(Board::default()));BOARD_STATUS.set("No board archive returned");}
    }
}
fn observe_board(v:&Value,meta:&Value,me:u64,flags:u64){
    if flags&64!=0{return;}
    let Some(message)=id(v,"id") else{return;};
    let Some(e)=embed(v,"Top Snipers") else{return;};
    let Some(scores)=named(&e,"description").and_then(|d|parse_scores(&d)) else{
        BOARD_REJECTED.with_borrow_mut(|n|*n=n.saturating_add(1));
        write(Level::Warn,"Snowball 2.1.0-ui.1: invalid leaderboard rows");return;
    };
    let change=BOARD.with_borrow_mut(|slot|{
        let Some(b)=slot.as_mut() else{return Change::Invalid;};
        let change=b.push(Snapshot{id:message,time:now(),scores});
        if matches!(change,Change::Added|Change::Replaced){
            match storage::set(BOARD_KEY,&b.encode()){
                Ok(())=>BOARD_STATUS.set("Write queued by host"),
                Err(_)=>BOARD_STATUS.set("Board storage error; disk not confirmed"),
            }
        }
        change
    });
    if matches!(change,Change::Added|Change::Replaced|Change::Duplicate)
        && meta.get("user").and_then(|u|id(&u,"id"))==Some(me){
        let p=e.get("footer").and_then(|f|named(&f,"text")).and_then(|s|parse_personal(&s,&scores));
        if let Some(p)=p.as_ref(){update_history(me,|h|h.observe_rank(p,message,now()));}
        PERSONAL.set(p.map(|p|(message,p)));
    }
    if matches!(change,Change::Added|Change::Replaced){write(Level::Info,"Snowball 2.1.0-ui.1: leaderboard snapshot accepted");}
}
fn response(v:&Value,command:&str)->Response{
    match command {
        "stats"=>{
            let Some(e)=embed(v,"Snowball Stats") else{return Response::Invalid("missing stats embed");};
            let Some(f)=e.get("fields") else{return Response::Invalid("missing stats fields");};
            let fields:Option<Vec<_>>=f.items().iter().map(|x|Some((named(x,"name")?,named(x,"value")?))).collect();
            let Some(fields)=fields else{return Response::Invalid("stats field name/value missing");};
            match parse_stats(&fields) {
                Ok(s)=>Response::Stats(s),
                Err(field)=>{
                    // Fixed schema labels only, not account IDs, raw messages or personal values.
                    write(Level::Warn,&format!("Snowball 2.1.0-ui.1: invalid stats field: {field}"));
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
fn observe(payload:&Payload){
    let Some(me)=sync_account() else{return;};
    let v=payload.json();
    if id(&v,"channel_id")!=Some(CHANNEL)||v.get("author").and_then(|a|id(&a,"id"))!=Some(BOT){return;}
    let Some(meta)=v.get("interaction_metadata").filter(|x|named(x,"name").is_some()).or_else(||v.get("interaction")) else{return;};
    let Some(command)=named(&meta,"name") else{return;};
    let Some(flags)=id(&v,"flags") else{return;};
    if command=="leaderboard"{observe_board(&v,&meta,me,flags);return;}
    if !matches!(command.as_str(),"stats"|"collect"|"throw"|"upgrade"){return;}
    if meta.get("user").and_then(|u|id(&u,"id"))!=Some(me){return;}
    if command!="throw" && flags&64==0{return;}
    // Require a self-requested snapshot; subject may be ambiguous when Discord
    // omits slash options. In this beta the user must issue plain /stats, no target.
    if command=="stats" {
        if meta.get("target_user").and_then(|u|id(&u,"id")).is_some_and(|u|u!=me){return;}
        if meta.get("target_user").and_then(|u|u.unsigned()).is_some_and(|u|u!=me){return;}
    }
    let Some(message)=id(&v,"id") else{return;};
    let key=id(&meta,"id").unwrap_or(message);
    if TRACKER.with_borrow(|t|t.state.is_none()) && ARCHIVE.with_borrow(|a|a.as_ref().and_then(Archive::last).is_some_and(|r|message<=r.message)){return;}
    let result=response(&v,&command);
    let event=journal::Event::from_response(&result,&command);
    let quote=if let Response::ShopQuote(s)=&result{Some(s.clone())}else{None};
    let outcome=TRACKER.with_borrow_mut(|t|t.apply(message,key,result));
    if outcome=="shop observed; not imported" {
        if let Some(q)=quote{
            let valid=TRACKER.with_borrow(|t|t.stale.is_none()&&t.state.as_ref().is_some_and(|s|q.input(s).is_some()&&q.coins==s.coins));
            if valid{update_history(me,|h|h.observe_shop(&q,message,now()));}
            SHOP.set(if valid{Some(q)}else{None});
            SHOP_STATUS.set(if valid{"Validated shop quote"}else{"Shop differs from stats; refresh both"});
            MODEL_CACHE.set(None);
        }
    }
    if TRACKER.with_borrow(|t|t.stale.is_some()) {
        SHOP.set(None);MODEL_CACHE.set(None);SHOP_STATUS.set("State stale; refresh stats and shop");
    }else if outcome=="stats accepted"{
        let valid=SHOP.with_borrow(|q|q.as_ref().is_some_and(|q|TRACKER.with_borrow(|t|t.state.as_ref().is_some_and(|s|q.input(s).is_some()))));
        if !valid{SHOP.set(None);MODEL_CACHE.set(None);SHOP_STATUS.set("Waiting for fresh shop");}
    }
    if matches!(outcome,"stats accepted"|"event accepted"){persist(me,message);}
    if let Some(event)=event{persist_journal(me,event,outcome,message);}
    if outcome!="duplicate" {write(Level::Info,&format!("Snowball 2.1.0-ui.1: {command}: {outcome}"));}
}
fn cell(parent:&Node,value:&str,style:TextStyle,color:Option<u32>)->Result<(),String>{
    let c=column()?;text(&c,value,style,color)?;parent.insert(&c,None);Ok(())
}
fn inventory_bar(parent:&Node,value:u32,max:u32)->Result<(),String>{
    let slots=max.min(10);
    let r=node(Hook::Static,Component::Row(stack(Space::None,Align::Center,false)))?;
    for i in 0..slots{
        let fill=inventory_fill(value,max,slots,i);
        let svg=if fill==0{SEGMENT_EMPTY.to_owned()}else if fill==1000{SEGMENT_FULL.to_owned()}else{
            format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><rect x="3" y="8" width="18" height="8" rx="1" fill="none" stroke="currentColor" stroke-width="1.5"/><rect x="3" y="8" width="{:.3}" height="8" fill="currentColor"/></svg>"#,18.0*f64::from(fill)/1000.0)
        };
        r.insert(&node(Hook::Static,Component::Icon(Icon::Svg(svg)))?,None);
    }
    parent.insert(&r,None);Ok(())
}
fn trend(parent:&Node,values:[u32;3],lo:i64,hi:i64)->Result<(),String>{
    let p=trend_points(values,lo,hi);let r=node(Hook::Static,Component::Row(stack(Space::None,Align::Center,false)))?;
    for i in 0..6{
        let svg=format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M0 {} L24 {}" stroke="currentColor" stroke-width="2" fill="none"/></svg>"#,p[i],p[i+1]);
        r.insert(&node(Hook::Static,Component::Icon(Icon::Svg(svg)))?,None);
    }
    parent.insert(&r,None);Ok(())
}
fn rank_history_view(root:&Node)->Result<(),String>{
    let rows=HISTORY.with_borrow(|h|h.as_ref().map(|h|h.ranks.iter().rev().take(6).cloned().collect::<Vec<_>>()).unwrap_or_default());
    if rows.is_empty(){text(root,"No saved personal rank yet. Run /leaderboard for yourself.",TextStyle::Muted,None)?;return Ok(());}
    let table=grid_node(3)?;
    for label in ["OBSERVED UTC","RANK","HITS"]{cell(&table,label,TextStyle::Label,None)?;}
    for r in rows{
        cell(&table,&utc(r.time),TextStyle::Body,None)?;
        cell(&table,&format!("#{}",r.rank),TextStyle::Body,Some(ICE))?;
        cell(&table,&r.hits.to_string(),TextStyle::Body,None)?;
    }
    root.insert(&table,None);text(root,"Historical personal responses · latest six",TextStyle::Muted,None)?;Ok(())
}
fn board_view(root:&Node)->Result<(),String>{
    let b=BOARD.with_borrow(Clone::clone);
    let status=BOARD_STATUS.with_borrow(|s|*s);
    let history_open=RANK_HISTORY_OPEN.with_borrow(|v|*v);
    root.insert(&node(Hook::BoardHistory,button(if history_open{"Back to leaderboard"}else{"My rank history"},false))?,None);
    if history_open{return rank_history_view(root);}
    text(root,"Top snipers · Public snapshots",TextStyle::Heading,Some(ICE))?;
    let Some(b)=b else{text(root,status,TextStyle::Body,Some(GOLD))?;return Ok(());};
    let Some(last)=b.rows.last() else{text(root,"Waiting for a public leaderboard response. Refresh redraws local data only.",TextStyle::Body,None)?;return Ok(());};
    text(root,&format!("{} · {} / {} snapshots",utc(last.time),b.rows.len(),board::LIMIT),TextStyle::Muted,None)?;
    let prev=b.rows.iter().rev().nth(1);
    let table=grid_node(4)?;
    for label in ["RANK","HITS","RELATIVE SCORE","CHANGE"]{cell(&table,label,TextStyle::Label,None)?;}
    for (i,n) in last.scores.iter().enumerate(){
        cell(&table,&format!("#{:02}",i+1),TextStyle::Body,Some(if i==0{GOLD}else{ICE}))?;
        cell(&table,&n.to_string(),TextStyle::Heading,None)?;
        let c=column()?;segments(&c,*n,last.scores[0],5)?;table.insert(&c,None);
        let d=prev.map(|p|i64::from(*n)-i64::from(p.scores[i]));
        cell(&table,&d.map_or("—".to_owned(),|v|format!("{v:+}")),TextStyle::Body,match d{Some(v) if v>0=>Some(GREEN),Some(v) if v<0=>Some(GOLD),_=>None})?;
    }
    root.insert(&table,None);divider(root)?;
    let personal=PERSONAL.with_borrow(Clone::clone);
    if let Some((id,p))=personal{
        let rank=format!("#{}",p.rank);let hits=p.hits.to_string();
        grid(root,&[("YOUR RANK",&rank,ICE),("YOUR HITS",&hits,GREEN)])?;
        text(root,if id==last.id{"From latest snapshot."}else{"From your last own leaderboard response; may be older than table."},TextStyle::Muted,None)?;
    }else{text(root,"Your rank unavailable until your own public leaderboard response is observed.",TextStyle::Muted,None)?;}
    if let Some(prev)=prev{
        let interval=last.time.checked_sub(prev.time).map_or("clock moved backwards".to_owned(),|ms|format!("{:.1}s",ms as f64/1000.0));
        text(root,&format!("Latest snapshot interval: {interval}"),TextStyle::Muted,None)?;
    }
    if b.rows.len()>=3{
        divider(root)?;text(root,"History · Latest three snapshots",TextStyle::Heading,Some(ICE))?;
        let rows=&b.rows[b.rows.len()-3..];let ranks=[0,2,4,9];let (lo,hi)=trend_range(rows,&ranks);
        let table=grid_node(5)?;
        cell(&table,"POSITION",TextStyle::Label,None)?;
        for s in rows{let t=utc(s.time);let short=t.get(11..19).unwrap_or(&t);cell(&table,short,TextStyle::Label,None)?;}
        cell(&table,"TREND",TextStyle::Label,None)?;
        for i in ranks{
            cell(&table,&format!("#{}",i+1),TextStyle::Body,Some(ICE))?;
            let values=[rows[0].scores[i],rows[1].scores[i],rows[2].scores[i]];
            for v in values{cell(&table,&v.to_string(),TextStyle::Body,None)?;}
            let c=column()?;trend(&c,values,lo,hi)?;
            let d=i64::from(values[2])-i64::from(values[0]);text(&c,&format!("{d:+}"),TextStyle::Label,Some(if d>0{GREEN}else{ICE}))?;
            table.insert(&c,None);
        }
        root.insert(&table,None);
        text(root,&format!("Common change scale {lo:+}…{hi:+} hits · Equal spacing per snapshot, not elapsed time · UTC."),TextStyle::Muted,None)?;
    }else{text(root,"Trend appears after three snapshots.",TextStyle::Muted,None)?;}
    text(root,"Position totals, not individual player trajectories. Bars rounded to five steps.",TextStyle::Muted,None)?;
    text(root,status,TextStyle::Muted,None)?;Ok(())
}
fn catalog_view(root:&Node)->Result<(),String>{
    let quotes=HISTORY.with_borrow(|h|h.as_ref().map(|h|h.quotes.clone()).unwrap_or_default());
    text(root,"Observed upgrade catalog",TextStyle::Heading,Some(ICE))?;
    if quotes.is_empty(){text(root,"No saved quotes yet. Run /stats and /upgrade for yourself.",TextStyle::Muted,None)?;return Ok(());}
    for (index,name) in NAMES.iter().enumerate(){
        text(root,name,TextStyle::Heading,None)?;
        let table=grid_node(3)?;
        for label in ["LEVEL","EFFECT","PRICE"]{cell(&table,label,TextStyle::Label,None)?;}
        for q in quotes.iter().filter(|q|q.index==index){
            cell(&table,&q.level.to_string(),TextStyle::Body,None)?;
            cell(&table,&format!("{} → {}",q.from,q.to),TextStyle::Body,None)?;
            cell(&table,&format!("{} coins",q.cost),TextStyle::Body,Some(GOLD))?;
        }
        root.insert(&table,None);
    }
    text(root,"Latest validated quote per level. Historical prices may change; unobserved levels are not estimated.",TextStyle::Muted,None)?;Ok(())
}
fn economy_view(root:&Node,t:&TrackerView)->Result<(),String>{
    let section=ECONOMY_SECTION.with_borrow(|s|*s);
    let nav=row()?;
    for (tag,value,label) in ECONOMY_SECTIONS{
        nav.insert(&node(tag,button(label,section==value))?,None);
    }
    root.insert(&nav,None);
    divider(root)?;
    if section==EconomySection::Catalog{
        root.insert(&node(Hook::EconomyShop,button("Back to shop",false))?,None);
        return catalog_view(root);
    }
    if section==EconomySection::Shop{
        root.insert(&node(Hook::EconomyCatalog,button("Saved upgrade catalog",false))?,None);
    }
    if section==EconomySection::Timing{
    text(root,"Timing · Observations and assumptions",TextStyle::Heading,Some(ICE))?;
    let collect=t.state.as_ref().filter(|_|t.stale.is_none()).map(|s|format!("{}s",s.cooldown)).unwrap_or_else(||"Unknown".to_owned());
    text(root,&format!("Throw: {}s (manual observation) · Collect: {} (from /stats)",OBSERVED_THROW_COOLDOWN,collect),TextStyle::Body,Some(ICE))?;
    text(root,"Separate cooldowns observed manually; channel slow mode and network delay not modeled.",TextStyle::Muted,None)?;
    let timing=TIMING.with_borrow(|t|*t);
    let intervals=timing.intervals();
    text(root,&format!("Hypothetical throw intervals · {}–{}s · {}s assumed action gap",OBSERVED_THROW_COOLDOWN,MAX_INTERVAL,GAP),TextStyle::Label,None)?;
    for (j,(minus,plus)) in [(Hook::TimingAMinus,Hook::TimingAPlus),(Hook::TimingBMinus,Hook::TimingBPlus),(Hook::TimingCMinus,Hook::TimingCPlus)].into_iter().enumerate(){
        let controls=row()?;
        text(&controls,&format!("{} · {}s",["A","B","C"][j],intervals[j]),TextStyle::Body,None)?;
        controls.insert(&node(minus,button("-1s",false))?,None);
        controls.insert(&node(plus,button("+1s",false))?,None);
        root.insert(&controls,None);
    }
    root.insert(&node(Hook::TimingReset,button("Reset scenarios",false))?,None);
    text(root,"Both analysis screens use these settings. Reset on restart or account change.",TextStyle::Muted,None)?;

        return Ok(());
    }
    let Some(s)=t.state.as_ref().filter(|_|t.stale.is_none()) else{
        text(root,"Run /stats for yourself, then Refresh.",TextStyle::Body,Some(GOLD))?;return Ok(());
    };
    let q=SHOP.with_borrow(Clone::clone);
    let Some(q)=q else{text(root,"Run /upgrade, then Refresh.",TextStyle::Body,Some(GOLD))?;return Ok(());};
    let Some(i)=q.input(s) else{text(root,"Shop no longer matches stats. Refresh both.",TextStyle::Body,Some(GOLD))?;return Ok(());};
    if section==EconomySection::Shop{
        text(root,"Your upgrades",TextStyle::Heading,Some(ICE))?;
    text(root,&format!("Balance: {} coins",s.coins),TextStyle::Body,Some(GOLD))?;
    let cards=grid_node(2)?;
    for (j,path) in [POCKET_ICON,SHOVEL_ICON,AIM_ICON,MITTEN_ICON].into_iter().enumerate(){
        let c=column()?;let heading=row()?;icon(&heading,path);text(&heading,NAMES[j],TextStyle::Heading,None)?;c.insert(&heading,None);
        text(&c,&format!("Level {} / {}",q.levels[j].0,q.levels[j].1),TextStyle::Label,Some(ICE))?;
        segments(&c,q.levels[j].0,q.levels[j].1,q.levels[j].1)?;
        if let Some(o)=q.offers.iter().find(|o|o.index==j){
            text(&c,&format!("{} coins · {}",o.cost,if s.coins>=o.cost{"Affordable"}else{"Not affordable"}),TextStyle::Body,Some(if s.coins>=o.cost{GOLD}else{VIOLET}))?;
            text(&c,&format!("{} → {}",effect(j,q.current[j]),effect(j,o.value)),TextStyle::Body,None)?;
        }else{text(&c,&format!("Max level · {}",effect(j,q.current[j])),TextStyle::Body,Some(GREEN))?;}
        cards.insert(&c,None);
    }
    root.insert(&cards,None);

        return Ok(());
    }
    let timing=TIMING.with_borrow(|t|*t);
    let intervals=timing.intervals();
    text(root,&format!("Offline estimates · {} / {} / {}s scenarios",intervals[0],intervals[1],intervals[2]),TextStyle::Muted,None)?;
    if section==EconomySection::Compare{
    text(root,&format!("Upgrade comparison · {} hour (offline)",HORIZON/3600),TextStyle::Heading,Some(ICE))?;
    text(root,"Hypothetical upfront purchase, even if not affordable.",TextStyle::Muted,None)?;
    let scenarios=timing.scenarios();
    let baseline=scenarios.map(|scenario|project(i.current,i.balls,scenario));
    let table=grid_node(4)?;
    cell(&table,"UPGRADE / METRIC",TextStyle::Label,None)?;
    for (j,interval) in intervals.into_iter().enumerate(){cell(&table,&format!("{} · {interval}s",["A","B","C"][j]),TextStyle::Label,None)?;}
    cell(&table,"Baseline hits",TextStyle::Body,None)?;
    for p in baseline{cell(&table,&format!("{:.1}",p.hits),TextStyle::Body,None)?;}
    cell(&table,"Baseline gross coins",TextStyle::Body,None)?;
    for p in baseline{cell(&table,&format!("{:.1}",p.earned),TextStyle::Body,None)?;}
    for o in &i.offers{
        let mut p=i.current;p[o.index]=o.value;
        let rows=scenarios.map(|scenario|project(p,i.balls,scenario));
        cell(&table,&format!("{} · hits",NAMES[o.index]),TextStyle::Body,Some(ICE))?;
        for j in 0..3{let d=rows[j].hits-baseline[j].hits;cell(&table,&format!("{d:+.1}"),TextStyle::Body,Some(if d>0.0{GREEN}else{ICE}))?;}
        cell(&table,"Net coins",TextStyle::Label,None)?;
        for j in 0..3{let d=rows[j].earned-baseline[j].earned-f64::from(o.cost);cell(&table,&format!("{d:+.1}"),TextStyle::Body,Some(if d>=0.0{GREEN}else{GOLD}))?;}
    }
    root.insert(&table,None);

        return Ok(());
    }
    text(root,"Monte Carlo · Offline comparison",TextStyle::Heading,Some(ICE))?;
    text(root,"16 screening / 64 held-out runs per scenario. Each observed offer at most once; no unknown levels. Independent hits; existing collection deadline unchanged.",TextStyle::Muted,None)?;
    let result=MODEL_CACHE.with_borrow_mut(|cache|{
        if cache.as_ref().is_none_or(|((key,config),_)|key!=&i||*config!=timing){*cache=Some(((i.clone(),timing),multi(&i,timing)));}
        cache.as_ref().expect("computed").1.clone()
    });
    let count=(0..=i.offers.len()).map(|k|(0..k).fold(1usize,|a,j|a*(i.offers.len()-j))).sum::<usize>();
    text(root,&format!("{count} candidate sequences · {}s horizon",HORIZON),TextStyle::Label,None)?;
    for (j,m) in result.iter().enumerate(){
        let sequence=m.sequence.iter().map(|o|NAMES[o.index]).collect::<Vec<_>>().join(" → ");
        text(root,&format!("{} · {}s assumption · {}",["A","B","C"][j],intervals[j],if sequence.is_empty(){"No purchase"}else{&sequence}),TextStyle::Heading,Some(ICE))?;
        let a=format!("{:.1}",m.baseline.mean_hits());let b=format!("{:.1}",m.result.mean_hits());
        let delta=format!("{:+.1}",m.result.mean_hits()-m.baseline.mean_hits());let coins=format!("{:.1}",m.result.mean_coins());
        grid(root,&[("BASELINE HITS",&a,ICE),("MODEL HITS",&b,GREEN),("DIFFERENCE",&delta,GREEN),("ENDING COINS",&coins,GOLD)])?;
        text(root,&format!("P10–P90: {}–{} hits · Completed: {:.0}%",m.result.p10,m.result.p90,100.0*f64::from(m.result.completed)/f64::from(m.result.count)),TextStyle::Body,None)?;
        divider(root)?;
    }
    text(root,"Screen-selected hypothetical sequences, not proven optimal or live forecasts. Refresh redraws local state only.",TextStyle::Muted,None)?;Ok(())
}
fn journal_view(root:&Node)->Result<(),String>{
    let rows=JOURNAL.with_borrow(|j|j.as_ref().map(|j|j.entries.iter().rev().take(10).cloned().collect::<Vec<_>>()).unwrap_or_default());
    text(root,"Recent observations",TextStyle::Heading,Some(ICE))?;
    if rows.is_empty(){text(root,"No saved observations yet.",TextStyle::Muted,None)?;}
    else{
        let table=grid_node(4)?;
        for label in ["RECEIVED UTC","EVENT","SNOWBALLS","COINS"]{cell(&table,label,TextStyle::Label,None)?;}
        for e in rows{
            cell(&table,&utc(e.time),TextStyle::Body,None)?;
            cell(&table,&e.event.label(),TextStyle::Body,Some(ICE))?;
            cell(&table,&format!("{}/{}",e.balls,e.capacity),TextStyle::Body,None)?;
            cell(&table,&e.coins.to_string(),TextStyle::Body,Some(GOLD))?;
        }
        root.insert(&table,None);
    }
    text(root,"Latest 10 of up to 128 accepted observations. Receipt times, not server execution times. History may be incomplete.",TextStyle::Muted,None)?;
    text(root,JOURNAL_STATUS.with_borrow(|s|*s),TextStyle::Muted,None)?;Ok(())
}
fn content(screen: Hook) -> Result<Node,String>{
    sync_account();
    let t=TRACKER.with_borrow(|t|t.view());
    let root=column()?;
    let save_status=SAVE_STATUS.with_borrow(|s|*s);
    text(&root,"2.1.0-ui.1 · Observation · Local archive",TextStyle::Label,Some(ICE))?;
    divider(&root)?;
    if screen==Hook::Diagnostics {
        let availability = |ok: bool| if ok { "Available" } else { "Unavailable" };
        grid(&root,&[
            ("HEADER", availability(HEADER.with_borrow(|s|s.is_some())), ICE),
            ("COMPOSER", availability(COMPOSER.with_borrow(|s|s.is_some())), ICE),
            ("LOCAL /snowlab", availability(LOCAL_COMMAND.with_borrow(|s|s.is_some())), ICE),
            ("NETWORK", "Observation only", GREEN),
        ])?;
        grid(&root,&[("RUNTIME","WASM",GREEN),("STORAGE",save_status,ICE),("GATEWAY","Incoming only",GREEN),("HISTORY","JS remains separate",ICE)])?;
        text(&root,&format!("Archive: {} / 32 segments · schema 1",ARCHIVE.with_borrow(|a|a.as_ref().map_or(0,|a|a.records.len()))),TextStyle::Body,None)?;
        let entries=t.seen_len().to_string();let accepted=t.accepted.to_string();let duplicates=t.duplicates.to_string();let rejected=t.rejected.to_string();let cooldowns=t.cooldowns.to_string();
        grid(&root,&[("ACCEPTED",&accepted,GREEN),("DUPLICATES",&duplicates,ICE),("REJECTED",&rejected,GOLD),("WINDOW",&entries,ICE),("COOLDOWNS",&cooldowns,ICE)])?;
        text(&root,t.stale.unwrap_or("No parser warning"),TextStyle::Body,Some(if t.stale.is_some(){GOLD}else{GREEN}))?;
        text(&root,t.reconciliation,TextStyle::Muted,None)?;
        text(&root,&format!("Leaderboard: {} / {} snapshots · {} rejected",BOARD.with_borrow(|b|b.as_ref().map_or(0,|b|b.rows.len())),board::LIMIT,BOARD_REJECTED.with_borrow(|n|*n)),TextStyle::Body,None)?;
        text(&root,BOARD_STATUS.with_borrow(|s|*s),TextStyle::Muted,None)?;
        text(&root,SHOP_STATUS.with_borrow(|s|*s),TextStyle::Body,None)?;
        text(&root,HISTORY_STATUS.with_borrow(|s|*s),TextStyle::Muted,None)?;
        text(&root,JOURNAL_STATUS.with_borrow(|s|*s),TextStyle::Muted,None)?;
        return Ok(root);
    }
    if screen==Hook::Leaderboard{board_view(&root)?;return Ok(root);}
    if screen==Hook::Economy{
        economy_view(&root,&t)?;
        return Ok(root);
    }
    if screen==Hook::Session{
        let opened=JOURNAL_OPEN.with_borrow(|v|*v);
        root.insert(&node(Hook::SessionJournal,button(if opened{"Back to session"}else{"Event journal"},false))?,None);
        if opened{journal_view(&root)?;return Ok(root);}
    }
    let archive=if screen==Hook::Session||t.state.is_none(){ARCHIVE.with_borrow(Clone::clone)}else{None};
    if screen==Hook::Session {
        if let Some(a)=&archive{
            let history=grid_node(4)?;
            for label in ["SAVED UTC","THROWS","HITS","COINS EARNED"]{
                let c=column()?;text(&c,label,TextStyle::Label,None)?;history.insert(&c,None);
            }
            for r in a.records.iter().rev().take(6){
                for value in [utc(r.time),(u64::from(r.hits)+u64::from(r.misses)).to_string(),r.hits.to_string(),r.earned.to_string()]{
                    let c=column()?;text(&c,&value,TextStyle::Body,None)?;history.insert(&c,None);
                }
            }
            if !a.records.is_empty(){
                text(&root,"Saved observation segments · latest 6 (includes current if saved)",TextStyle::Heading,Some(ICE))?;
                root.insert(&history,None);divider(&root)?;
            }
        }
    }
    let Some(s)=t.state else{
        if let Some(r)=archive.as_ref().and_then(Archive::last){
            text(&root,"HISTORICAL · Not current · Fresh /stats required",TextStyle::Heading,Some(GOLD))?;
            let coins=r.stats.coins.to_string();let balls=format!("{} / {}",r.stats.balls,r.stats.capacity);
            let hits=r.stats.hits.to_string();let misses=r.stats.misses.to_string();
            grid(&root,&[("BALANCE",&coins,GOLD),("INVENTORY",&balls,ICE),("TOTAL HITS",&hits,GREEN),("TOTAL MISSES",&misses,VIOLET)])?;
            text(&root,&format!("Saved: {} · Segment: {} hits / {} misses · {} coins earned",utc(r.time),r.hits,r.misses,r.earned),TextStyle::Body,None)?;
            text(&root,"Historical segment is not resumed or added to the current session.",TextStyle::Muted,None)?;
            divider(&root)?;
        }
        text(&root,"Waiting for a fresh self /stats",TextStyle::Heading,Some(ICE))?;
        text(&root,"Run /stats with no target, then press Refresh.",TextStyle::Body,None)?;
        if let Some(reason)=t.stale{text(&root,reason,TextStyle::Body,Some(GOLD))?;}
        return Ok(root);
    };
    if let Some(reason)=t.stale{
        text(&root,"STALE · Last accepted snapshot; run /stats again",TextStyle::Heading,Some(GOLD))?;
        text(&root,reason,TextStyle::Body,None)?;
    }else{text(&root,"OBSERVED · Last accepted snapshot",TextStyle::Label,Some(GREEN))?;}
    match screen {
        Hook::Overview=>{
            let total=s.hits+s.misses;
            let accuracy=if total>0 {format!("{:.1}%",100.0*f64::from(s.hits)/f64::from(total))}else{"—".to_owned()};
            let coins=s.coins.to_string();let inventory=format!("{} / {}",s.balls,s.capacity);let hits=s.hits.to_string();
            let metrics=grid_node(4)?;
            for (label,value,color) in [("BALANCE",coins.as_str(),GOLD),("INVENTORY",inventory.as_str(),ICE),("TOTAL HITS",hits.as_str(),GREEN),("ACCURACY",accuracy.as_str(),VIOLET)]{
                let c=column()?;text(&c,label,TextStyle::Label,None)?;text(&c,value,TextStyle::Heading,Some(color))?;metrics.insert(&c,None);
            }
            root.insert(&metrics,None);
            let indicators=grid_node(2)?;
            let inv=column()?;text(&inv,&format!("Inventory · {:.1}% filled",100.0*f64::from(s.balls)/f64::from(s.capacity)),TextStyle::Label,None)?;inventory_bar(&inv,s.balls,s.capacity)?;indicators.insert(&inv,None);
            let acc=column()?;text(&acc,&format!("Accuracy · {} misses / {}% listed",s.misses,s.chance),TextStyle::Label,None)?;
            if total>0{segments(&acc,s.hits,total,10)?;}
            indicators.insert(&acc,None);root.insert(&indicators,None);
            divider(&root)?;text(&root,"Upgrades",TextStyle::Heading,None)?;
            let ups=grid_node(2)?;
            for (i,path) in [POCKET_ICON,SHOVEL_ICON,AIM_ICON,MITTEN_ICON].into_iter().enumerate(){upgrade(&ups,NAMES[i],s.upgrades[i].0,s.upgrades[i].1,path)?;}
            root.insert(&ups,None);divider(&root)?;
            text(&root,&format!("Collected {} · Times hit (last /stats) {} · Listed collect cooldown {}s",s.collected,s.times_hit,s.cooldown),TextStyle::Body,None)?;
        }
        Hook::Session=>{
            text(&root,t.reconciliation,TextStyle::Heading,Some(ICE))?;
            if t.stale.is_some(){text(&root,"Review paused until a fresh /stats.",TextStyle::Body,None)?;return Ok(root);}
            let n=t.review.hits+t.review.misses;
            if n==0{text(&root,"No verified throws in this segment.",TextStyle::Body,None)?;return Ok(root);}
            let count=n.to_string();let h=t.review.hits.to_string();let m=t.review.misses.to_string();let earned=t.review.coins.to_string();
            grid(&root,&[("THROWS",&count,ICE),("HITS",&h,GREEN),("MISSES",&m,VIOLET),("COINS EARNED",&earned,GOLD)])?;
            divider(&root)?;
            let p=f64::from(t.review.hits)/f64::from(n);let nn=f64::from(n);let z=1.959963984540054_f64;let z2=z*z;
            let center=(p+z2/(2.0*nn))/(1.0+z2/nn);let half=z*(p*(1.0-p)/nn+z2/(4.0*nn*nn)).sqrt()/(1.0+z2/nn);
            let probs=grid_node(2)?;
            for (label,num,den,value,color) in [("OBSERVED",t.review.hits,n,format!("{:.1}%",p*100.0),VIOLET),("LISTED",s.chance,100,format!("{}%",s.chance),ICE)]{
                let c=column()?;text(&c,label,TextStyle::Label,None)?;text(&c,&value,TextStyle::Heading,Some(color))?;segments(&c,num,den,10)?;probs.insert(&c,None);
            }
            root.insert(&probs,None);
            text(&root,&format!("95% Wilson interval: {:.1}–{:.1}% · rounded bars",(center-half).max(0.0)*100.0,(center+half).min(1.0)*100.0),TextStyle::Body,None)?;
            text(&root,"Small samples are noisy; assumes independent outcomes.",TextStyle::Muted,None)?;
        }
        _=>{}
    }
    divider(&root)?;
    text(&root,save_status,TextStyle::Muted,None)?;
    Ok(root)
}
fn show() -> Result<(), String> {
    PAGE.set(None);
    ECONOMY_SECTION.set(EconomySection::Shop);
    RANK_HISTORY_OPEN.set(false);
    JOURNAL_OPEN.set(false);
    let root = node(Hook::Root, Component::Column(stack(Space::Md, Align::Stretch, false)))?;
    let tabs = row()?;
    let mut nav = Vec::new();
    for (tag, label) in TABS {
        let n = node(tag, button(label, tag == Hook::Overview))?;
        tabs.insert(&n, None);
        nav.push((tag, n));
    }
    tabs.insert(&node(Hook::Refresh,button("Refresh",false))?,None);
    root.insert(&tabs, None);
    let body = content(Hook::Overview)?;
    root.insert(&body, None);
    let mounted = open_page("Snowball Lab · 2.1.0-ui.1", &root).map_err(|e| e.name().to_owned())?;
    PAGE.set(Some(Page { _mounted: mounted, root, body, nav, screen: Hook::Overview }));
    Ok(())
}
fn update(screen: Hook) -> Result<(), String> {
    PAGE.with_borrow_mut(|page| {
        let Some(p) = page.as_mut() else { return Ok(()); };
        let next = content(screen)?;
        p.root.remove(&p.body);
        p.root.insert(&next, None);
        p.body = next;
        p.screen = screen;
        for (tag, n) in &p.nav {
            let label = TABS.iter().find(|(t, _)| t == tag).map(|(_, l)| *l).unwrap_or("");
            n.update(&button(label, *tag == screen)).map_err(|e| e.name().to_owned())?;
        }
        Ok(())
    })
}
// Desktop mount accepts a single button, not a component tree.
fn mount_entry(tag: Hook, slot: Slot) -> Result<(Node, Mounted), String> {
    let entry = node(tag, Component::Button(Button {
        label: "Snowball Lab".to_owned(),
        icon: Some(Icon::Mana("PanelOpen".to_owned())),
        style: ButtonStyle::Icon, active: false, disabled: false,
    }))?;
    let mounted = mount(slot.name(), &entry).map_err(|e| e.name().to_owned())?;
    Ok((entry, mounted))
}

fn init_optional_entries() {
    match mount_entry(Hook::Header, Slot::HeaderActions) {
        Ok(entry) => HEADER.set(Some(entry)),
        Err(e) => write(Level::Warn, &format!("Snowball Lab: header unavailable: {e}")),
    }
    match mount_entry(Hook::ComposerPanel, Slot::ComposerActions) {
        Ok(entry) => COMPOSER.set(Some(entry)),
        Err(e) => write(Level::Warn, &format!("Snowball Lab: composer entry unavailable: {e}")),
    }
    match register(Hook::LocalSummary.into(), "snowlab", "Show your last observed Snowball Lab statistics locally", None) {
        Ok(command) => LOCAL_COMMAND.set(Some(command)),
        Err(_) => write(Level::Warn, "Snowball Lab: local command unavailable"),
    }
}

struct Preview;
#[sunbird_sdk::plugin(
    grants: [gateway],
    tags: Hook,
    description: "Snowball Lab observer and offline economy; 2.1.0-ui.1",
    version: "2.1.0-ui.1",
    author: "Snowball Lab",
)]
impl Plugin for Preview {
    async fn init() -> Result<(), String> {
        load_board();
        let mut subs=Vec::new();
        for (tag,event) in [(Hook::MessageCreate,GatewayEvent::MessageCreate),(Hook::MessageUpdate,GatewayEvent::MessageUpdate)]{
            subs.push(subscribe(tag.into(),event.name(),Filter{channel:Some(CHANNEL),guild:None,author:None}).map_err(|e|e.name().to_owned())?);
        }
        SUBS.set(subs);
        init_optional_entries();
        write(Level::Info, "Snowball Lab 2.1.0-ui.1: gateway subscriptions active; run self /stats");
        Ok(())
    }
    async fn gateway_event(_tag: Hook,payload:&Payload){observe(payload);}
    async fn command(tag: Hook, args: String, _place: Place) -> Outcome {
        if tag != Hook::LocalSummary { return Outcome::None; }
        if !args.trim().is_empty() { return Outcome::Reply("Usage: /snowlab".to_owned()); }
        if sync_account().is_none() { return Outcome::Reply("Snowball Lab: no active account.".to_owned()); }
        let t = TRACKER.with_borrow(|t| t.view());
        Outcome::Reply(local_summary::render(&t))
    }
    async fn ui_event(tag: Hook, event: Event, _place: Place) {
        let result = match (tag, event) {
            (Hook::Root, Event::Dismissed) => { PAGE.set(None); Ok(()) }
            (Hook::Header | Hook::ComposerPanel, Event::Press) => {
                if PAGE.with_borrow(|p| p.is_some()) { Ok(()) } else { show() }
            }
            (Hook::Overview | Hook::Leaderboard | Hook::Session | Hook::Economy | Hook::Diagnostics,
             Event::Press) => update(tag),
            (Hook::SessionJournal, Event::Press) => {
                if PAGE.with_borrow(|p|p.as_ref().is_some_and(|p|p.screen==Hook::Session)){
                    JOURNAL_OPEN.with_borrow_mut(|v|*v=!*v);
                    update(Hook::Session)
                }else{Ok(())}
            },
            (Hook::BoardHistory, Event::Press) => {
                if PAGE.with_borrow(|p|p.as_ref().is_some_and(|p|p.screen==Hook::Leaderboard)){
                    RANK_HISTORY_OPEN.with_borrow_mut(|v|*v=!*v);
                    update(Hook::Leaderboard)
                }else{Ok(())}
            },
            (Hook::EconomyCatalog, Event::Press) => {
                if PAGE.with_borrow(|p|p.as_ref().is_some_and(|p|p.screen==Hook::Economy)){
                    ECONOMY_SECTION.set(EconomySection::Catalog);update(Hook::Economy)
                }else{Ok(())}
            },
            (Hook::EconomyShop | Hook::EconomyCompare | Hook::EconomySimulation | Hook::EconomyTiming, Event::Press) => {
                let active=PAGE.with_borrow(|p|p.as_ref().is_some_and(|p|p.screen==Hook::Economy));
                if !active{Ok(())}else{
                    if let Some((_,section,_))=ECONOMY_SECTIONS.iter().find(|(hook,_,_)|*hook==tag){
                        ECONOMY_SECTION.set(*section);
                    }
                    update(Hook::Economy)
                }
            },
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
            (Hook::Refresh, Event::Press) => {
                let screen=PAGE.with_borrow(|p|p.as_ref().map(|p|p.screen));
                if let Some(screen)=screen {update(screen)}else{Ok(())}
            },
            _ => Ok(()),
        };
        if let Err(e) = result {
            write(Level::Warn, &format!("Snowball Lab 2.1.0-ui.1: {e}"));
            toast("Snowball Lab 2.1.0-ui.1 could not draw this screen");
        }
    }
}
