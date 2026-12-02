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
fn line(parent: &Node, label: &str, value: &str, color: Option<u32>) -> Result<(), String> {
    let r = row()?;
    text(&r, label, TextStyle::Body, None)?;
    text(&r, value, TextStyle::Heading, color)?;
    parent.insert(&r, None);
    Ok(())
}
fn content(screen: Hook, preview: bool) -> Result<Node, String> {
    let root = column()?;
    text(&root, "UI PREVIEW · Fixed example data · Not connected to Observer", TextStyle::Label, Some(GOLD))?;
    divider(&root)?;
    match screen {
        Hook::Overview => {
            text(&root, "Player overview", TextStyle::Heading, Some(ICE))?;
            grid(&root, &[("BALANCE", "352 coins", GOLD), ("INVENTORY", "1 / 8", ICE),
                         ("TOTAL HITS", "44", GREEN), ("ACCURACY", "48.9%", VIOLET)])?;
            divider(&root)?;
            text(&root, "Upgrades", TextStyle::Heading, None)?;
            for (name, level) in [("Bigger Pockets", "1 / 10"), ("Snow Shovel", "3 / 5"),
                ("Aim Training", "1 / 10"), ("Warm Mittens", "0 / 5")] {
                line(&root, name, level, Some(ICE))?;
            }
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
            for (i, score) in scores.iter().enumerate() {
                let r = row()?;
                text(&r, &format!("#{:02}",i+1), TextStyle::Label, Some(if i==0 {GOLD} else {ICE}))?;
                text(&r, &format!("{score} hits"), TextStyle::Heading, None)?;
                if preview {
                    text(&r, &format!("+{}",changes[i]), TextStyle::Label,
                         if changes[i]>0 {Some(GREEN)} else {None})?;
                }
                root.insert(&r, None);
            }
            text(&root, "Eight example snapshots · position totals", TextStyle::Muted, None)?;
        }
        Hook::Session => {
            text(&root, "Example observation", TextStyle::Heading, Some(ICE))?;
            grid(&root, &[("THROWS", "7", ICE), ("HITS", "2", GREEN),
                         ("MISSES", "5", VIOLET), ("COINS EARNED", "35", GOLD)])?;
            divider(&root)?;
            line(&root, "Observed probability", "28.6%", Some(VIOLET))?;
            line(&root, "Listed probability", "54.0%", Some(ICE))?;
            text(&root, "95% Wilson interval: 8.2–64.1%", TextStyle::Body, None)?;
            text(&root, "Small sample; not evidence of biased outcomes.", TextStyle::Muted, None)?;
        }
        Hook::Economy => {
            text(&root, "Upgrade shop · Example layout", TextStyle::Heading, Some(ICE))?;
            for (name, cost, effect) in [
                ("Bigger Pockets", "30 coins", "8 → 11 capacity"),
                ("Snow Shovel", "175 coins", "4 → 5 per collect"),
                ("Aim Training", "40 coins", "54% → 58% listed chance"),
                ("Warm Mittens", "40 coins", "30s → 26s collect cooldown"),
            ] {
                line(&root, name, cost, Some(GOLD))?;
                text(&root, effect, TextStyle::Muted, None)?;
                divider(&root)?;
            }
            text(&root, "No purchases or calculations in this preview.", TextStyle::Muted, None)?;
        }
        Hook::Diagnostics => {
            text(&root, "Native component capability check", TextStyle::Heading, Some(ICE))?;
            for (label, value) in [("Runtime", "WASM"), ("Data", "Fixed examples"),
                ("Transport", "None"), ("Storage", "None"), ("Permissions", "No extra grants")] {
                line(&root, label, value, Some(GREEN))?;
            }
            text(&root, "Switch tabs to test in-place tree updates; close and reopen to test lifecycle.", TextStyle::Muted, None)?;
        }
        _ => return Err("not a screen".to_owned()),
    }
    Ok(root)
}
fn show() -> Result<(), String> {
    PAGE.set(None);
    let root = node(Hook::Root, Component::Column(stack(Space::Md, Align::Stretch, false)))?;
    let header = row()?;
    text(&header, "Snowball Lab", TextStyle::Heading, Some(ICE))?;
    text(&header, "2.0 alpha · Native UI", TextStyle::Muted, None)?;
    root.insert(&header, None);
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
    let mounted = open_page("Snowball Lab · UI Preview", &root).map_err(|e| e.name().to_owned())?;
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
    version: "2.0.0-alpha.1",
    author: "Snowball Lab",
)]
impl Plugin for Preview {
    async fn init() -> Result<(), String> {
        let header = node(Hook::Header, Component::Button(Button {
            label: "Snowball Lab UI Preview".to_owned(),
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
