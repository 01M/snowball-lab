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
        let elements = root.FindAll(TreeScope_Descendants, &automation.CreateTrueCondition()?)?;
        let mut composer = None;
        let mut candidates = Vec::new();
        for index in 0..elements.Length()? {
            let Ok(item) = elements.GetElement(index) else { continue };
            let control_type = item.CurrentControlType().ok();
            if control_type == Some(UIA_EditControlTypeId) {
                if item.CurrentAutomationId().is_ok_and(|s| s.to_string() == "chat-composer")
                    && item.CurrentIsOffscreen().is_ok_and(|b| !b.as_bool()) {
                    if composer.is_some() { return Ok(None); }
                    composer = Some(item);
                }
            } else if control_type == Some(UIA_ListItemControlTypeId) {
                candidates.push(item);
            }
        }
        let Some(composer) = composer else { return Ok(None); };
        let value = composer.GetCurrentPattern(UIA_ValuePatternId)?
            .cast::<IUIAutomationValuePattern>()?;
        let draft = value.CurrentValue()?.to_string();
        let document = composer.GetCurrentPattern(UIA_TextPatternId)
            .and_then(|p| p.cast::<IUIAutomationTextPattern>())
            .and_then(|p| p.DocumentRange())
            .and_then(|r| r.GetText(-1))
            .ok().map(|s| s.to_string());
        let mut suggestions = Vec::new();
        if draft.starts_with('/') {
            for item in candidates {
                let Ok(name) = item.CurrentName() else { continue };
                let name = name.to_string();
                if !is_command_label(&name)
                    || !item.CurrentIsOffscreen().is_ok_and(|b| !b.as_bool())
                    || !item.CurrentIsEnabled().is_ok_and(|b| b.as_bool()) {
                    continue;
                }
                let Ok(pattern) = item.GetCurrentPattern(UIA_SelectionItemPatternId)
                    .and_then(|p| p.cast::<IUIAutomationSelectionItemPattern>()) else { continue };
                let Ok(selected) = pattern.CurrentIsSelected() else { continue };
                // Structural evidence only: do not require a translated menu title.
                let container = pattern.CurrentSelectionContainer().ok()
                    .filter(|c| c.CurrentControlType().ok() == Some(UIA_ListControlTypeId)
                        && c.CurrentIsOffscreen().is_ok_and(|b| !b.as_bool())
                        && c.GetCurrentPattern(UIA_SelectionPatternId).is_ok())
                    .map(|c| c.CurrentName().map(|n| n.to_string()).unwrap_or_default());
                suggestions.push(Suggestion { name, selected: selected.as_bool(), container });
            }
        }
        if value.CurrentValue()?.to_string() != draft { return Ok(None); }
        Ok(Some(Snapshot {
            focused: composer.CurrentHasKeyboardFocus()?.as_bool(),
            read_only: value.CurrentIsReadOnly()?.as_bool(),
            value: draft,
            document,
            suggestions,
        }))
    }
}

fn report(s: &Snapshot, show_draft: bool, elapsed: Duration) {
    println!("state: {} | focused: {} | read-only: {} | sample: {} ms",
        s.state().label(), s.focused, s.read_only, elapsed.as_millis());
    println!("value chars: {} | text pattern agrees: {:?}",
        s.value.chars().count(), s.document.as_ref().map(|d| d == &s.value));
    if show_draft {
        println!("value: {:?}", s.value);
        println!("document: {:?}", s.document);
    }
    println!("visible slash suggestions: {} | container verified: {} | selected: {}",
        s.suggestions.len(), s.suggestions.iter().filter(|c| c.container.is_some()).count(),
        s.suggestions.iter().filter(|c| c.selected).count());
    for candidate in s.suggestions.iter().filter(|c| c.selected) {
        println!("selected: {:?} | container: {:?}", candidate.name, candidate.container);
    }
}

// One explicit, non-submitting control test, for a private test channel.
// Re-check the window and empty composer immediately before requesting focus.
fn focus_empty(automation: &IUIAutomation,
    hwnd: windows::Win32::Foundation::HWND) -> Result<bool> {
    unsafe {
        if GetForegroundWindow() != hwnd { return Ok(false); }
        let root = automation.ElementFromHandle(hwnd)?;
        let items = root.FindAll(TreeScope_Descendants, &automation.CreateTrueCondition()?)?;
        let mut composer = None;
        for i in 0..items.Length()? {
            let item = items.GetElement(i)?;
            if item.CurrentControlType().ok() == Some(UIA_EditControlTypeId)
                && item.CurrentAutomationId().is_ok_and(|s| s.to_string() == "chat-composer")
                && item.CurrentIsOffscreen().is_ok_and(|b| !b.as_bool()) {
                if composer.is_some() { return Ok(false); }
                composer = Some(item);
            }
        }
        let Some(item) = composer else { return Ok(false); };
        let value = item.GetCurrentPattern(UIA_ValuePatternId)?.cast::<IUIAutomationValuePattern>()?;
        if !value.CurrentValue()?.to_string().is_empty()
            || value.CurrentIsReadOnly()?.as_bool()
            || !item.CurrentIsEnabled()?.as_bool()
            || !item.CurrentIsKeyboardFocusable()?.as_bool()
            || GetForegroundWindow() != hwnd { return Ok(false); }
        item.SetFocus()?;
        Ok(true)
    }
}

pub fn run() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let mut seconds = 30u64;
    let mut show_draft = false;
    let mut focus_test = false;
    let mut interval_ms = 500u64;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--seconds" => {
                seconds = args.next().ok_or("missing duration")?.parse()?;
                if !(1..=120).contains(&seconds) {
                    return Err("duration must be 1..=120 seconds".into());
                }
            }
            "--show-draft" => show_draft = true,
            "--focus-test" => focus_test = true,
            "--interval-ms" => {
                interval_ms = args.next().ok_or("missing interval")?.parse()?;
                if !(250..=2000).contains(&interval_ms) {
                    return Err("interval must be 250..=2000 ms".into());
                }
            }
            "--help" | "-h" => {
                println!("snowball-companion [--seconds 1..120] [--show-draft] [--interval-ms 250..2000] [--focus-test]");
                return Ok(());
            }
            _ => return Err(format!("unknown argument: {arg}").into()),
        }
    }
    let _apartment = Apartment::new()?;
    let automation: IUIAutomation = unsafe {
        CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER)?
    };
    println!("UIA diagnostic. Open Discord in 5 seconds. Never submits commands.");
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
    let mut samples = 0u64;
    let mut failures = 0u64;
    let mut total_us = 0u128;
    let mut max_us = 0u128;
    let mut focus_attempted = false;
    while Instant::now() < deadline {
        if unsafe { GetForegroundWindow() } != hwnd {
            println!("Foreground window changed; stopped.");
            break;
        }
        let started = Instant::now();
        let observation = unsafe { automation.ElementFromHandle(hwnd) }
            .and_then(|root| snapshot(&automation, &root));
        if unsafe { GetForegroundWindow() } != hwnd {
            println!("Foreground window changed during inspection; stopped.");
            break;
        }
        let elapsed = started.elapsed();
        samples += 1;
        total_us += elapsed.as_micros();
        max_us = max_us.max(elapsed.as_micros());
        match observation {
            Ok(Some(s)) => {
                missing = false;
                if previous.as_ref() != Some(&s) {
                    report(&s, show_draft, elapsed);
                    previous = Some(s.clone());
                }
                if focus_test && !focus_attempted && s.value.is_empty() && !s.focused
                    && s.suggestions.is_empty() && !s.read_only {
                    focus_attempted = true;
                    println!("focus request: {:?}; verify next snapshot", focus_empty(&automation, hwnd));
                }
            }
            Ok(None) => {
                failures += 1;
                if !missing { println!("No stable unique visible chat-composer."); }
                missing = true;
                previous = None;
            }
            Err(error) => {
                failures += 1;
                eprintln!("UIA read failed: {error}");
                previous = None;
            }
        }
        thread::sleep(Duration::from_millis(interval_ms).saturating_sub(started.elapsed()));
    }
    if samples > 0 {
        println!("samples: {samples} | unavailable: {failures} | mean: {:.1} ms | max: {:.1} ms",
            total_us as f64 / samples as f64 / 1000.0, max_us as f64 / 1000.0);
    }
    if focus_test && !focus_attempted { println!("Focus test not attempted: no eligible snapshot."); }
    println!("Probe finished.");
    Ok(())
}
