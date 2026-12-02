//! Independent, local capability diagnostics. No Discord write or HTTP grants.
use std::cell::{Cell, RefCell};
use exports::sunbird::plugin::{ui_handler::Event, commands_handler::Outcome};
use sunbird::plugin::{
    commands::{register, Command},
    gateway::{subscribe, Filter, Payload, Subscription},
    host::{current_user, running_on, sunbird_version},
    log::{write, Level},
    storage,
    types::{Icon, Place},
    ui::{add_shortcut, choose, copy, current_place, mount, open_page, toast, Align,
         Button, ButtonStyle, Choice, Component, Mounted, Node, Shortcut, Space, Stack,
         Text, TextStyle},
};
use sunbird_sdk::Slot;

const KEY: &str = "capability-probe-roundtrip-v1";
const FIXTURE: &str = "\"sunbird-probe-v1\"";

#[derive(Clone, Copy, PartialEq, Eq, sunbird_sdk::Tag)]
enum Hook {
    Header, Composer, Root, Static, Refresh, Dialog, Storage, Copy, ShortcutToggle,
    ShortcutPress, GatewayStart, GatewayStop, GatewayEvent, LocalCommand,
}
const LABELS: [&str; 12] = [
    "Header registration", "Header press", "Composer registration", "Composer press",
    "Page open / dismiss", "Dialog", "Storage round-trip", "Clipboard",
    "Shortcut registration / release", "Shortcut press", "Gateway subscription / callback",
    "Local command registration / callback",
];

struct Page { _mounted: Mounted, root: Node, body: Node }
thread_local! {
    static HEADER: RefCell<Option<(Node, Mounted)>> = const { RefCell::new(None) };
    static COMPOSER: RefCell<Option<(Node, Mounted)>> = const { RefCell::new(None) };
    static PAGE: RefCell<Option<Page>> = const { RefCell::new(None) };
    static SHORTCUT: RefCell<Option<Mounted>> = const { RefCell::new(None) };
    static COMMAND: RefCell<Option<Command>> = const { RefCell::new(None) };
    static GATEWAY: RefCell<Option<Subscription>> = const { RefCell::new(None) };
    static SCOPE: Cell<Option<(u64,u64)>> = const { Cell::new(None) };
    static RESULTS: RefCell<[String;12]> = RefCell::new(std::array::from_fn(|_| "Not tested".to_owned()));
    static OPENED: Cell<bool> = const { Cell::new(false) };
    static DIALOG_ACTIVE: Cell<bool> = const { Cell::new(false) };
}
fn record(i: usize, status: impl Into<String>) {
    let status = status.into();
    write(Level::Info, &format!("Capability Probe: {}: {}", LABELS[i], status));
    RESULTS.with_borrow_mut(|r| r[i] = status);
}
fn node(tag: Hook, component: Component) -> Result<Node,String> {
    Node::create(tag.into(), &component).map_err(|e| e.name().to_owned())
}
fn button(tag: Hook, label: &str) -> Result<Node,String> {
    node(tag, Component::Button(Button {
        label: label.to_owned(), icon: None, style: ButtonStyle::Secondary,
        active: false, disabled: false,
    }))
}
fn mount_entry(tag: Hook, slot: Slot) -> Result<(Node,Mounted),String> {
    let n = node(tag, Component::Button(Button {
        label: "Capability Probe".to_owned(), icon: Some(Icon::Mana("PanelOpen".to_owned())),
        style: ButtonStyle::Icon, active: false, disabled: false,
    }))?;
    let held = mount(slot.name(), &n).map_err(|e| e.name().to_owned())?;
    Ok((n,held))
}
fn text(parent: &Node, value: &str, style: TextStyle) -> Result<(),String> {
    parent.insert(&node(Hook::Static, Component::Text(Text {
        value: value.to_owned(), style, color: None,
    }))?, None);
    Ok(())
}
fn column() -> Result<Node,String> {
    node(Hook::Static, Component::Column(Stack { gap: Space::Sm, align: Align::Stretch, wrap: false }))
}
fn report() -> String {
    let p = current_place();
    let mut out = format!("Sunbird Capability Probe 0.1.0\nRuntime: {}\nPlatform: {:?}\nAccount present: {}\nChannel present: {}\nGuild present: {}\n",
        sunbird_version(), running_on(), current_user().is_some(), p.channel.is_some(), p.guild.is_some());
    RESULTS.with_borrow(|r| {
        for (label,status) in LABELS.iter().zip(r) {
            out.push_str(&format!("{label}: {status}\n"));
        }
    });
    out
}
fn body() -> Result<Node,String> {
    let n = column()?;
    text(&n, &report(), TextStyle::Body)?;
    text(&n, "Registration is not proof of callback delivery. No message content, IDs or request bodies are recorded.", TextStyle::Muted)?;
    for (tag,label) in [
        (Hook::Refresh,"Refresh report"), (Hook::Dialog,"Test native dialog"),
        (Hook::Storage,"Test storage"), (Hook::Copy,"Copy report"),
        (Hook::ShortcutToggle,"Register / release Ctrl+Alt+9"),
        (Hook::GatewayStart,"Observe next own message in current channel"),
        (Hook::GatewayStop,"Release Gateway subscription"),
    ] {
        n.insert(&button(tag,label)?,None);
    }
    Ok(n)
}
fn refresh() -> Result<(),String> {
    PAGE.with_borrow_mut(|p| {
        if let Some(p) = p.as_mut() {
            let b = body()?;
            p.root.remove(&p.body);
            p.root.insert(&b,None);
            p.body = b;
        }
        Ok(())
    })
}
fn show() -> Result<(),String> {
    if PAGE.with_borrow(|p|p.is_some()) { return refresh(); }
    let root = node(Hook::Root, Component::Column(Stack { gap: Space::Md, align: Align::Stretch, wrap: false }))?;
    let b = body()?;
    root.insert(&b,None);
    match open_page("Sunbird Capability Probe", &root) {
        Ok(mounted) => {
            OPENED.set(true);
            PAGE.set(Some(Page { _mounted: mounted, root, body: b }));
            record(4,"Open accepted; close/reopen to verify dismissal");
            refresh()
        }
        Err(e) => { record(4,format!("Error: {}",e.name())); Err(e.name().to_owned()) }
    }
}
fn stop_gateway() {
    GATEWAY.set(None);
    SCOPE.set(None);
}
fn storage_test() {
    // Only our dedicated probe key is touched; never overwrite existing data.
    if storage::keys().iter().any(|k| k == KEY) || storage::get(KEY).is_some() {
        record(6,"Skipped: probe key already exists");
        return;
    }
    match storage::set(KEY,FIXTURE) {
        Ok(()) => {
            let matches = storage::get(KEY).as_deref() == Some(FIXTURE);
            storage::delete(KEY);
            let removed = storage::get(KEY).is_none() && !storage::keys().iter().any(|k|k==KEY);
            record(6,if matches && removed {"PASS: in-memory set/get/delete; disk not verified"} else {"FAIL: round-trip or delete"});
        }
        Err(e) => {
            // A write-behind failure can occur after the in-memory change.
            storage::delete(KEY);
            record(6,format!("Error: {e:?}"));
        }
    }
}
fn start_gateway() {
    stop_gateway();
    let (Some(channel),Some(me)) = (current_place().channel,current_user()) else {
        record(10,"Skipped: no active account/channel");
        return;
    };
    match subscribe(Hook::GatewayEvent.into(),"MESSAGE_CREATE",Filter {
        channel: Some(channel), guild: None, author: Some(me),
    }) {
        Ok(s) => {
            SCOPE.set(Some((channel,me)));
            GATEWAY.set(Some(s));
            record(10,"Registered; waiting for your own manually sent message");
        }
        Err(e) => record(10,format!("Error: {e:?}")),
    }
}
struct Probe;
#[sunbird_sdk::plugin(
    tags: Hook,
    grants: [gateway],
    description: "Local Sunbird capability diagnostics",
    version: "0.1.0",
    author: "Snowball Lab",
)]
impl Plugin for Probe {
    async fn init() -> Result<(),String> {
        write(Level::Info,&format!("Capability Probe: runtime {} / {:?}",sunbird_version(),running_on()));
        match mount_entry(Hook::Header,Slot::HeaderActions) {
            Ok(h) => { HEADER.set(Some(h)); record(0,"Registered"); }
            Err(e) => record(0,format!("Error: {e}")),
        }
        match mount_entry(Hook::Composer,Slot::ComposerActions) {
            Ok(h) => { COMPOSER.set(Some(h)); record(2,"Registered"); }
            Err(e) => record(2,format!("Error: {e}")),
        }
        match register(Hook::LocalCommand.into(),"sunbirdprobe","Open the local capability report",None) {
            Ok(c) => { COMMAND.set(Some(c)); record(11,"Registered; callback not tested"); }
            Err(e) => record(11,format!("Error: {e:?}")),
        }
        // Independent failure reporting even if every entry point is unavailable.
        Ok(())
    }
    async fn command(tag: Hook,_args: String,_place: Place) -> Outcome {
        if tag != Hook::LocalCommand { return Outcome::None; }
        record(11,"PASS: command callback");
        Outcome::Reply(report())
    }
    async fn gateway_event(tag: Hook,payload: &Payload) {
        if tag != Hook::GatewayEvent { return; }
        let Some((channel,me)) = SCOPE.get() else { return; };
        if current_user()!=Some(me) || current_place().channel!=Some(channel) {
            stop_gateway();
            record(10,"Released: account or channel changed");
            let _=refresh();
            return;
        }
        if payload.channel()==Some(channel) && payload.author()==Some(me) {
            stop_gateway();
            record(10,"PASS: matching callback; subscription released");
            let _=refresh();
        }
    }
    async fn ui_event(tag: Hook,event: Event,_place: Place) {
        if tag==Hook::Root && matches!(&event,Event::Dismissed) {
            PAGE.set(None);
            stop_gateway();
            if OPENED.replace(false) { record(4,"PASS: open and dismissal callback"); }
            return;
        }
        if !matches!(event,Event::Press) { return; }
        match tag {
            Hook::Header | Hook::Composer => {
                record(if tag==Hook::Header {1} else {3},"PASS: press callback");
                if let Err(e)=show() { toast(&format!("Capability Probe: {e}")); }
                return;
            }
            Hook::Dialog => {
                if DIALOG_ACTIVE.replace(true) { return; }
                let answer=choose(Some("Capability Probe".to_owned()),Some("Choose Confirm to test native dialog callbacks.".to_owned()),
                    vec![Choice{label:"Confirm".to_owned(),icon:None,danger:false},Choice{label:"Cancel".to_owned(),icon:None,danger:false}]).await;
                DIALOG_ACTIVE.set(false);
                record(5,match answer {Some(0)=>"PASS: confirm index 0",Some(1)=>"PASS: cancel index 1",None=>"Dismissed or unavailable; verify visually",_=>"Unexpected selection"});
            }
            Hook::Storage => storage_test(),
            Hook::Copy => {
                record(7,"Copy requested; paste locally to verify");
                copy(&report());
            }
            Hook::ShortcutToggle => {
                if SHORTCUT.with_borrow(|h|h.is_some()) {
                    SHORTCUT.set(None);
                    record(8,"Released; verify shortcut no longer opens probe");
                } else {
                    match add_shortcut(Hook::ShortcutPress.into(),&Shortcut{key:"9".to_owned(),ctrl:true,shift:false,alt:true}) {
                        Ok(h)=>{ SHORTCUT.set(Some(h)); record(8,"Registered; press Ctrl+Alt+9"); }
                        Err(e)=>record(8,format!("Error: {}",e.name())),
                    }
                }
            }
            Hook::ShortcutPress => {
                record(9,"PASS: shortcut callback");
                let _=show();
            }
            Hook::GatewayStart => start_gateway(),
            Hook::GatewayStop => { stop_gateway(); record(10,"Released manually"); }
            Hook::Refresh => {},
            _ => return,
        }
        if let Err(e)=refresh() { write(Level::Warn,&format!("Capability Probe: redraw: {e}")); }
    }
}
