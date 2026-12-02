//! Native UI capability prototype. Fixed examples only; no live data or transport.
use std::cell::RefCell;
use exports::sunbird::plugin::ui_handler::Event;
use sunbird::plugin::{
    log::{write, Level},
    types::{Icon, Place},
    ui::{mount, open_page, toast, Align, Button, ButtonStyle, Component,
         Mounted, Node, Scroll, Space, Stack, Text, TextStyle, Toggle},
};
use sunbird_sdk::Slot;

const ICE: u32 = 0x93C5FD;
const GOLD: u32 = 0xE9C678;
const GREEN: u32 = 0x86EFAC;
const VIOLET: u32 = 0xB4B5FF;

#[derive(Clone, Copy, PartialEq, Eq, sunbird_sdk::Tag)]
enum Hook { Header, Root, Static, Overview, Leaderboard, Session, Economy, Diagnostics, PreviewToggle }
const TABS: [(Hook, &str); 5] = [
    (Hook::Overview, "Overview"), (Hook::Leaderboard, "Leaderboard"),
    (Hook::Session, "Session"), (Hook::Economy, "Economy"), (Hook::Diagnostics, "Diagnostics"),
];
struct Page {
    _mounted: Mounted,
    root: Node,
    body: Node,
    nav: Vec<(Hook, Node)>,
    preview: bool,
}
thread_local! {
    static HEADER: RefCell<Option<(Node, Mounted)>> = const { RefCell::new(None) };
    static PAGE: RefCell<Option<Page>> = const { RefCell::new(None) };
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
// Six fixed-width icon tiles. Each interval spans three tiles; x denotes
// snapshot order, not elapsed time. The y axis is change from the first value.
const TREND_SCALE: u32 = 64;
fn trend_points(values: [u32; 3]) -> [u32; 7] {
    let y = values.map(|v| 21 - segment_count(v.saturating_sub(values[0]), TREND_SCALE, 18));
    let mut points = [0; 7];
    for i in 0..=6 {
        let j = (i / 3).min(1);
        let k = (i - j*3) as u32;
        points[i] = (y[j]*(3-k) + y[j+1]*k + 1)/3;
    }
    points
}
fn trend(parent: &Node, values: [u32; 3]) -> Result<(), String> {
    let p = trend_points(values);
    let r = node(Hook::Static, Component::Row(stack(Space::None, Align::Center, false)))?;
    for i in 0..6 {
        let svg = format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M0 {} L24 {}" stroke="currentColor" stroke-width="2" fill="none"/></svg>"#, p[i], p[i+1]);
        let n = node(Hook::Static, Component::Icon(Icon::Svg(svg)))?;
        r.insert(&n, None);
    }
    parent.insert(&r, None);
    Ok(())
}
fn cell(parent: &Node, value: &str, style: TextStyle, color: Option<u32>) -> Result<(), String> {
    let c = column()?;
    text(&c, value, style, color)?;
    parent.insert(&c, None);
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
fn content(screen: Hook, preview: bool) -> Result<Node, String> {
    let root = column()?;
    text(&root, "UI PREVIEW · Fixed example data · Not connected to Observer", TextStyle::Label, Some(GOLD))?;
    divider(&root)?;
    match screen {
        Hook::Overview => {
            text(&root, "Player overview", TextStyle::Heading, Some(ICE))?;
            let metrics = grid_node(4)?;
            for (label, value, color, detail) in [
                ("BALANCE", "352 coins", GOLD, "Wallet"),
                ("INVENTORY", "1 / 8", ICE, "12.5% filled"),
                ("TOTAL HITS", "44", GREEN, "46 misses"),
                ("ACCURACY", "48.9%", VIOLET, "54% listed"),
            ] {
                let c = column()?;
                text(&c, label, TextStyle::Label, None)?;
                text(&c, value, TextStyle::Heading, Some(color))?;
                text(&c, detail, TextStyle::Muted, None)?;
                metrics.insert(&c, None);
            }
            root.insert(&metrics, None);
            let indicators = grid_node(2)?;
            for (label, n, max, slots) in [
                ("Inventory · 1 of 8", 1, 8, 8),
                ("Accuracy · 44 of 90 (rounded bar)", 44, 90, 10),
            ] {
                let c = column()?;
                text(&c, label, TextStyle::Label, None)?;
                segments(&c, n, max, slots)?;
                indicators.insert(&c, None);
            }
            root.insert(&indicators, None);
            divider(&root)?;
            text(&root, "Upgrades", TextStyle::Heading, None)?;
            let upgrades = grid_node(2)?;
            upgrade(&upgrades, "Bigger Pockets", 1, 10, POCKET_ICON)?;
            upgrade(&upgrades, "Snow Shovel", 3, 5, SHOVEL_ICON)?;
            upgrade(&upgrades, "Aim Training", 1, 10, AIM_ICON)?;
            upgrade(&upgrades, "Warm Mittens", 0, 5, MITTEN_ICON)?;
            root.insert(&upgrades, None);
            divider(&root)?;
            grid(&root, &[("YOUR RANK", "#62", ICE), ("TOP 10", "798 hits", VIOLET)])?;
        }
        Hook::Leaderboard => {
            text(&root, "Top snipers", TextStyle::Heading, Some(ICE))?;
            root.insert(&node(Hook::PreviewToggle, Component::Toggle(Toggle {
                label: "Show change column (preview only)".to_owned(), on: preview,
            }))?, None);
            let scores = [4396,2829,2734,2704,2055,1618,1611,1436,799,798];
            let changes = [0,0,10,12,0,0,0,0,0,5];
            let cells = grid_node(if preview { 4 } else { 3 })?;
            for label in if preview { vec!["RANK","HITS","RELATIVE SCORE","CHANGE"] } else { vec!["RANK","HITS","RELATIVE SCORE"] } {
                cell(&cells, label, TextStyle::Label, None)?;
            }
            for (i, score) in scores.iter().enumerate() {
                cell(&cells, &format!("#{:02}",i+1), TextStyle::Body, Some(if i==0 {GOLD} else {ICE}))?;
                cell(&cells, &score.to_string(), TextStyle::Heading, None)?;
                let bar = column()?;
                segments(&bar, *score, scores[0], 5)?;
                cells.insert(&bar, None);
                if preview {
                    cell(&cells, &format!("+{}",changes[i]), TextStyle::Body,
                         if changes[i]>0 {Some(GREEN)} else {None})?;
                }
            }
            root.insert(&cells, None);
            divider(&root)?;
            text(&root, "History · three observed example snapshots", TextStyle::Heading, Some(ICE))?;
            let history = grid_node(5)?;
            for label in ["POSITION", "06:18", "06:19", "06:24", "TREND"] {
                cell(&history, label, TextStyle::Label, None)?;
            }
            for (label, values) in [("#1", [4395,4396,4396]), ("#3", [2670,2681,2734]),
                ("#5", [2055,2055,2055]), ("#10", [770,770,798])] {
                cell(&history, label, TextStyle::Body, Some(ICE))?;
                for value in values { cell(&history, &value.to_string(), TextStyle::Body, None)?; }
                let c = column()?;
                trend(&c, values)?;
                text(&c, &format!("+{}", values[2].saturating_sub(values[0])), TextStyle::Label, Some(if values[2]>values[0] { GREEN } else { ICE }))?;
                history.insert(&c, None);
            }
            root.insert(&history, None);
            text(&root, "Rank bars: 5 steps relative to #1. Trends: common 0–64 hit change scale, equal spacing per snapshot (not time). Position totals, not players.", TextStyle::Muted, None)?;
        }
        Hook::Session => {
            text(&root, "Example observation", TextStyle::Heading, Some(ICE))?;
            grid(&root, &[("THROWS", "7", ICE), ("HITS", "2", GREEN),
                         ("MISSES", "5", VIOLET), ("COINS EARNED", "35", GOLD)])?;
            divider(&root)?;
            let probabilities = grid_node(2)?;
            for (label, value, n, max, color) in [
                ("OBSERVED", "28.6%", 2, 7, VIOLET),
                ("LISTED", "54.0%", 54, 100, ICE)
            ] {
                let c = column()?;
                text(&c, label, TextStyle::Label, None)?;
                text(&c, value, TextStyle::Heading, Some(color))?;
                segments(&c, n, max, 10)?;
                probabilities.insert(&c, None);
            }
            root.insert(&probabilities, None);
            text(&root, "95% Wilson interval: 8.2–64.1% · bars rounded to 10 steps", TextStyle::Body, None)?;
            text(&root, "Small sample; not evidence of biased outcomes.", TextStyle::Muted, None)?;
        }
        Hook::Economy => {
            text(&root, "Upgrade shop · Example layout", TextStyle::Heading, Some(ICE))?;
            let shop = grid_node(2)?;
            for (name, cost, effect, path) in [
                ("Bigger Pockets", "30 coins", "8 → 11 capacity", POCKET_ICON),
                ("Snow Shovel", "175 coins", "4 → 5 per collect", SHOVEL_ICON),
                ("Aim Training", "40 coins", "54% → 58% listed chance", AIM_ICON),
                ("Warm Mittens", "40 coins", "30s → 26s collect cooldown", MITTEN_ICON),
            ] {
                let c = column()?;
                let h = row()?;
                icon(&h, path);
                text(&h, name, TextStyle::Heading, None)?;
                c.insert(&h, None);
                text(&c, cost, TextStyle::Heading, Some(GOLD))?;
                text(&c, effect, TextStyle::Muted, None)?;
                divider(&c)?;
                shop.insert(&c, None);
            }
            root.insert(&shop, None);
            text(&root, "No purchases or calculations in this preview.", TextStyle::Muted, None)?;
        }
        Hook::Diagnostics => {
            text(&root, "Native component capability check", TextStyle::Heading, Some(ICE))?;
            grid(&root, &[("RUNTIME","WASM",GREEN), ("DATA","Fixed examples",GOLD),
                ("TRANSPORT","None",GREEN), ("STORAGE","None",GREEN)])?;
            divider(&root)?;
            text(&root, "Renderer checks", TextStyle::Heading, Some(ICE))?;
            grid(&root, &[("SVG ICONS", "Verified in Alpha 3", GREEN),
                ("GRID LAYOUT", "Verified in Alpha 3", GREEN),
                ("PNG DATA URI", "Not rendered in Alpha 2", GOLD),
                ("TAB BUTTON ICONS", "Ignored by desktop host", GOLD)])?;
            divider(&root)?;
            text(&root, "Vector trend probe", TextStyle::Heading, Some(ICE))?;
            trend(&root, [2670,2681,2734])?;
            text(&root, "Expected: gentle rise, then steeper rise. Six adjacent tiles; joins may be visible.", TextStyle::Body, None)?;
            text(&root, "All numbers are fixed examples. No extra grants. No performance benchmark yet.", TextStyle::Muted, None)?;
        }
        _ => return Err("not a screen".to_owned()),
    }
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
    root.insert(&tabs, None);
    let body = content(Hook::Overview, true)?;
    root.insert(&body, None);
    let mounted = open_page("Snowball Lab · Alpha 4", &root).map_err(|e| e.name().to_owned())?;
    PAGE.set(Some(Page { _mounted: mounted, root, body, nav, preview: true }));
    Ok(())
}
fn update(screen: Hook, preview: Option<bool>) -> Result<(), String> {
    PAGE.with_borrow_mut(|page| {
        let Some(p) = page.as_mut() else { return Ok(()); };
        let next_preview = preview.unwrap_or(p.preview);
        let next = content(screen, next_preview)?;
        p.root.remove(&p.body);
        p.root.insert(&next, None);
        p.body = next;
        p.preview = next_preview;
        for (tag, n) in &p.nav {
            let label = TABS.iter().find(|(t, _)| t == tag).map(|(_, l)| *l).unwrap_or("");
            n.update(&button(label, *tag == screen)).map_err(|e| e.name().to_owned())?;
        }
        Ok(())
    })
}
struct Preview;
#[sunbird_sdk::plugin(
    grants: [],
    tags: Hook,
    description: "Snowball Lab native UI preview; example data only",
    version: "2.0.0-alpha.4",
    author: "Snowball Lab",
)]
impl Plugin for Preview {
    async fn init() -> Result<(), String> {
        let header = node(Hook::Header, Component::Button(Button {
            label: "Snowball Lab UI Alpha 4".to_owned(),
            icon: Some(Icon::Mana("PanelOpen".to_owned())),
            style: ButtonStyle::Icon, active: false, disabled: false,
        }))?;
        let mounted = mount(Slot::HeaderActions.name(), &header).map_err(|e| e.name().to_owned())?;
        HEADER.set(Some((header, mounted)));
        write(Level::Info, "Snowball Lab UI preview loaded; no live data");
        Ok(())
    }
    async fn ui_event(tag: Hook, event: Event, _place: Place) {
        let result = match (tag, event) {
            (Hook::Root, Event::Dismissed) => { PAGE.set(None); Ok(()) }
            (Hook::Header, Event::Press) => {
                if PAGE.with_borrow(|p| p.is_some()) { Ok(()) } else { show() }
            }
            (Hook::Overview | Hook::Leaderboard | Hook::Session | Hook::Economy | Hook::Diagnostics,
             Event::Press) => update(tag, None),
            (Hook::PreviewToggle, Event::Toggled(on)) => update(Hook::Leaderboard, Some(on)),
            _ => Ok(()),
        };
        if let Err(e) = result {
            write(Level::Warn, &format!("Snowball Lab UI preview: {e}"));
            toast("Snowball Lab UI preview could not draw this screen");
        }
    }
}
