use crate::model::{is_command_label, Snapshot, Suggestion};
use std::{thread, time::{Duration, Instant}};
use windows::{
    core::{Interface, Result},
    Win32::{
        System::Com::{CoCreateInstance, CoInitializeEx, CoUninitialize,
            CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED},
        UI::{
            Accessibility::*,
            WindowsAndMessaging::{GetForegroundWindow, GetWindowTextW},
        },
    },
};

struct Apartment;
impl Apartment {
    fn new() -> Result<Self> {
        unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?; }
        Ok(Self)
    }
}
impl Drop for Apartment {
    fn drop(&mut self) { unsafe { CoUninitialize() } }
}

fn snapshot(automation: &IUIAutomation, root: &IUIAutomationElement) -> Result<Option<Snapshot>> {
    unsafe {
        let condition = automation.CreateTrueCondition()?;
        let elements = root.FindAll(TreeScope_Descendants, &condition)?;
        let mut composer = None;
        let mut suggestions = Vec::new();
        for index in 0..elements.Length()? {
            let Ok(item) = elements.GetElement(index) else { continue };
            if item.CurrentAutomationId().is_ok_and(|s| s.to_string() == "chat-composer") {
                if item.CurrentIsOffscreen().is_ok_and(|b| !b.as_bool()) {
                    if composer.is_some() {
                        return Ok(None); // ambiguous composer: fail closed
                    }
                    composer = Some(item);
                }
                continue;
            }
            if item.CurrentControlType().ok() != Some(UIA_ListItemControlTypeId)
                || !item.CurrentIsOffscreen().is_ok_and(|b| !b.as_bool())
                || !item.CurrentIsEnabled().is_ok_and(|b| b.as_bool()) {
                continue;
            }
            let Ok(name) = item.CurrentName() else { continue };
            let name = name.to_string();
            if !is_command_label(&name) { continue; }
            let Ok(pattern) = item.GetCurrentPattern(UIA_SelectionItemPatternId)
                .and_then(|p| p.cast::<IUIAutomationSelectionItemPattern>()) else { continue };
            let Ok(selected) = pattern.CurrentIsSelected() else { continue };
            suggestions.push(Suggestion { name, selected: selected.as_bool() });
        }
        let Some(composer) = composer else { return Ok(None); };
        let value = composer.GetCurrentPattern(UIA_ValuePatternId)?
            .cast::<IUIAutomationValuePattern>()?;
        let document = composer.GetCurrentPattern(UIA_TextPatternId)
            .and_then(|p| p.cast::<IUIAutomationTextPattern>())
            .and_then(|p| p.DocumentRange())
            .and_then(|r| r.GetText(-1))
            .ok().map(|s| s.to_string());
        Ok(Some(Snapshot {
            focused: composer.CurrentHasKeyboardFocus()?.as_bool(),
            read_only: value.CurrentIsReadOnly()?.as_bool(),
            value: value.CurrentValue()?.to_string(),
            document,
            suggestions,
        }))
    }
}

fn report(s: &Snapshot, show_draft: bool) {
    println!("state: {} | focused: {} | read-only: {}",
        s.state(), s.focused, s.read_only);
    println!("value chars: {} | text pattern agrees: {:?}",
        s.value.chars().count(), s.document.as_ref().map(|d| d == &s.value));
    if show_draft {
        println!("value: {:?}", s.value);
        println!("document: {:?}", s.document);
    }
    println!("visible slash suggestions: {}", s.suggestions.len());
    for candidate in s.suggestions.iter().filter(|c| c.selected) {
        println!("selected: {:?}", candidate.name);
    }
}

pub fn run() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let mut seconds = 30u64;
    let mut show_draft = false;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--seconds" => {
                seconds = args.next().ok_or("missing duration")?.parse()?;
                if !(1..=120).contains(&seconds) {
                    return Err("duration must be 1..=120 seconds".into());
                }
            }
            "--show-draft" => show_draft = true,
            "--help" | "-h" => {
                println!("snowball-companion [--seconds 1..120] [--show-draft]");
                return Ok(());
            }
            _ => return Err(format!("unknown argument: {arg}").into()),
        }
    }
    let _apartment = Apartment::new()?;
    let automation: IUIAutomation = unsafe {
        CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER)?
    };
    println!("Read-only UIA probe. Open a private Discord test channel in 5 seconds.");
    thread::sleep(Duration::from_secs(5));
    let hwnd = unsafe { GetForegroundWindow() };
    let mut title = [0u16; 512];
    let len = unsafe { GetWindowTextW(hwnd, &mut title) };
    if len <= 0 || !String::from_utf16_lossy(&title[..len as usize]).ends_with("Discord") {
        return Err("foreground window title does not end with Discord".into());
    }
    // Never switch to a different window, and stop if focus leaves the bound window.
    let deadline = Instant::now() + Duration::from_secs(seconds);
    let mut previous: Option<Snapshot> = None;
    let mut missing = false;
    while Instant::now() < deadline {
        if unsafe { GetForegroundWindow() } != hwnd {
            println!("Foreground window changed; stopped.");
            break;
        }
        let observation = unsafe { automation.ElementFromHandle(hwnd) }
            .and_then(|root| snapshot(&automation, &root));
        if unsafe { GetForegroundWindow() } != hwnd {
            println!("Foreground window changed during inspection; stopped.");
            break;
        }
        match observation {
            Ok(Some(s)) => {
                missing = false;
                if previous.as_ref() != Some(&s) {
                    report(&s, show_draft);
                    previous = Some(s);
                }
            }
            Ok(None) => {
                if !missing { println!("No unique visible chat-composer."); }
                missing = true;
                previous = None;
            }
            Err(error) => {
                eprintln!("UIA read failed: {error}");
                previous = None;
            }
        }
        thread::sleep(Duration::from_millis(750));
    }
    println!("Probe finished.");
    Ok(())
}
