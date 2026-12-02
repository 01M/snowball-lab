//! Passive Snowball Bot observation; local archive Beta 2.
mod core;
mod archive;
use crate::archive::{Archive,Record};
use crate::core::{Tracker,Response,NAMES,parse_stats,parse_content};
use std::cell::RefCell;
use exports::sunbird::plugin::ui_handler::Event;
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
enum Hook { Header, Root, Static, Overview, Leaderboard, Session, Economy, Diagnostics, Refresh, MessageCreate, MessageUpdate }
const TABS: [(Hook, &str); 5] = [
    (Hook::Overview, "Overview"), (Hook::Leaderboard, "Leaderboard"),
    (Hook::Session, "Session"), (Hook::Economy, "Economy"), (Hook::Diagnostics, "Diagnostics"),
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
    static PAGE: RefCell<Option<Page>> = const { RefCell::new(None) };
    static TRACKER: RefCell<Tracker> = RefCell::new(Tracker::default());
    static ACCOUNT: RefCell<Option<u64>> = const { RefCell::new(None) };
    static ARCHIVE: RefCell<Option<Archive>> = const { RefCell::new(None) };
    static SAVE_STATUS: RefCell<&'static str> = const { RefCell::new("Waiting for account") };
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
        TRACKER.set(Tracker::default());ARCHIVE.set(None);*old=user;
        let Some(me)=user else{SAVE_STATUS.set("Waiting for account");return;};
        match storage::get(&archive_key(me)){
            Some(raw)=>match Archive::decode(&raw,me){
                Some(a)=>{ARCHIVE.set(Some(a));SAVE_STATUS.set("Historical archive loaded");}
                None=>{SAVE_STATUS.set("Invalid or unsupported archive; writes blocked");write(Level::Warn,"Snowball Beta 2: archive validation failed; original preserved");}
            },
            None=>{ARCHIVE.set(Some(Archive::new(me)));SAVE_STATUS.set("No archive returned by host");}
        }
    });
    user
}
fn persist(me:u64,message:u64){
    let r=TRACKER.with_borrow(|t|Record::from_tracker(t,message,now()));
    let Some(r)=r else{return;};
    ARCHIVE.with_borrow_mut(|slot|{
        let Some(a)=slot.as_mut() else{return;};
        if a.account!=me||!a.push(r){SAVE_STATUS.set("Archive rejected non-increasing record");return;}
        match storage::set(&archive_key(me),&a.encode()){
            Ok(())=>SAVE_STATUS.set("Write queued by host"),
            Err(e)=>{SAVE_STATUS.set("Host storage error; disk not confirmed");write(Level::Warn,&format!("Snowball Beta 2: storage error: {e:?}"));}
        }
    });
}
fn named(v:&Value,key:&str)->Option<String>{v.get(key)?.text()}
fn id(v:&Value,key:&str)->Option<u64>{v.get(key)?.unsigned()}
fn embed(v:&Value,title:&str)->Option<Value>{
    v.get("embeds")?.items().into_iter().find(|e|named(e,"title").is_some_and(|t|t.contains(title)))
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
                    write(Level::Warn,&format!("Snowball Beta 2: invalid stats field: {field}"));
                    Response::Invalid(field)
                }
            }
        }
        "upgrade" if embed(v,"Upgrade Shop").is_some()=>Response::Shop,
        _=>parse_content(command,&named(v,"content").unwrap_or_default()),
    }
}
fn observe(payload:&Payload){
    let Some(me)=sync_account() else{return;};
    let v=payload.json();
    if id(&v,"channel_id")!=Some(CHANNEL)||v.get("author").and_then(|a|id(&a,"id"))!=Some(BOT){return;}
    let Some(meta)=v.get("interaction_metadata").filter(|x|named(x,"name").is_some()).or_else(||v.get("interaction")) else{return;};
    let Some(command)=named(&meta,"name") else{return;};
    if !matches!(command.as_str(),"stats"|"collect"|"throw"|"upgrade"){return;}
    if meta.get("user").and_then(|u|id(&u,"id"))!=Some(me){return;}
    let Some(flags)=id(&v,"flags") else{return;};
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
    let outcome=TRACKER.with_borrow_mut(|t|t.apply(message,key,result));
    if matches!(outcome,"stats accepted"|"event accepted"){persist(me,message);}
    if outcome!="duplicate" {write(Level::Info,&format!("Snowball Beta 2: {command}: {outcome}"));}
}
fn content(screen: Hook) -> Result<Node,String>{
    sync_account();
    let t=TRACKER.with_borrow(Clone::clone);
    let root=column()?;
    let archive=ARCHIVE.with_borrow(Clone::clone);
    let save_status=SAVE_STATUS.with_borrow(|s|*s);
    text(&root,"BETA 2 · Passive observation · Local archive",TextStyle::Label,Some(ICE))?;
    divider(&root)?;
    if screen==Hook::Diagnostics {
        grid(&root,&[("RUNTIME","WASM",GREEN),("STORAGE",save_status,ICE),("GATEWAY","Incoming only",GREEN),("HISTORY","JS remains separate",ICE)])?;
        text(&root,&format!("Archive: {} / 32 segments · schema 1",archive.as_ref().map_or(0,|a|a.records.len())),TextStyle::Body,None)?;
        let entries=t.seen_len().to_string();let accepted=t.accepted.to_string();let duplicates=t.duplicates.to_string();let rejected=t.rejected.to_string();let cooldowns=t.cooldowns.to_string();
        grid(&root,&[("ACCEPTED",&accepted,GREEN),("DUPLICATES",&duplicates,ICE),("REJECTED",&rejected,GOLD),("WINDOW",&entries,ICE),("COOLDOWNS",&cooldowns,ICE)])?;
        text(&root,t.stale.unwrap_or("No parser warning"),TextStyle::Body,Some(if t.stale.is_some(){GOLD}else{GREEN}))?;
        text(&root,t.reconciliation,TextStyle::Muted,None)?;
        return Ok(root);
    }
    if matches!(screen,Hook::Leaderboard|Hook::Economy){
        text(&root,"Not ported yet",TextStyle::Heading,Some(ICE))?;
        text(&root,"Use the existing JS Observer for this module. No example values are shown as live data.",TextStyle::Body,None)?;
        return Ok(root);
    }
    if screen==Hook::Session {
        if let Some(a)=&archive{
            let history=grid_node(4)?;
            for label in ["SAVED UTC EPOCH MS","THROWS","HITS","COINS EARNED"]{
                let c=column()?;text(&c,label,TextStyle::Label,None)?;history.insert(&c,None);
            }
            for r in a.records.iter().rev().take(6){
                for value in [r.time.to_string(),(u64::from(r.hits)+u64::from(r.misses)).to_string(),r.hits.to_string(),r.earned.to_string()]{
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
            text(&root,&format!("Saved UTC epoch ms: {} · Segment: {} hits / {} misses · {} coins earned",r.time,r.hits,r.misses,r.earned),TextStyle::Body,None)?;
            text(&root,"Historical segment is not resumed or added to the current session.",TextStyle::Muted,None)?;
            divider(&root)?;
        }
        text(&root,"Waiting for a fresh self /stats",TextStyle::Heading,Some(ICE))?;
        text(&root,"Run /stats manually with no target, then press Refresh. No account data is imported from JavaScript.",TextStyle::Body,None)?;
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
            let inv=column()?;text(&inv,"Inventory · rounded if capacity > 10",TextStyle::Label,None)?;segments(&inv,s.balls,s.capacity,s.capacity.min(10))?;indicators.insert(&inv,None);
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
    let mounted = open_page("Snowball Lab · Beta 2", &root).map_err(|e| e.name().to_owned())?;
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
struct Preview;
#[sunbird_sdk::plugin(
    grants: [gateway],
    tags: Hook,
    description: "Snowball Lab passive observer with local archive; Beta 2",
    version: "2.0.0-beta.2",
    author: "Snowball Lab",
)]
impl Plugin for Preview {
    async fn init() -> Result<(), String> {
        let header = node(Hook::Header, Component::Button(Button {
            label: "Snowball Lab Beta 2".to_owned(),
            icon: Some(Icon::Mana("PanelOpen".to_owned())),
            style: ButtonStyle::Icon, active: false, disabled: false,
        }))?;
        let mounted = mount(Slot::HeaderActions.name(), &header).map_err(|e| e.name().to_owned())?;
        HEADER.set(Some((header, mounted)));
        let mut subs=Vec::new();
        for (tag,event) in [(Hook::MessageCreate,GatewayEvent::MessageCreate),(Hook::MessageUpdate,GatewayEvent::MessageUpdate)]{
            subs.push(subscribe(tag.into(),event.name(),Filter{channel:Some(CHANNEL),guild:None,author:None}).map_err(|e|e.name().to_owned())?);
        }
        SUBS.set(subs);
        write(Level::Info, "Snowball Lab Beta 2: passive gateway subscriptions active; run self /stats");
        Ok(())
    }
    async fn gateway_event(_tag: Hook,payload:&Payload){observe(payload);}
    async fn ui_event(tag: Hook, event: Event, _place: Place) {
        let result = match (tag, event) {
            (Hook::Root, Event::Dismissed) => { PAGE.set(None); Ok(()) }
            (Hook::Header, Event::Press) => {
                if PAGE.with_borrow(|p| p.is_some()) { Ok(()) } else { show() }
            }
            (Hook::Overview | Hook::Leaderboard | Hook::Session | Hook::Economy | Hook::Diagnostics,
             Event::Press) => update(tag),
            (Hook::Refresh, Event::Press) => {
                let screen=PAGE.with_borrow(|p|p.as_ref().map(|p|p.screen));
                if let Some(screen)=screen {update(screen)}else{Ok(())}
            },
            _ => Ok(()),
        };
        if let Err(e) = result {
            write(Level::Warn, &format!("Snowball Lab Beta 2: {e}"));
            toast("Snowball Lab Beta 2 could not draw this screen");
        }
    }
}
