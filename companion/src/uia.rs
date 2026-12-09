use crate::model::{argument_like, is_command_label, ArgumentList, Command, Snapshot, Suggestion, ReadAbsence, ReadObservation};
use crate::prepare::{Action, Outcome, Phase, Preparation, SetupReadiness, setup_readiness, result_readiness, ComposerFault, composer_integrity};
use std::{thread, time::{Duration, Instant}};
use windows::{
    core::{Interface, Result, VARIANT},
    Win32::{
        System::Com::{CoCreateInstance, CoInitializeEx, CoUninitialize,
            CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED},
        UI::{
            Accessibility::*,
            Input::KeyboardAndMouse::{SendInput, GetAsyncKeyState, INPUT, INPUT_0, INPUT_KEYBOARD,
                KEYBDINPUT, KEYEVENTF_UNICODE, KEYEVENTF_KEYUP, VIRTUAL_KEY, VK_CONTROL, VK_MENU, VK_SHIFT, VK_LWIN, VK_RWIN, VK_TAB, VK_RETURN, VK_V, KEYBD_EVENT_FLAGS},
            WindowsAndMessaging::{GetForegroundWindow, GetWindowTextW, GetWindowThreadProcessId, IsIconic, IsWindow},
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

// Search only the composer identity; never enumerate unrelated controls.
// Keep the uniqueness check even when the keyboard focus belongs to a picker.
// Any failed property read of a returned candidate invalidates this lookup.
fn find_composer(automation:&IUIAutomation,root:&IUIAutomationElement)->Result<ReadObservation<IUIAutomationElement>>{
    unsafe{
        let condition=automation.CreatePropertyCondition(UIA_AutomationIdPropertyId,&VARIANT::from("chat-composer"))?;
        let items=root.FindAll(TreeScope_Descendants,&condition)?;
        let mut composer=None;
        for index in 0..items.Length()?{
            let item=items.GetElement(index)?;
            if item.CurrentAutomationId()?.to_string()!="chat-composer"{
                return Ok(ReadObservation::Unavailable(ReadAbsence::ComposerIdentityChanged));
            }
            if item.CurrentControlType()?!=UIA_EditControlTypeId||item.CurrentIsOffscreen()?.as_bool(){
                continue;
            }
            if composer.is_some(){return Ok(ReadObservation::Unavailable(ReadAbsence::AmbiguousComposer));}
            composer=Some(item);
        }
        Ok(match composer{
            Some(item)=>ReadObservation::Observed(item),
            None=>ReadObservation::Unavailable(ReadAbsence::MissingComposer),
        })
    }
}

// Filter before returning the array. UIA can still traverse the provider's
// tree internally; this only removes the client's unrelated property reads.
fn find_list_items(automation:&IUIAutomation,root:&IUIAutomationElement)->Result<IUIAutomationElementArray>{
    unsafe{
        let condition=automation.CreatePropertyCondition(UIA_ControlTypePropertyId,&VARIANT::from(UIA_ListItemControlTypeId.0))?;
        root.FindAll(TreeScope_Descendants,&condition)
    }
}

// A stale element is an invalid observation, not evidence that an optional
// property, selection or container is absent. Preserve the previous handling
// of other optional-pattern failures.
fn optional_read<T>(read:Result<T>)->Result<Option<T>>{
    match read{
        Ok(value)=>Ok(Some(value)),
        Err(e) if e.code().0 as u32==crate::cycle::ELEMENT_NOT_AVAILABLE=>Err(e),
        Err(_)=>Ok(None),
    }
}

fn snapshot(automation: &IUIAutomation, root: &IUIAutomationElement, inspect_arguments: bool) -> Result<ReadObservation<Snapshot>> {
    unsafe {
        let composer=match find_composer(automation,root)?{
            ReadObservation::Observed(item)=>item,
            ReadObservation::Unavailable(reason)=>return Ok(ReadObservation::Unavailable(reason)),
        };
        let value = composer.GetCurrentPattern(UIA_ValuePatternId)?
            .cast::<IUIAutomationValuePattern>()?;
        let draft = value.CurrentValue()?.to_string();
        let document = optional_read(composer.GetCurrentPattern(UIA_TextPatternId)
            .and_then(|p| p.cast::<IUIAutomationTextPattern>())
            .and_then(|p| p.DocumentRange())
            .and_then(|r| r.GetText(-1)))?.map(|text|text.to_string());
        let mut suggestions = Vec::new();
        let mut argument_lists: Vec<ArgumentList> = Vec::new();
        if draft.starts_with('/') {
            let candidates=find_list_items(automation,root)?;
            for index in 0..candidates.Length()?{
                let item=candidates.GetElement(index)?;
                if item.CurrentControlType()?!=UIA_ListItemControlTypeId{return Ok(ReadObservation::Unavailable(ReadAbsence::ListItemTypeChanged));}
                let Some(name) = optional_read(item.CurrentName())? else { continue };
                let name = name.to_string();
                let slash_label = is_command_label(&name);
                if (!slash_label && !(inspect_arguments && argument_like(&draft)))
                    || !optional_read(item.CurrentIsOffscreen())?.is_some_and(|b| !b.as_bool())
                    || !optional_read(item.CurrentIsEnabled())?.is_some_and(|b| b.as_bool()) {
                    continue;
                }
                let Some(pattern) = optional_read(item.GetCurrentPattern(UIA_SelectionItemPatternId)
                    .and_then(|p| p.cast::<IUIAutomationSelectionItemPattern>()))? else { continue };
                let Some(selected) = optional_read(pattern.CurrentIsSelected())? else { continue };
                // Structural evidence only: do not require a translated menu title.
                let container = match optional_read(pattern.CurrentSelectionContainer())? {
                    Some(c) if optional_read(c.CurrentControlType())? == Some(UIA_ListControlTypeId)
                        && optional_read(c.CurrentIsOffscreen())?.is_some_and(|b| !b.as_bool())
                        && optional_read(c.GetCurrentPattern(UIA_SelectionPatternId))?.is_some() =>
                        Some(optional_read(c.CurrentName())?.map(|n| n.to_string()).unwrap_or_default()),
                    _=>None,
                };
                if slash_label {
                    suggestions.push(Suggestion { name, selected: selected.as_bool(), container });
                } else if let Some(container) = container {
                    // Group by accessible container label for diagnostics only.
                    // Never retain candidate user names or claim user identity.
                    if let Some(group) = argument_lists.iter_mut().find(|g| g.container == container) {
                        group.visible_items += 1;
                        group.selected_items += usize::from(selected.as_bool());
                    } else {
                        argument_lists.push(ArgumentList { container, visible_items: 1,
                            selected_items: usize::from(selected.as_bool()) });
                    }
                }
            }
        }
        if value.CurrentValue()?.to_string() != draft { return Ok(ReadObservation::Unavailable(ReadAbsence::DraftChanged)); }
        Ok(ReadObservation::Observed(Snapshot {
            composer_name: composer.CurrentName()?.to_string(),
            focused: composer.CurrentHasKeyboardFocus()?.as_bool(),
            read_only: value.CurrentIsReadOnly()?.as_bool(),
            value: draft,
            document,
            suggestions,
            argument_lists,
        }))
    }
}

// Active observations retain a specific reason and refuse any incomplete
// sample. Only the typed foreground interruption may enter Focus Pause.
fn strict_snapshot(observation:ReadObservation<Snapshot>)->std::result::Result<Option<Snapshot>,Box<dyn std::error::Error>>{
    match observation{
        ReadObservation::Observed(s)=>Ok(Some(s)),
        ReadObservation::Unavailable(ReadAbsence::MissingComposer)=>Ok(None),
        ReadObservation::Unavailable(reason)=>Err(format!("UIA snapshot unavailable: {}; no further input",reason.reason()).into()),
    }
}

// A focus interruption is not an absent composer or a provider failure.
// Only the existing unlimited pause path may consume this typed outcome.
#[derive(Debug)]
struct SnapshotFocusInterrupted;
impl std::fmt::Display for SnapshotFocusInterrupted{
    fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{
        f.write_str("foreground changed during UIA snapshot; no further input")
    }
}
impl std::error::Error for SnapshotFocusInterrupted{}

fn check_snapshot_window(identity_matches:bool,foreground:bool)->std::result::Result<(),Box<dyn std::error::Error>>{
    if !identity_matches{return Err("UIA snapshot window identity changed; no further input".into());}
    if !foreground{return Err(Box::new(SnapshotFocusInterrupted));}
    Ok(())
}
fn focus_aware_sample(observation:std::result::Result<Option<Snapshot>,Box<dyn std::error::Error>>,
    allow_pause:bool,missing:&'static str)->std::result::Result<Option<Snapshot>,Box<dyn std::error::Error>>{
    match observation{
        Ok(Some(s))=>Ok(Some(s)),
        Ok(None)=>Err(missing.into()),
        Err(e) if allow_pause&&e.is::<SnapshotFocusInterrupted>()=>Ok(None),
        Err(e)=>Err(e),
    }
}

// Only at passive boundaries (before input or after verified clearance),
// a missing composer or stale read may enter the existing focus pause.
// Active draft and uncertain submission paths keep strict read handling.
fn idle_sample(observation:std::result::Result<Option<Snapshot>,Box<dyn std::error::Error>>,
    unlimited:bool)->std::result::Result<Option<Snapshot>,Box<dyn std::error::Error>>{
    if unlimited{
        match &observation{
            Ok(None)=>return Ok(None),
            Err(e) if e.downcast_ref::<windows::core::Error>().is_some_and(|e|
                e.code().0 as u32==crate::cycle::ELEMENT_NOT_AVAILABLE)=>return Ok(None),
            _=>{}
        }
    }
    focus_aware_sample(observation,unlimited,"cycle snapshot unavailable")
}

// Classify only transient read failures; structural ambiguity is not transient.
fn reacquire_reason<T>(read:&Result<ReadObservation<T>>)->Option<&'static str>{
    match read{
        Ok(ReadObservation::Unavailable(ReadAbsence::MissingComposer))=>Some("composer temporarily unavailable"),
        Ok(ReadObservation::Unavailable(ReadAbsence::DraftChanged))=>Some("draft changed during read"),
        Err(e) if e.code().0 as u32==crate::cycle::ELEMENT_NOT_AVAILABLE=>Some("HRESULT=0x80040201"),
        _=>None,
    }
}

// Only classified transient observations may consume the remaining read budget.
// A missing budget retains the old one-retry behavior; a finite budget allows
// at most three retries. No control request is reachable from this helper.
fn retry_snapshot_read<T>(
    mut read:impl FnMut()->std::result::Result<Result<ReadObservation<T>>,Box<dyn std::error::Error>>,
    mut pause:impl FnMut(&'static str,u32)->std::result::Result<bool,Box<dyn std::error::Error>>)
    ->std::result::Result<ReadObservation<T>,Box<dyn std::error::Error>>{
    let mut retries=0;
    loop{
        let observation=read()?;
        if let Some(reason)=reacquire_reason(&observation){
            if pause(reason,retries)?{
                retries+=1;
                continue;
            }
        }
        return Ok(observation?);
    }
}

// Retry only a read-only observation, never a control request. The caller
// retains its phase and all input history. The original window, phase
// deadline and strict snapshot validation still apply.
fn snapshot_with_reacquisition(automation:&IUIAutomation,hwnd:windows::Win32::Foundation::HWND,
    identity:(u32,u32),deadline:Option<Instant>)->std::result::Result<Option<Snapshot>,Box<dyn std::error::Error>>{
    let check_window=||check_snapshot_window(window_identity(hwnd)==Some(identity),WindowState::read(hwnd)==WindowState::Foreground);
    let mut retried=false;
    let fresh=retry_snapshot_read(||{
        check_window()?;
        let observation=unsafe{automation.ElementFromHandle(hwnd)}.and_then(|root|snapshot(automation,&root,true));
        check_window()?;
        Ok(observation)
    },|reason,retries|{
        let max_retries=if deadline.is_some(){3}else{1};
        if retries>=max_retries{return Ok(false);}
        let remaining=deadline.map(|d|d.saturating_duration_since(Instant::now()));
        let Some(delay)=crate::cycle::stale_read_delay(crate::cycle::ELEMENT_NOT_AVAILABLE,remaining)else{return Ok(false);};
        println!("UIA snapshot read interrupted: {reason}; reacquiring after {} ms (retry {}); no input.",delay.as_millis(),retries+1);
        thread::sleep(delay);
        check_window()?;
        if crate::cycle::expired(deadline,Instant::now()){
            return Err("UIA snapshot retry exceeded deadline; no further input".into());
        }
        retried=true;
        Ok(true)
    })?;
    if retried&&crate::cycle::expired(deadline,Instant::now()){
        return Err("UIA snapshot retry exceeded deadline; no further input".into());
    }
    let fresh=strict_snapshot(fresh)?;
    if retried&&fresh.is_some(){println!("UIA snapshot read reacquired; readiness checks still required.");}
    Ok(fresh)
}

/// Read-only inspection of visible member picker metadata. A missing bot
/// marker is not evidence that a row represents a human account.
fn inspect_member_metadata(automation:&IUIAutomation,root:&IUIAutomationElement,show_labels:bool)->Result<bool>{
    unsafe{
        let items=find_list_items(automation,root)?;
        let mut count=0usize;
        for i in 0..items.Length()?{
            let e=items.GetElement(i)?;
            if e.CurrentControlType()?!=UIA_ListItemControlTypeId{
                return Ok(false);
            }
            if !optional_read(e.CurrentIsOffscreen())?.is_some_and(|v|!v.as_bool())
                ||!optional_read(e.CurrentIsEnabled())?.is_some_and(|v|v.as_bool()){continue;}
            let Some(pattern)=optional_read(e.GetCurrentPattern(UIA_SelectionItemPatternId)
                .and_then(|p|p.cast::<IUIAutomationSelectionItemPattern>()))? else{continue;};
            let Some(container)=optional_read(pattern.CurrentSelectionContainer())? else{continue;};
            if optional_read(container.CurrentControlType())?!=Some(UIA_ListControlTypeId)
                ||!optional_read(container.CurrentIsOffscreen())?.is_some_and(|v|!v.as_bool())
                ||optional_read(container.GetCurrentPattern(UIA_SelectionPatternId))?.is_none(){continue;}
            let name=container.CurrentName()?.to_string();
            if !matches!(name.as_str(),"Members"|"Участники"){continue;}
            count+=1;
            if count>20{break;}
            let item_type=optional_read(e.CurrentItemType())?.map(|v|v.to_string()).unwrap_or_default();
            let status=optional_read(e.CurrentItemStatus())?.map(|v|v.to_string()).unwrap_or_default();
            let help=optional_read(e.CurrentHelpText())?.map(|v|v.to_string()).unwrap_or_default();
            let selected=pattern.CurrentIsSelected()?.as_bool();
            println!("Member row {count}: selected={selected}, item_type_present={}, item_status_present={}, help_text_present={}",
                !item_type.is_empty(),!status.is_empty(),!help.is_empty());
            if show_labels{
                println!("  name={:?} | item_type={:?} | item_status={:?} | help={:?}",
                    e.CurrentName()?.to_string(),item_type,status,help);
            }
        }
        if count>0{println!("Member metadata inspection finished; no identity or bot status inferred.");}
        Ok(count>0)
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
    for group in &s.argument_lists {
        // Do not print container labels by default: providers can include search text.
        if show_draft {
            println!("argument candidate container: {:?}", group.container);
        }
        println!("non-slash selection items: {} | selected: {}", group.visible_items, group.selected_items);
    }
    for candidate in s.suggestions.iter().filter(|c| c.selected) {
        println!("selected: {:?} | container: {:?}", candidate.name, candidate.container);
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Probe { Focus, Type(Command), Select(Command), Accept(Command), Submit(Command) }

// Preserve the original HRESULT and refusal path; log only failed reads.
// No extra provider calls, retries, or draft/participant contents.
fn control_read<T>(stage:&str,result:Result<T>)->Result<T>{
    result.map_err(|error|{
        eprintln!("UIA control guard read failed: {stage}; HRESULT=0x{:08X}",error.code().0 as u32);
        error
    })
}

fn guarded_composer(automation: &IUIAutomation, hwnd: windows::Win32::Foundation::HWND,
    expected_name: &str) -> Result<Option<IUIAutomationElement>> {
    unsafe {
        if GetForegroundWindow() != hwnd { return Ok(None); }
        let root = control_read("composer.ElementFromHandle",automation.ElementFromHandle(hwnd))?;
        let Some(item) = control_read("composer.find_composer",find_composer(automation,&root))?.into_option() else {return Ok(None);};
        if control_read("composer.CurrentName",item.CurrentName())?.to_string() != expected_name
            || !control_read("composer.CurrentIsEnabled",item.CurrentIsEnabled())?.as_bool() || GetForegroundWindow() != hwnd {
            return Ok(None);
        }
        Ok(Some(item))
    }
}

// Each caller supplies adjacent down/up pairs. If only a down event was
// accepted at the end of a partial batch, attempt its matching release
// once. Never resend the command, Tab or Enter.
fn send_paired_input(events:&[INPUT])->u32{
    let size=std::mem::size_of::<INPUT>() as i32;
    let inserted=unsafe{SendInput(events,size)};
    if let Some(index)=crate::prepare::unpaired_release_index(inserted as usize,events.len()){
        let released=unsafe{SendInput(&events[index..index+1],size)};
        eprintln!("Partial keyboard batch: key release accepted {released}/1; no input retry.");
    }
    inserted
}

// One-shot guarded control request. Return is reachable only from explicit send mode.
// The channel label is a guard, not proof of channel identity or authorization.
// Read-only composer checks shared by the existing controls and final guard.
fn read_control_composer(automation:&IUIAutomation,hwnd:windows::Win32::Foundation::HWND,
    expected_name:&str,expected_draft:&str)
    ->Result<Option<(IUIAutomationElement,IUIAutomationValuePattern,IUIAutomationTextPattern)>>{
    unsafe{
        let Some(item) = control_read("control.composer_guard",guarded_composer(automation, hwnd, expected_name))? else {
            println!("skipped: composer/window guard"); return Ok(None);
        };
        let value = control_read("control.ValuePattern",item.GetCurrentPattern(UIA_ValuePatternId).and_then(|p|p.cast::<IUIAutomationValuePattern>()))?;
        let document = control_read("control.TextPattern",item.GetCurrentPattern(UIA_TextPatternId).and_then(|p|p.cast::<IUIAutomationTextPattern>()))?;
        if control_read("control.CurrentIsReadOnly",value.CurrentIsReadOnly())?.as_bool()
            || control_read("control.CurrentValue",value.CurrentValue())?.to_string() != expected_draft
            || control_read("control.DocumentRange.GetText",document.DocumentRange().and_then(|r|r.GetText(-1)))?.to_string() != expected_draft {
            println!("skipped: draft changed or inconsistent"); return Ok(None);
        }
        Ok(Some((item,value,document)))
    }
}
// All COM references are acquired and discarded within one read attempt.
// No keyboard or provider mutation is reachable from this function.
fn read_submit_guard(automation:&IUIAutomation,hwnd:windows::Win32::Foundation::HWND,
    expected_name:&str,command:Command,expected_draft:&str)->Result<bool>{
    unsafe{
        let Some((item,value,document))=read_control_composer(automation,hwnd,expected_name,expected_draft)? else{return Ok(false);};
        let shape_ok = match command {
            Command::Collect | Command::Stats | Command::Shop => command.draft_observed(expected_draft),
            Command::Throw => expected_draft.strip_prefix("/throw target:@")
                .is_some_and(|t| !t.trim().is_empty() && !t.contains(['\r', '\n'])),
        };
        if !shape_ok || !control_read("submit.CurrentHasKeyboardFocus",item.CurrentHasKeyboardFocus())?.as_bool() { return Ok(false); }
        // Independent re-read immediately before the final key event.
        let root = control_read("submit.ElementFromHandle",automation.ElementFromHandle(hwnd))?;
        let Some(fresh) = control_read("submit.independent_snapshot",snapshot(automation, &root, true))?.into_option() else { return Ok(false); };
        if composer_integrity(&fresh,expected_name).is_err() || fresh.value != expected_draft
            || !fresh.focused || !fresh.suggestions.is_empty() || !fresh.argument_lists.is_empty() {
            return Ok(false);
        }
        for modifier in [VK_CONTROL, VK_MENU, VK_SHIFT, VK_LWIN, VK_RWIN, VK_TAB, VK_RETURN] {
            if GetAsyncKeyState(i32::from(modifier.0)) < 0 { return Ok(false); }
        }
        if control_read("submit.final.CurrentValue",value.CurrentValue())?.to_string() != expected_draft
            || control_read("submit.final.DocumentRange.GetText",document.DocumentRange().and_then(|r|r.GetText(-1)))?.to_string() != expected_draft
            || !control_read("submit.CurrentHasKeyboardFocus",item.CurrentHasKeyboardFocus())?.as_bool()
            || GetForegroundWindow() != hwnd { return Ok(false); }
        Ok(true)
    }
}
fn send_submit_once()->bool{
    let events = [KEYBD_EVENT_FLAGS(0), KEYEVENTF_KEYUP].map(|flags| INPUT {
        r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT {
            wVk: VK_RETURN, wScan: 0, dwFlags: flags, time: 0, dwExtraInfo: 0
        }}
    });
    let inserted = send_paired_input(&events);
    println!("Enter accepted {inserted}/2 input events; server delivery unknown");
    inserted == 2

}
// Only the read closure may be repeated, and only for the known stale HRESULT.
// A guard refusal, unknown provider failure or input failure is never retried.
fn retry_stale_read<T>(mut read:impl FnMut()->Result<T>,mut pause:impl FnMut()->bool)->Result<T>{
    loop{
        match read(){
            Err(e) if e.code().0 as u32==crate::cycle::ELEMENT_NOT_AVAILABLE=>{
                if !pause(){return Err(e);}
            },
            other=>return other,
        }
    }
}
// One common read boundary. The closure must only inspect the provider;
// the caller performs any effect once, outside this helper.
fn read_guard<T>(hwnd:windows::Win32::Foundation::HWND,identity:(u32,u32),deadline:Option<Instant>,
    stage:&str,mut read:impl FnMut()->Result<Option<T>>)
    ->std::result::Result<Option<T>,Box<dyn std::error::Error>>{
    let valid=||input_context_valid(hwnd,identity,deadline);
    if !valid(){return Ok(None);}
    let mut retries=0u32;
    let ready=retry_stale_read(||{
        if !valid(){return Ok(None);}
        control_read(stage,read())
    },||{
        // Retain the single retry if the caller has no explicit phase budget.
        // Otherwise use the existing deadline, not a new unbounded wait.
        if deadline.is_none()&&retries!=0{return false;}
        let remaining=deadline.map(|d|d.saturating_duration_since(Instant::now()));
        let Some(delay)=crate::cycle::stale_read_delay(crate::cycle::ELEMENT_NOT_AVAILABLE,remaining)else{return false;};
        if !valid(){return false;}
        retries+=1;
        println!("UIA read interrupted: {stage}; HRESULT=0x80040201; reacquiring after {} ms (retry {retries}); no input.",delay.as_millis());
        thread::sleep(delay);
        valid()
    })?;
    if !valid(){return Ok(None);}
    Ok(ready)
}
fn input_context_valid(hwnd:windows::Win32::Foundation::HWND,identity:(u32,u32),deadline:Option<Instant>)->bool{
    window_identity(hwnd)==Some(identity)&&WindowState::read(hwnd)==WindowState::Foreground
        &&!crate::cycle::expired(deadline,Instant::now())
}
enum ControlEffect{
    Focus(IUIAutomationElement),
    Select(IUIAutomationSelectionItemPattern),
    Keys(Vec<INPUT>,Probe),
    Submit,
}
impl ControlEffect{
    fn run(self)->Result<bool>{
        match self{
            Self::Focus(item)=>{
                unsafe{control_read("effect.SetFocus",item.SetFocus())?;}
                println!("SetFocus returned success; observe next snapshot");
                Ok(true)
            },
            Self::Select(pattern)=>{
                unsafe{control_read("effect.Select",pattern.Select())?;}
                println!("Select returned success; verify next snapshot");
                Ok(true)
            },
            Self::Keys(events,probe)=>{
                let inserted=send_paired_input(&events);
                if matches!(probe,Probe::Accept(_)){
                    println!("Tab accepted {inserted}/2 input events; verify next snapshot");
                }else{println!("SendInput accepted {inserted}/{} events",events.len());}
                Ok(inserted as usize==events.len())
            },
            Self::Submit=>Ok(send_submit_once()),
        }
    }
}
// This recovery owns no keyboard or provider effect. A refusal is not a
// transient error. Two consecutive independently prepared guards are needed
// after an outage, and the first prepared value is discarded.
enum GuardRecoverySample<T>{Waiting,Refused,Ready(T)}
fn await_guard_recovery<T>(
    mut sample:impl FnMut()->std::result::Result<GuardRecoverySample<T>,Box<dyn std::error::Error>>,
    mut pause:impl FnMut())
    ->std::result::Result<Option<T>,Box<dyn std::error::Error>>{
    let mut gate=crate::cycle::ResumeGate::default();
    loop{
        match sample()?{
            GuardRecoverySample::Waiting=>{gate.sample(false);},
            GuardRecoverySample::Refused=>return Ok(None),
            GuardRecoverySample::Ready(value)=>if gate.sample(true){return Ok(Some(value));},
        }
        pause();
    }
}
fn stale_guard_error(error:&(dyn std::error::Error + 'static))->bool{
    error.downcast_ref::<windows::core::Error>().is_some_and(|e|
        e.code().0 as u32==crate::cycle::ELEMENT_NOT_AVAILABLE)
}
fn checked_control(automation:&IUIAutomation,hwnd:windows::Win32::Foundation::HWND,
    expected_name:&str,probe:Probe,expected_draft:&str,identity:(u32,u32),deadline:Option<Instant>,
    recheck:impl FnMut()->std::result::Result<(),Box<dyn std::error::Error>>)
    ->std::result::Result<bool,Box<dyn std::error::Error>>{
    checked_control_timed(automation,hwnd,expected_name,probe,expected_draft,identity,deadline,false,recheck)
        .map(|(accepted,_)|accepted)
}
fn checked_control_timed(automation:&IUIAutomation,hwnd:windows::Win32::Foundation::HWND,
    expected_name:&str,probe:Probe,expected_draft:&str,identity:(u32,u32),deadline:Option<Instant>,
    authorized_unlimited:bool,mut recheck:impl FnMut()->std::result::Result<(),Box<dyn std::error::Error>>)
    ->std::result::Result<(bool,Option<Instant>),Box<dyn std::error::Error>>{
    let stage=match probe{Probe::Focus=>"focus.prepare",Probe::Type(_)=>"type.prepare",
        Probe::Select(_)=>"select.prepare",Probe::Accept(_)=>"accept.prepare",Probe::Submit(_)=>"submit.prepare"};
    let mut effective_deadline=deadline;
    let initial=read_guard(hwnd,identity,deadline,stage,||
        prepare_control(automation,hwnd,expected_name,probe,expected_draft));
    let prepared=match initial{
        Err(e) if authorized_unlimited&&matches!(probe,Probe::Submit(_))&&stale_guard_error(e.as_ref())=>{
            // The read guard returned before effect.run(). Enter was not
            // invoked. Keep the original draft and window binding; never
            // recover a failed/partial effect or a refused guard.
            println!("Recovery waiting: pre-submit UIA guard unavailable; no Enter issued.");
            effective_deadline=None;
            let mut reader=automation.clone();
            let mut last_refresh=None;
            let prepared=await_guard_recovery(||{
                recheck()?;
                if window_identity(hwnd)!=Some(identity){
                    return Err("bound window identity changed during pre-submit recovery".into());
                }
                if WindowState::read(hwnd)!=WindowState::Foreground{
                    return Ok(GuardRecoverySample::Waiting);
                }
                refresh_read_client(&mut reader,&mut last_refresh);
                let read=prepare_control(&reader,hwnd,expected_name,probe,expected_draft);
                if window_identity(hwnd)!=Some(identity){
                    return Err("bound window identity changed during pre-submit recovery".into());
                }
                match read{
                    Err(e) if e.code().0 as u32==crate::cycle::ELEMENT_NOT_AVAILABLE=>Ok(GuardRecoverySample::Waiting),
                    Err(e)=>Err(e.into()),
                    Ok(_) if WindowState::read(hwnd)!=WindowState::Foreground=>Ok(GuardRecoverySample::Waiting),
                    Ok(Some(effect))=>Ok(GuardRecoverySample::Ready(effect)),
                    Ok(None)=>Ok(GuardRecoverySample::Refused),
                }
            },||thread::sleep(Duration::from_millis(500)))?;
            if prepared.is_some(){
                println!("Recovery settled: pre-submit UIA guard revalidated; no input was sent during recovery.");
            }
            prepared
        },
        other=>other?,
    };
    let Some(effect)=prepared else{return Ok((false,None));};
    recheck()?;
    if !input_context_valid(hwnd,identity,effective_deadline){return Ok((false,None));}
    // Timestamp the actual effect boundary, not the beginning of a
    // potentially long read-only recovery. The effect is invoked once.
    let started=Instant::now();
    Ok((effect.run()?,Some(started)))
}
fn control_probe(automation: &IUIAutomation, hwnd: windows::Win32::Foundation::HWND,
    expected_name: &str, probe: Probe, expected_draft: &str) -> Result<bool> {
    // Standalone diagnostics remain a one-shot control request.
    match prepare_control(automation,hwnd,expected_name,probe,expected_draft)?{
        Some(effect)=>effect.run(),
        None=>Ok(false),
    }
}
// This is the same read-only menu lookup used by the local WPF fixture.
fn read_command_candidate(automation:&IUIAutomation,hwnd:windows::Win32::Foundation::HWND,command:Command)
    ->Result<Option<IUIAutomationSelectionItemPattern>>{
    unsafe{
        let root = automation.ElementFromHandle(hwnd)?;
        let items = find_list_items(automation, &root)?;
        let mut target = None;
        for i in 0..items.Length()? {
            let e = items.GetElement(i)?;
            if e.CurrentControlType()? != UIA_ListItemControlTypeId { return Ok(None); }
            if !optional_read(e.CurrentName())?.is_some_and(|s| command.matches(&s.to_string()))
                || !optional_read(e.CurrentIsOffscreen())?.is_some_and(|b| !b.as_bool())
                || !optional_read(e.CurrentIsEnabled())?.is_some_and(|b| b.as_bool()) { continue; }
            let Some(p) = optional_read(e.GetCurrentPattern(UIA_SelectionItemPatternId)
                .and_then(|p| p.cast::<IUIAutomationSelectionItemPattern>()))? else { continue };
            let Some(c) = optional_read(p.CurrentSelectionContainer())? else { continue };
            if optional_read(c.CurrentControlType())? != Some(UIA_ListControlTypeId)
                || !optional_read(c.CurrentIsOffscreen())?.is_some_and(|b| !b.as_bool())
                || optional_read(c.GetCurrentPattern(UIA_SelectionPatternId))?.is_none() { continue; }
            if target.is_some() { println!("skipped: ambiguous command"); return Ok(None); }
            target = Some(p);
        }
        Ok(target)
    }
}
fn prepare_control(automation: &IUIAutomation, hwnd: windows::Win32::Foundation::HWND,
    expected_name: &str, probe: Probe, expected_draft: &str) -> Result<Option<ControlEffect>> {
    unsafe {
        if let Probe::Submit(command)=probe{
            return Ok(read_submit_guard(automation,hwnd,expected_name,command,expected_draft)?.then_some(ControlEffect::Submit));
        }
        let Some((item,value,_document))=read_control_composer(automation,hwnd,expected_name,expected_draft)? else{return Ok(None);};
        match probe {
            Probe::Focus => {
                if !expected_draft.is_empty() || item.CurrentHasKeyboardFocus()?.as_bool()
                    || !item.CurrentIsKeyboardFocusable()?.as_bool()
                    || GetForegroundWindow() != hwnd {
                    println!("skipped: focus guard"); return Ok(None);
                }
                Ok(Some(ControlEffect::Focus(item)))
            }
            Probe::Type(command) => {
                if !expected_draft.is_empty() || !item.CurrentHasKeyboardFocus()?.as_bool()
                    || GetForegroundWindow() != hwnd {
                    println!("skipped: text guard"); return Ok(None);
                }
                for modifier in [VK_CONTROL, VK_MENU, VK_SHIFT, VK_LWIN, VK_RWIN] {
                    if GetAsyncKeyState(i32::from(modifier.0)) < 0 {
                        println!("skipped: modifier key down"); return Ok(None);
                    }
                }
                let mut events = Vec::new();
                for unit in command.text().encode_utf16() {
                    for flags in [KEYEVENTF_UNICODE, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP] {
                        events.push(INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 {
                            ki: KEYBDINPUT { wVk: VIRTUAL_KEY(0), wScan: unit, dwFlags: flags,
                                time: 0, dwExtraInfo: 0 }
                        }});
                    }
                }
                if GetForegroundWindow() != hwnd || !item.CurrentHasKeyboardFocus()?.as_bool()
                    || !value.CurrentValue()?.to_string().is_empty() {
                    println!("skipped: focus/draft changed"); return Ok(None);
                }
                Ok(Some(ControlEffect::Keys(events,probe)))
            }
            Probe::Submit(_) => unreachable!("submit handled before other controls"),
            Probe::Select(command) | Probe::Accept(command) => {
                if expected_draft != command.text() {
                    println!("skipped: selection draft guard"); return Ok(None);
                }
                let target=control_read("menu.candidate",read_command_candidate(automation,hwnd,command))?;
                let Some(p) = target else { println!("skipped: command not found"); return Ok(None); };
                if GetForegroundWindow() != hwnd || value.CurrentValue()?.to_string() != expected_draft {
                    println!("skipped: draft/window changed"); return Ok(None);
                }
                if matches!(probe, Probe::Select(_)) {
                    if p.CurrentIsSelected()?.as_bool() { return Ok(None); }
                    return Ok(Some(ControlEffect::Select(p)));
                }
                if !p.CurrentIsSelected()?.as_bool() {
                    println!("skipped: expected suggestion not selected"); return Ok(None);
                }
                for modifier in [VK_CONTROL, VK_MENU, VK_SHIFT, VK_LWIN, VK_RWIN, VK_TAB] {
                    if GetAsyncKeyState(i32::from(modifier.0)) < 0 { return Ok(None); }
                }
                if GetForegroundWindow() != hwnd || value.CurrentValue()?.to_string() != expected_draft
                    || !p.CurrentIsSelected()?.as_bool() { return Ok(None); }
                // Tab accepts a highlighted suggestion in the composer. Never send Return.
                let events = [KEYBD_EVENT_FLAGS(0), KEYEVENTF_KEYUP].map(|flags| INPUT {
                    r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT {
                        wVk: VK_TAB, wScan: 0, dwFlags: flags, time: 0, dwExtraInfo: 0
                    }}
                });
                Ok(Some(ControlEffect::Keys(events.to_vec(),probe)))
            }
        }
    }
}

// The bridge remains receive-only. The plan is supplied locally at launch;
// no network frame can enqueue a new action.
struct PlanBridge{
    projection:std::cell::RefCell<Option<crate::plan::ObservationProjection>>,
    queue:std::sync::Arc<crate::bridge::ObservationQueue>,
    stop:std::sync::Arc<std::sync::atomic::AtomicBool>,
    worker:Option<thread::JoinHandle<()>>,
}
impl PlanBridge{
    fn start(unlimited:bool)->Self{
        use std::{io::Write,sync::{Arc,atomic::{AtomicBool,Ordering}}};
        let queue=Arc::new(crate::bridge::ObservationQueue::default());
        let producer=queue.clone();
        let stop=Arc::new(AtomicBool::new(false));let flag=stop.clone();
        let worker=thread::spawn(move||{
            let outcome=crate::bridge::serve(unlimited,||flag.load(Ordering::Acquire),
                |f,stream,reply|if unlimited{
                    producer.publish_recoverable(f,||stream.write_all(reply))
                }else{producer.publish(f,||stream.write_all(reply))});
            producer.finish(outcome.is_err());
            if let Err(e)=outcome{eprintln!("Bridge: {e}");}
        });
        Self{projection:std::cell::RefCell::new(None),queue,stop,worker:Some(worker)}
    }
    fn poll(&self)->std::result::Result<Option<(crate::bridge_protocol::Frame,Instant)>,Box<dyn std::error::Error>>{
        loop{
            let Some((raw,received))=self.queue.poll()? else{return Ok(None);};
            let mut projection=self.projection.borrow_mut();
            let Some(view)=projection.as_mut() else{return Ok(Some((raw,received)));};
            if let Some(frame)=view.observe(raw)?{return Ok(Some((frame,received)));}
            println!("Informational observation #{}: no state change; not a test result.",raw.seq);
        }
    }
}
impl Drop for PlanBridge{
    fn drop(&mut self){
        self.stop.store(true,std::sync::atomic::Ordering::Release);
        if let Some(w)=self.worker.take(){let _=w.join();}
    }
}
/// Test-only selection from one observed picker. A successful Select is
/// not proof of selection; Tab requires a second, independent UIA read.
enum TargetConfirmation { Wait, Selected(String), Accepted(String), NoEligible, Refused }
enum TargetRead{
    Outcome(TargetConfirmation),
    Select(String,IUIAutomationSelectionItemPattern),
    Accept(String,[INPUT;2]),
}
fn confirm_highlighted_target(automation:&IUIAutomation,hwnd:windows::Win32::Foundation::HWND,
    label:&str,draft:&str,own:&str,fixed:Option<&str>,pending:Option<&str>,identity:(u32,u32),deadline:Option<Instant>,
    bridge:&PlanBridge)->std::result::Result<TargetConfirmation,Box<dyn std::error::Error>>{
    let Some(prepared)=read_guard(hwnd,identity,deadline,"target.prepare",||
        prepare_target(automation,hwnd,label,draft,own,fixed,pending).map(Some))? else{return Ok(TargetConfirmation::Refused);};
    if bridge.poll()?.is_some(){return Err("Tracker changed during target guard".into());}
    if !input_context_valid(hwnd,identity,deadline){return Ok(TargetConfirmation::Refused);}
    match prepared{
        TargetRead::Outcome(outcome)=>Ok(outcome),
        TargetRead::Select(name,pattern)=>{
            unsafe{control_read("effect.target.Select",pattern.Select())?;}
            println!("Candidate selection requested; waiting for independent UIA verification.");
            Ok(TargetConfirmation::Selected(name))
        },
        TargetRead::Accept(name,events)=>{
            if send_paired_input(&events)!=2{return Ok(TargetConfirmation::Refused);}
            println!("Unique highlighted test candidate accepted; awaiting exact draft verification.");
            Ok(TargetConfirmation::Accepted(name))
        },
    }
}
fn prepare_target(automation:&IUIAutomation,hwnd:windows::Win32::Foundation::HWND,
    label:&str,draft:&str,own:&str,fixed:Option<&str>,pending:Option<&str>)->Result<TargetRead>{
    use TargetConfirmation::*;
    unsafe{
        let Some(item)=guarded_composer(automation,hwnd,label)? else{return Ok(TargetRead::Outcome(Refused));};
        let value=item.GetCurrentPattern(UIA_ValuePatternId)?.cast::<IUIAutomationValuePattern>()?;
        let document=item.GetCurrentPattern(UIA_TextPatternId)?.cast::<IUIAutomationTextPattern>()?;
        if draft!="/throw target:"||value.CurrentIsReadOnly()?.as_bool()
            ||value.CurrentValue()?.to_string()!=draft||document.DocumentRange()?.GetText(-1)?.to_string()!=draft{
            return Ok(TargetRead::Outcome(Wait));
        }
        let root=automation.ElementFromHandle(hwnd)?;
        let items=find_list_items(automation,&root)?;
        let mut picker:Option<IUIAutomationElement>=None;
        let mut candidates=Vec::new();
        for i in 0..items.Length()?{
            let e=items.GetElement(i)?;
            if e.CurrentControlType()?!=UIA_ListItemControlTypeId{
                return Ok(TargetRead::Outcome(Refused));
            }
            if !optional_read(e.CurrentIsOffscreen())?.is_some_and(|b|!b.as_bool())
                ||!optional_read(e.CurrentIsEnabled())?.is_some_and(|b|b.as_bool()){continue;}
            let Some(name)=optional_read(e.CurrentName())? else{continue;};
            let Some(pattern)=optional_read(e.GetCurrentPattern(UIA_SelectionItemPatternId).and_then(|p|p.cast::<IUIAutomationSelectionItemPattern>()))? else{continue;};
            let Some(container)=optional_read(pattern.CurrentSelectionContainer())? else{continue;};
            if optional_read(container.CurrentControlType())?!=Some(UIA_ListControlTypeId)
                ||!optional_read(container.CurrentIsOffscreen())?.is_some_and(|b|!b.as_bool())
                ||optional_read(container.GetCurrentPattern(UIA_SelectionPatternId))?.is_none(){continue;}
            let name_of_list=container.CurrentName()?.to_string();
            if !matches!(name_of_list.as_str(),"Участники"|"Members"){continue;}
            if let Some(first)=picker.as_ref(){
                if !automation.CompareElements(first,&container)?.as_bool(){return Ok(TargetRead::Outcome(Refused));}
            }else{picker=Some(container);}
            candidates.push((name.to_string(),pattern.CurrentIsSelected()?.as_bool(),pattern));
        }
        if candidates.is_empty(){return Ok(TargetRead::Outcome(Wait));}
        let labels:Vec<_>=candidates.iter().map(|(n,s,_)|(n.as_str(),*s)).collect();
        let wanted=pending.or(fixed);
        let Some(index)=crate::plan::eligible_candidate(&labels,own,wanted)else{
            return Ok(TargetRead::Outcome(if pending.is_some(){Refused}else{NoEligible}));
        };
        let (name,selected,pattern)=&candidates[index];
        if candidates.iter().filter(|(_,s,_)|*s).count()!=1{return Ok(TargetRead::Outcome(Wait));}
        for key in [VK_CONTROL,VK_MENU,VK_SHIFT,VK_LWIN,VK_RWIN,VK_TAB,VK_RETURN]{
            if GetAsyncKeyState(i32::from(key.0))<0{return Ok(TargetRead::Outcome(Wait));}
        }
        if GetForegroundWindow()!=hwnd||value.CurrentValue()?.to_string()!=draft
            ||document.DocumentRange()?.GetText(-1)?.to_string()!=draft{return Ok(TargetRead::Outcome(Refused));}
        if !*selected{
            if pending.is_some(){return Ok(TargetRead::Outcome(Wait));}
            return Ok(TargetRead::Select(name.clone(),pattern.clone()));
        }
        if !pattern.CurrentIsSelected()?.as_bool(){return Ok(TargetRead::Outcome(Refused));}
        let events=[KEYBD_EVENT_FLAGS(0),KEYEVENTF_KEYUP].map(|flags|INPUT{
            r#type:INPUT_KEYBOARD,Anonymous:INPUT_0{ki:KEYBDINPUT{
                wVk:VK_TAB,wScan:0,dwFlags:flags,time:0,dwExtraInfo:0
            }}
        });
        Ok(TargetRead::Accept(name.clone(),events))
    }
}
/// Paste exactly one previously imported template; never synthesize metadata.
fn paste_template(automation:&IUIAutomation,hwnd:windows::Win32::Foundation::HWND,label:&str,
    template:&crate::template::Template,identity:(u32,u32),deadline:Option<Instant>,bridge:&PlanBridge,
    expected_sequence:u32)->std::result::Result<bool,Box<dyn std::error::Error>>{
    let Some(events)=read_guard(hwnd,identity,deadline,"paste.prepare",||
        prepare_paste(automation,hwnd,label,template,expected_sequence))? else{return Ok(false);};
    if bridge.poll()?.is_some(){return Err("Tracker changed during paste guard".into());}
    if !input_context_valid(hwnd,identity,deadline)||crate::clipboard::sequence()!=expected_sequence{return Ok(false);}
    Ok(perform_paste(events))
}
fn prepare_paste(automation:&IUIAutomation,hwnd:windows::Win32::Foundation::HWND,label:&str,
    template:&crate::template::Template,expected_sequence:u32)->Result<Option<[INPUT;4]>>{
    unsafe{
        let Some(item)=control_read("paste.composer_guard",guarded_composer(automation,hwnd,label))? else{
            println!("Paste refused: composer or foreground guard.");return Ok(None);
        };
        // The guarded lookup already proved a unique visible composer.
        // An empty draft does not enumerate slash/argument items in snapshot().
        // Read the same element's patterns directly and retain the final guard.
        let value=control_read("paste.ValuePattern",item.GetCurrentPattern(UIA_ValuePatternId).and_then(|p|p.cast::<IUIAutomationValuePattern>()))?;
        let document=control_read("paste.TextPattern",item.GetCurrentPattern(UIA_TextPatternId).and_then(|p|p.cast::<IUIAutomationTextPattern>()))?;
        if control_read("paste.CurrentIsReadOnly",value.CurrentIsReadOnly())?.as_bool()
            ||!control_read("paste.CurrentHasKeyboardFocus",item.CurrentHasKeyboardFocus())?.as_bool()
            ||!control_read("paste.CurrentValue",value.CurrentValue())?.to_string().is_empty()
            ||!control_read("paste.DocumentRange.GetText",document.DocumentRange().and_then(|r|r.GetText(-1)))?.to_string().is_empty(){
            println!("Paste refused: composer not focused, writable and empty.");return Ok(None);
        }
        let seq=expected_sequence;
        let health=crate::clipboard::observe_bound(template,seq);
        if health!=crate::session_health::ClipboardHealth::Verified{
            println!("Paste refused: clipboard {}; no input.",health.reason());
            return Ok(None);
        }
        for key in [VK_CONTROL,VK_MENU,VK_SHIFT,VK_LWIN,VK_RWIN,VK_TAB,VK_RETURN,VK_V]{
            if GetAsyncKeyState(i32::from(key.0))<0{
                println!("Paste refused: keyboard key held (VK=0x{:02X}).",key.0);return Ok(None);
            }
        }
        if GetForegroundWindow()!=hwnd{println!("Paste refused: foreground changed.");return Ok(None);}
        if !control_read("paste.final.focus",item.CurrentHasKeyboardFocus())?.as_bool(){
            println!("Paste refused: composer focus changed.");return Ok(None);
        }
        if !control_read("paste.final.value",value.CurrentValue())?.to_string().is_empty(){
            println!("Paste refused: composer value no longer empty.");return Ok(None);
        }
        if !control_read("paste.final.document",document.DocumentRange().and_then(|r|r.GetText(-1)))?.to_string().is_empty(){
            println!("Paste refused: document no longer empty.");return Ok(None);
        }
        if control_read("paste.final.name",item.CurrentName())?.to_string()!=label
            ||!control_read("paste.final.enabled",item.CurrentIsEnabled())?.as_bool()
            ||control_read("paste.final.read_only",value.CurrentIsReadOnly())?.as_bool()
            ||!control_read("paste.final.focus",item.CurrentHasKeyboardFocus())?.as_bool()
            ||GetForegroundWindow()!=hwnd{
            println!("Paste refused: composer identity or readiness changed.");return Ok(None);
        }
        if crate::clipboard::sequence()!=seq{println!("Paste refused: clipboard sequence changed.");return Ok(None);}
        let events=[(VK_CONTROL,KEYBD_EVENT_FLAGS(0)),(VK_V,KEYBD_EVENT_FLAGS(0)),(VK_V,KEYEVENTF_KEYUP),(VK_CONTROL,KEYEVENTF_KEYUP)]
            .map(|(key,flags)|INPUT{r#type:INPUT_KEYBOARD,Anonymous:INPUT_0{ki:KEYBDINPUT{wVk:key,wScan:0,dwFlags:flags,time:0,dwExtraInfo:0}}});
        Ok(Some(events))
    }
}
fn perform_paste(events:[INPUT;4])->bool{
    unsafe{
        let inserted=SendInput(&events,std::mem::size_of::<INPUT>() as i32);
        if inserted!=4{
            println!("Paste refused: input batch accepted {inserted}/4; no retry.");
            // Ctrl+V is nested rather than adjacent down/up pairs.
            // Release only keys whose down event was accepted without its up.
            let release=&events[if inserted==2{2}else{3}..4];
            if (1..=3).contains(&inserted){
                let released=SendInput(release,std::mem::size_of::<INPUT>() as i32);
                eprintln!("Partial clipboard key batch: releases {released}/{}; no paste retry.",release.len());
            }
            return false;
        }
        println!("Template pasted; verifying restored draft.");
        true
    }
}
// Keep the original worker and bridge. Never activate a window or clear
// an unknown draft. Consumers verify buffered observations before new input.
// Only read-side recovery is allowed here. Do not activate windows, change
// drafts, send input or alter the original bound window identity.
fn refresh_read_client(automation:&mut IUIAutomation,last:&mut Option<Instant>){
    let now=Instant::now();
    if last.is_some_and(|t|now.saturating_duration_since(t)<Duration::from_secs(5)){return;}
    *last=Some(now);
    let fresh:Result<IUIAutomation>=unsafe{CoCreateInstance(&CUIAutomation,None,CLSCTX_INPROC_SERVER)};
    if let Ok(fresh)=fresh{*automation=fresh;}
}
fn drain_idle_information(bridge:&PlanBridge,baseline:&mut crate::bridge_protocol::Frame)->std::result::Result<(),Box<dyn std::error::Error>>{
    while let Some((frame,_))=bridge.poll()?{
        if !crate::plan::idle_information(*baseline,frame){
            return Err("unexpected state-changing Tracker observation at idle boundary; no input".into());
        }
        *baseline=frame;
        println!("Informational observation #{}: verified unchanged state; not a test result.",frame.seq);
    }
    Ok(())
}
fn await_unlimited_result(automation:&mut IUIAutomation,hwnd:windows::Win32::Foundation::HWND,
    identity:(u32,u32),label:&str,bridge:&PlanBridge,before:crate::bridge_protocol::Frame,
    command:Command,submitted:Instant,accepted:Instant,normal:Duration)
    ->std::result::Result<crate::plan::SettledResult,Box<dyn std::error::Error>>{
    let mut pending=crate::plan::PendingResult::new(before,command,submitted);
    let mut last_reinit=None;
    let mut waiting_reported=false;
    let mut late_reported=false;
    let mut probe_backoff=crate::cycle::CheckpointBackoff::default();
    let mut probe_gate=crate::cycle::ResumeGate::default();
    loop{
        if window_identity(hwnd)!=Some(identity){return Err("bound window identity changed while awaiting result".into());}
        // Retain matching evidence even while the UI provider is unavailable.
        while let Some((frame,received))=bridge.poll()?{
            if pending.observe(frame,received)?{
                println!("Observed response latency: {} ms",received.saturating_duration_since(submitted).as_millis());
            }else{
                println!("Informational observation #{}: not a confirmed test result.",frame.seq);
            }
        }
        if !pending.has_result()&&!pending.has_checkpoint()&&!late_reported&&accepted.elapsed()>=normal{
            println!("Awaiting late Tracker result: no further input; delivery unknown.");
            late_reported=true;
        }
        let mut ready=false;
        if WindowState::read(hwnd)==WindowState::Foreground{
            match snapshot_with_reacquisition(automation,hwnd,identity,None){
                Ok(Some(s))=>ready=result_readiness(&s,label).is_ok(),
                Ok(None)=>{},
                Err(_)=>refresh_read_client(automation,&mut last_reinit),
            }
        }
        if window_identity(hwnd)!=Some(identity){return Err("bound window identity changed while reading result".into());}
        ready&=WindowState::read(hwnd)==WindowState::Foreground;
        if !ready&&!waiting_reported{
            println!("Recovery waiting: original result and same empty composer required; no input.");
            waiting_reported=true;
        }
        if let Some(settled)=pending.sample(ready){
            if let Some((extra,received))=bridge.poll()?{
                pending.observe(extra,received)?;
                // Never return the previous baseline after consuming a new
                // frame. Recheck readiness with the latest observation.
                pending.sample(false);
                continue;
            }
            if window_identity(hwnd)!=Some(identity){return Err("bound window identity changed before result settlement".into());}
            if WindowState::read(hwnd)!=WindowState::Foreground{pending.sample(false);continue;}
            if settled.result!=crate::bridge_protocol::ResultCode::None{
                if probe_backoff.attempted(){println!("Recovery settled: original result verified.");}
                else if late_reported||waiting_reported{println!("Late Tracker result verified; original action settled.");}
            }
            return Ok(settled);
        }
        // A missing response does not imply failure or success. Only
        // read-only probes may be repeated, with backoff and fresh readiness.
        let can_probe=probe_backoff.due(Instant::now(),accepted,
            pending.has_result()||pending.has_checkpoint(),ready);
        if probe_gate.sample(can_probe){
            let mut observed=None;
            drain_recovery_frames(bridge,&mut pending,&mut observed)?;
            if pending.has_result()||pending.has_checkpoint(){probe_gate.sample(false);continue;}
            if !probe_backoff.attempted(){
                println!("Recovery started: original result unverified; gameplay input paused.");
            }
            println!("Recovery probe: guarded read-only /stats; no gameplay retry.");
            let latest=pending.latest();
            match run_setup_query(automation,hwnd,label,bridge,latest,Command::Stats,
                Instant::now()+Duration::from_secs(60),identity,Some(&mut pending)){
                Ok(_)=>{},
                Err(e) if pending.faulted()=>return Err(e),
                Err(e)=>{
                    if e.to_string().contains("timeout"){println!("Recovery probe timed out: no gameplay input.");}
                    println!("Recovery waiting: read-only probe incomplete; {e}; no gameplay input.");
                }
            }
            let delay=probe_backoff.completed(Instant::now());
            if !pending.has_result()&&!pending.has_checkpoint(){
                println!("Recovery probe incomplete: next read-only attempt no sooner than {}s.",delay.as_secs());
            }
            pending.sample(false);
            probe_gate.sample(false);
            continue;
        }
        thread::sleep(Duration::from_millis(500));
    }
}
fn wait_for_focus(automation:&mut IUIAutomation,hwnd:windows::Win32::Foundation::HWND,
    identity:(u32,u32),label:&str,bridge:&PlanBridge,baseline:&mut crate::bridge_protocol::Frame,deadline:Option<Instant>)
    ->std::result::Result<(),Box<dyn std::error::Error>>{
    println!("Focus pause: input suspended; return to the same empty composer.");
    let mut readiness=crate::cycle::ResumeGate::default();
    let mut last_reinit=None;
    let mut last_absence=None;
    let mut stale_reported=false;
    let mut draft_reported=false;
    loop{
        if crate::cycle::expired(deadline,Instant::now()){return Err("test session time limit; no retry".into());}
        if window_identity(hwnd)!=Some(identity){return Err("paused window closed or identity changed".into());}
        if bridge.worker.as_ref().is_some_and(|w|w.is_finished()){
            return Err("diagnostic receiver disconnected while paused".into());
        }
        drain_idle_information(bridge,baseline)?;
        let mut ready=false;
        if WindowState::read(hwnd)==WindowState::Foreground{
            let observation=unsafe{automation.ElementFromHandle(hwnd)}
                .and_then(|root|snapshot(automation,&root,true));
            if window_identity(hwnd)!=Some(identity){return Err("paused window closed or identity changed".into());}
            if WindowState::read(hwnd)!=WindowState::Foreground{
                stale_reported=false;
            }else{
                match observation{
                    Ok(ReadObservation::Observed(s))=>{
                        stale_reported=false;
                        last_absence=None;
                        ready=setup_readiness(&s,label)==SetupReadiness::Ready;
                        if !s.value.is_empty()&&!draft_reported{
                            println!("Focus pause: leave any existing draft unsent; clear it manually.");
                            draft_reported=true;
                        }
                    }
                    Ok(ReadObservation::Unavailable(reason))=>{
                        stale_reported=false;
                        if last_absence!=Some(reason){
                            println!("Focus pause: {}; waiting without input.",reason.reason());
                            last_absence=Some(reason);
                        }
                    }
                    Err(e)=>{
                        if !stale_reported{
                            println!("Focus pause: UIA read unavailable (HRESULT=0x{:08X}); waiting without input.",e.code().0 as u32);
                            stale_reported=true;
                        }
                        refresh_read_client(automation,&mut last_reinit);
                    }
                }
            }
        }else{
            stale_reported=false;
        }
        if readiness.sample(ready){
            println!("Focus resumed: same window and empty composer verified.");
            return Ok(());
        }
        thread::sleep(Duration::from_millis(500));
    }
}
fn run_template_throw(automation:&mut IUIAutomation,hwnd:windows::Win32::Foundation::HWND,label:&str,
    bridge:&PlanBridge,mut baseline:crate::bridge_protocol::Frame,template:&crate::template::Template,
    own:&str,target:&str,deadline:Option<Instant>,automatic:bool,unlimited:bool,identity:(u32,u32))->std::result::Result<(crate::bridge_protocol::Frame,Option<Instant>,crate::bridge_protocol::ResultCode,bool),Box<dyn std::error::Error>>{
    let preparation_started=Instant::now();
    if bridge.poll()?.is_some(){return Err("Tracker changed before paste".into());}
    let clipboard_sequence=crate::clipboard::sequence();
    if !paste_template(automation,hwnd,label,template,identity,
        crate::cycle::read_retry_deadline(deadline,Some(preparation_started+Duration::from_secs(5))),bridge,clipboard_sequence)?{
        return Err("template paste refused; no submission".into());
    }
    let started=Instant::now();
    use crate::template::{draft_readiness,DraftReadiness};
    let mut previous_readiness=None;
    let mut verified:Option<(String,Instant)>=None;
    let mut submitted_at=None;
    let mut input_accepted_at:Option<Instant>=None;
    let mut cleared=false;
    let mut result=None;
    let mut late_reported=false;
    let mut passive_read=crate::cycle::IdleReadGate::default();
    let mut pending=None;
    loop{
        if crate::cycle::expired(deadline,Instant::now()){return Err("test session time limit; no retry".into());}
        if window_identity(hwnd)!=Some(identity)||unsafe{GetForegroundWindow()}!=hwnd{
            return Err("foreground changed during template test; leave draft unsent; no retry".into());
        }
        if automatic&&cleared&&input_accepted_at.is_some(){
            if pending.is_none(){pending=bridge.poll()?;}
            let elapsed=input_accepted_at.expect("checked acceptance").elapsed();
            let boundary=pending.is_some()||result.is_some()||
                crate::cycle::result_boundary_due(elapsed,Duration::from_secs(30),late_reported);
            if !passive_read.due(Instant::now(),boundary){
                thread::sleep(Duration::from_millis(250));
                continue;
            }
        }
        let observation=if let Some(accepted)=input_accepted_at.filter(|_|automatic&&cleared){
            // A queued result still needs a fresh verified composer.
            let boundary=if pending.is_some()||result.is_some(){None}else{
                Some(accepted+crate::cycle::LATE_RESULT_LIMIT)
            };
            snapshot_with_reacquisition(automation,hwnd,identity,crate::cycle::read_retry_deadline(deadline,boundary))
        }else if automatic&&(submitted_at.is_none()||input_accepted_at.is_some()){
            let limit=started+Duration::from_secs(if verified.is_none(){5}else{30});
            snapshot_with_reacquisition(automation,hwnd,identity,crate::cycle::read_retry_deadline(deadline,Some(limit)))
        }else{
            let root=unsafe{automation.ElementFromHandle(hwnd)?};
            strict_snapshot(snapshot(automation,&root,true)?)
        };
        let s=observation?.ok_or("template snapshot unavailable")?;
        if window_identity(hwnd)!=Some(identity)||unsafe{GetForegroundWindow()}!=hwnd{
            return Err("foreground changed during template test; no retry".into());
        }
        match composer_integrity(&s,label){
            Ok(())=>{},
            Err(ComposerFault::Changed)=>return Err("template composer label changed".into()),
            Err(ComposerFault::ReadOnly)=>return Err("template composer read-only".into()),
            Err(ComposerFault::Inconsistent)=>return Err("template composer text inconsistent".into()),
        }
        if !s.focused{return Err("template composer focus lost".into());}
        // Previously observed clearance is not permission to use a changed
        // composer at a result or recovery boundary.
        if cleared{
            result_readiness(&s,label).map_err(|_|"template draft changed after verification; no further input")?;
        }
        let event=match pending.take(){Some(event)=>Some(event),None=>bridge.poll()?};
        if let Some((frame,received))=event{
            if unlimited&&submitted_at.is_none()&&crate::plan::idle_information(baseline,frame){
                baseline=frame;
                println!("Informational observation #{}: verified unchanged state; not a test result.",frame.seq);
                continue;
            }
            let Some((_,verified_at))=verified.as_ref()else{return Err("response before draft verification".into());};
            if received<*verified_at||result.is_some()||automatic&&submitted_at.is_none_or(|t|received<t){return Err("unexpected template response".into());}
            crate::plan::verify_cycle_result(baseline,frame,Command::Throw,automatic).map_err(|e|format!("template throw rejected: {e}"))?;
            if let Some(sent)=submitted_at{println!("Observed response latency: {} ms",received.saturating_duration_since(sent).as_millis());}
            result=Some(frame);
        }
        // A returned, empty composer may settle an already queued result before
        // applying the response timeout; no new input is involved.
        if verified.is_some()&&input_accepted_at.is_some()&&result_readiness(&s,label).is_ok(){
            cleared=true;
            passive_read.verified(Instant::now());
            if let Some(frame)=result{
                if late_reported{println!("Late Tracker result verified; original action settled.");}
                return Ok((frame,input_accepted_at,frame.result,false));
            }
        }
        if automatic&&cleared&&result.is_none()&&input_accepted_at.is_some(){
            let elapsed=input_accepted_at.expect("checked acceptance").elapsed();
            match crate::cycle::result_wait(elapsed,Duration::from_secs(30)){
                crate::cycle::ResultWait::Normal=>{},
                crate::cycle::ResultWait::Late=>{
                    if !late_reported{
                        println!("Awaiting late Tracker result: no further input; delivery unknown.");
                        late_reported=true;
                    }
                },
                crate::cycle::ResultWait::Expired=>return Err("Tracker result timed out; delivery may be unknown; no retry".into()),
            }
        }else if started.elapsed()>Duration::from_secs(30){
            return Err(if verified.is_none(){"template readiness timed out; no retry"}
                else if !cleared{"template draft clearance timed out; delivery may be unknown; no retry"}
                else{"Tracker result timed out; delivery may be unknown; no retry"}.into());
        }
        // Log only structural counts/booleans on readiness transitions.
        // Never print participant names, raw drafts, metadata or pairing keys.
        if verified.is_none(){
            let readiness=draft_readiness(template,&s,own,target);
            let detail=(readiness,s.suggestions.len(),s.argument_lists.len(),
                s.argument_lists.iter().map(|g|g.selected_items).sum::<usize>(),
                s.argument_lists.iter().filter(|g|matches!(g.container.as_str(),"Members"|"Участники")).count(),
                template.matches_display(&s.value,own,target));
            if previous_readiness!=Some(detail){
                println!("Template readiness: {}; target match {}; slash suggestions {}; argument lists {}; selected argument items {}; member-labelled lists {}",
                    readiness.reason(),detail.5,detail.1,detail.2,detail.3,detail.4);
                previous_readiness=Some(detail);
            }
            if readiness!=DraftReadiness::Ready&&started.elapsed()>Duration::from_secs(5){
                return Err(format!("template readiness: {}; leave unsent and clear manually",readiness.reason()).into());
            }
        }
        if s.value.is_empty(){
            if verified.is_some(){
                if automatic&&submitted_at.is_none(){return Err("draft cleared before authorized submission".into());}
                if result_readiness(&s,label).is_ok(){cleared=true;}
            }
            if cleared&&s.suggestions.is_empty()&&s.argument_lists.is_empty(){
                if let Some(frame)=result{
                    if late_reported{println!("Late Tracker result verified; original action settled.");}
                    return Ok((frame,input_accepted_at,frame.result,false));
                }
            }
        }else if verified.is_none(){
            if draft_readiness(template,&s,own,target)==DraftReadiness::Ready{
                if automatic{println!("Restored draft verified; awaiting independent pre-submit read.");}
                else{println!("Restored draft verified: {:?}. Check the visible participant and press Enter yourself.",s.value);}
                verified=Some((s.value.clone(),Instant::now()));
                // No input occurred on this transition. Re-read immediately;
                // all independent pre-submit checks remain mandatory.
                if automatic{continue;}
            }
        }else if cleared||verified.as_ref().is_some_and(|(draft,_)|draft!=&s.value)
            ||!s.suggestions.is_empty()||!s.argument_lists.is_empty(){
            return Err("template draft changed after verification; no further input".into());
        }else if automatic&&submitted_at.is_none(){
            if unlimited{drain_idle_information(bridge,&mut baseline)?;}
            else if bridge.poll()?.is_some(){return Err("Tracker changed before template submission".into());}
            if !template.matches_display(&s.value,own,target){return Err("target guard failed".into());}
            let health=crate::clipboard::observe_bound(template,clipboard_sequence);
            if health!=crate::session_health::ClipboardHealth::Verified{
                return Err(format!("clipboard {} before template submission; no Enter",health.reason()).into());
            }
            let (accepted,actual_start)=checked_control_timed(automation,hwnd,label,Probe::Submit(Command::Throw),&s.value,identity,
                crate::cycle::read_retry_deadline(deadline,Some(started+Duration::from_secs(30))),unlimited,||{
                    if unlimited{drain_idle_information(bridge,&mut baseline)?;}
                    else if bridge.poll()?.is_some(){return Err("Tracker changed during submit guard".into());}
                    if crate::clipboard::sequence()!=clipboard_sequence{return Err("clipboard changed during submit guard; no Enter".into());}
                    Ok(())
                })?;
            if !accepted{return Err("template submission refused or incomplete; no retry".into());}
            let submit_start=actual_start.ok_or("missing template submission boundary")?;
            submitted_at=Some(submit_start);
            let accepted=Instant::now();
            input_accepted_at=Some(accepted);
            report_preparation_timing(preparation_started,submit_start,accepted);
            println!("Template Enter requested once; awaiting matching Tracker result.");
            if unlimited{
                let settled=await_unlimited_result(automation,hwnd,identity,label,bridge,baseline,Command::Throw,
                    submit_start,accepted,Duration::from_secs(30))?;
                return Ok((settled.baseline,Some(accepted),settled.result,settled.checkpoint));
            }
        }
        thread::sleep(Duration::from_millis(250));
    }
}
// Bounded startup query: reuse the existing guarded preparation machine.
// A matching Tracker result and cleared composer are both required.
// Preserve matching late action evidence during a read-only recovery probe.
fn drain_recovery_frames(bridge:&PlanBridge,pending:&mut crate::plan::PendingResult,
    observed:&mut Option<crate::bridge_protocol::Frame>)->std::result::Result<(),Box<dyn std::error::Error>>{
    while let Some((frame,received))=bridge.poll()?{
        if pending.observe(frame,received)?{
            println!("Recovery evidence: original matching observation retained.");
        }
        if pending.has_checkpoint(){*observed=Some(pending.latest());}
    }
    Ok(())
}
fn run_setup_query(automation:&IUIAutomation,hwnd:windows::Win32::Foundation::HWND,label:&str,
    bridge:&PlanBridge,before:crate::bridge_protocol::Frame,command:Command,deadline:Instant,identity:(u32,u32),
    mut recovery:Option<&mut crate::plan::PendingResult>)
    ->std::result::Result<crate::bridge_protocol::Frame,Box<dyn std::error::Error>>{
    if !matches!(command,Command::Stats|Command::Shop)||recovery.is_some()&&command!=Command::Stats{
        return Err("invalid setup query".into());
    }
    println!("Setup query: {}",command.text());
    let mut p=Preparation::with_send_once(command,true);
    let mut phase_start=Instant::now();
    let mut submitted_at=None;
    let mut observed=None;
    let mut passive_read=crate::cycle::IdleReadGate::default();
    loop{
        if Instant::now()>=deadline||phase_start.elapsed()>Duration::from_secs(8){
            return Err(format!("setup query {} timeout in {:?}; no retry",command.text(),p.phase).into());
        }
        if unsafe{GetForegroundWindow()}!=hwnd{return Err("setup query foreground changed".into());}
        if let Some(pending)=recovery.as_deref_mut(){
            drain_recovery_frames(bridge,pending,&mut observed)?;
        }else if let Some((frame,received))=bridge.poll()?{
            let sent=submitted_at.ok_or("Tracker changed before setup query submission")?;
            if received<sent||observed.is_some(){return Err("unexpected setup response; no retry".into());}
            crate::plan::verify_setup(before,frame,command)?;
            observed=Some(frame);
        }
        if p.phase==Phase::Finished&&!passive_read.due(Instant::now(),observed.is_some()){
            thread::sleep(Duration::from_millis(500));
            continue;
        }
        let observation=if (matches!(p.phase,Phase::AwaitClear|Phase::Finished)&&submitted_at.is_some())
            ||p.phase.can_reacquire_before_submit(submitted_at.is_some()){
            let limit=deadline.min(phase_start+Duration::from_secs(8));
            snapshot_with_reacquisition(automation,hwnd,identity,Some(limit))?
        }else{
            let root=unsafe{automation.ElementFromHandle(hwnd)?};
            strict_snapshot(snapshot(automation,&root,true)?)?
        };
        let s=observation.ok_or("setup query snapshot unavailable")?;
        if unsafe{GetForegroundWindow()}!=hwnd{return Err("setup query foreground changed".into());}
        if s.composer_name!=label||s.read_only||s.document.as_ref()!=Some(&s.value){
            return Err("setup query composer changed or inconsistent".into());
        }
        if p.phase==Phase::Initial&&setup_readiness(&s,label)==SetupReadiness::Ready{
            if let Some(pending)=recovery.as_deref(){
                if pending.has_result()||pending.has_checkpoint(){return Ok(pending.latest());}
            }
        }
        if p.phase==Phase::Finished{
            if !s.focused&&s.value.is_empty()&&s.suggestions.is_empty()&&s.argument_lists.is_empty(){return Err("setup query composer focus lost".into());}
            if setup_readiness(&s,label)!=SetupReadiness::Ready{return Err("setup query composer no longer ready".into());}
            passive_read.verified(Instant::now());
            if let Some(frame)=observed{return Ok(frame);}
        }else{
            // Any argument-shaped shop draft is rejected; never select an upgrade.
            if command==Command::Shop&&s.value.starts_with("/upgrade ")&&!command.draft_observed(&s.value){
                return Err("shop draft contains arguments; no purchase input".into());
            }
            let old=p.phase;
            let mut outcome=p.observe(&s,label);
            if let Outcome::Act(action)=outcome{
                if let Some(pending)=recovery.as_deref_mut(){
                    drain_recovery_frames(bridge,pending,&mut observed)?;
                    if action==Action::Type&&(pending.has_result()||pending.has_checkpoint()){
                        return Ok(pending.latest());
                    }
                }else if bridge.poll()?.is_some(){return Err("Tracker changed before setup UI action".into());}
                let probe=match action{Action::Type=>Probe::Type(command),Action::Select=>Probe::Select(command),Action::Accept=>Probe::Accept(command),Action::Submit=>Probe::Submit(command)};
                if action==Action::Submit{submitted_at=Some(Instant::now());}
                let accepted=checked_control(automation,hwnd,label,probe,&s.value,identity,
                    Some(deadline.min(phase_start+Duration::from_secs(8))),||{
                        if let Some(pending)=recovery.as_deref_mut(){
                            drain_recovery_frames(bridge,pending,&mut observed)?;
                            if action==Action::Type&&(pending.has_result()||pending.has_checkpoint()){
                                return Err("Recovery evidence arrived before probe input".into());
                            }
                        }else if bridge.poll()?.is_some(){return Err("Tracker changed during setup guard".into());}
                        Ok(())
                    })?;
                if accepted&&action==Action::Submit{
                    if let Some(pending)=recovery.as_deref_mut(){
                        if !pending.has_checkpoint(){
                            pending.begin_checkpoint_after(submitted_at.ok_or("missing recovery probe submission time")?)?;
                        }
                    }
                }
                outcome=p.action_result(action,accepted);
            }
            if old!=p.phase{phase_start=Instant::now();println!("phase: setup {} {:?}",command.text(),p.phase);}
            if let Outcome::Stop(reason)=outcome{return Err(format!("setup query stopped: {reason}").into());}
            if outcome==Outcome::SubmissionReady{continue;}
        }
        thread::sleep(Duration::from_millis(500));
    }
}
// Only tolerate optional emoji presentation selectors on these exact two
// configured labels. Bind the real observed label and keep subsequent guards exact.
fn known_snowball_label(label:&str)->Option<(&str,u8)>{
    for prefix in ["Написать #","Message #","Write to #"]{
        if let Some(suffix)=label.strip_prefix(prefix){
            let channel=match suffix{
                "⛄-snowball-bot"|"⛄\u{fe0f}-snowball-bot"|"⛄\u{fe0e}-snowball-bot"=>1,
                "☃-snowball-bot-2"|"☃\u{fe0f}-snowball-bot-2"|"☃\u{fe0e}-snowball-bot-2"=>2,
                _=>return None,
            };
            return Some((prefix,channel));
        }
    }
    None
}
fn configured_label_matches(requested:&str,observed:&str)->bool{
    requested==observed||known_snowball_label(requested).is_some_and(|expected|known_snowball_label(observed)==Some(expected))
}
// Keep only native identity and the expected label after input has ended.
// No COM handle, draft contents, scheduler or input history survives here.
struct PassiveWindow{
    hwnd:usize,
    identity:(u32,u32),
    label:String,
}

fn passive_recovery_sample(observation:Result<ReadObservation<Snapshot>>,label:&str)
    ->std::result::Result<bool,Box<dyn std::error::Error>>{
    if reacquire_reason(&observation).is_some(){return Ok(false);}
    let Some(s)=strict_snapshot(observation?)? else{return Ok(false);};
    if s.composer_name!=label{return Err("bound composer changed".into());}
    Ok(s.document.as_ref()==Some(&s.value))
}

// A separate diagnostic lifetime, never a continuation of command input.
// A synchronous provider read may outlast the nominal time budget; it must
// not block the passive observation receiver.
fn watch_suspended_uia(window:PassiveWindow)->std::result::Result<(),Box<dyn std::error::Error>>{
    let started=Instant::now();
    let deadline=started+Duration::from_secs(120);
    let hwnd=windows::Win32::Foundation::HWND(window.hwnd as *mut std::ffi::c_void);
    let _apartment=Apartment::new()?;
    let automation:IUIAutomation=unsafe{CoCreateInstance(&CUIAutomation,None,CLSCTX_INPROC_SERVER)?};
    while Instant::now()<deadline{
        if window_identity(hwnd)!=Some(window.identity){return Err("bound window identity changed".into());}
        if WindowState::read(hwnd)==WindowState::Foreground{
            let observation=unsafe{automation.ElementFromHandle(hwnd)}
                .and_then(|root|snapshot(&automation,&root,true));
            if window_identity(hwnd)!=Some(window.identity){return Err("bound window identity changed".into());}
            if Instant::now()>=deadline{break;}
            if WindowState::read(hwnd)==WindowState::Foreground
                &&passive_recovery_sample(observation,&window.label)?{
                println!("Passive UIA read recovered after {} ms since suspension; input remains suspended; manual restart required.",started.elapsed().as_millis());
                return Ok(());
            }
        }
        thread::sleep(Duration::from_secs(1).min(deadline.saturating_duration_since(Instant::now())));
    }
    println!("Passive UIA observation budget expired; recovery not observed; input remains suspended.");
    Ok(())
}

fn run_plan(commands:Vec<Command>,requested_label:Option<&str>,own:&str,target:&str,gap:u64,confirm_target:bool,dynamic_target:bool,template:Option<&crate::template::Template>,cycle_steps:Option<crate::cycle::Limit>,auto_setup:bool)->std::result::Result<(),Box<dyn std::error::Error>>{
    let unlimited=matches!(cycle_steps,Some(crate::cycle::Limit::Unlimited));
    let bridge=PlanBridge::start(unlimited);
    let mut bound_window=None;
    let result=run_plan_input(&bridge,commands,requested_label,own,target,gap,confirm_target,dynamic_target,template,cycle_steps,auto_setup,&mut bound_window);
    match result{
        Err(error) if unlimited=>{
            // The input function has returned; all UIA handles and draft
            // state have been dropped. There is no route back into input.
            println!("Input suspended: {error}");
            if error.downcast_ref::<windows::core::Error>().is_some_and(|e|
                e.code().0 as u32==crate::cycle::ELEMENT_NOT_AVAILABLE){
                if let Some(window)=bound_window{
                    println!("Passive UIA availability check started (120 s nominal budget); no input.");
                    if let Err(e)=thread::Builder::new().name("passive-uia".into()).spawn(move||{
                        if let Err(e)=watch_suspended_uia(window){
                            println!("Passive UIA observation ended: {e}; input remains suspended.");
                        }
                    }){
                        println!("Passive UIA observation unavailable: {e}; input remains suspended.");
                    }
                }
            }
            // Continue draining the original stream. Frames are already
            // printed by the receiver, so do not print or apply them twice.
            crate::bridge::drain_passive(||bridge.queue.recv_timeout(Duration::from_secs(1)));
            drop(bridge);
            // After a real disconnect, listen for a fresh authenticated
            // stream in passive mode. No queue, plan, clipboard or UIA.
            observe_after_disconnect()
        },
        other=>other,
    }
}
fn observe_after_disconnect()->std::result::Result<(),Box<dyn std::error::Error>>{
    use std::io::Write;
    loop{
        // All previous receiver output is complete before resetting sequence.
        println!("Passive stream reset: waiting for fresh authenticated observations.");
        let result=crate::bridge::serve_passive(||false,|_,stream,reply|{
            if stream.write_all(reply).is_err(){println!("Bridge ACK interrupted; authenticated observation retained.");}
            Ok(())
        });
        match result{
            Ok(())=>println!("Passive stream ended; no input."),
            Err(e)=>println!("Passive receiver unavailable: {e}; no input."),
        }
        thread::sleep(Duration::from_secs(5));
    }
}
fn run_plan_input(bridge:&PlanBridge,commands:Vec<Command>,requested_label:Option<&str>,own:&str,target:&str,gap:u64,confirm_target:bool,dynamic_target:bool,template:Option<&crate::template::Template>,cycle_steps:Option<crate::cycle::Limit>,auto_setup:bool,bound_window:&mut Option<PassiveWindow>)->std::result::Result<(),Box<dyn std::error::Error>>{
    use crate::{plan,bridge_protocol::Kind};
    let unlimited=matches!(cycle_steps,Some(crate::cycle::Limit::Unlimited));
    let total=cycle_steps.map_or(Some(commands.len() as u64),crate::cycle::Limit::total);
    let total_label=total.map(|n|n.to_string()).unwrap_or_else(||"unlimited".to_owned());
    if unlimited{
        println!("LOCAL UNLIMITED TEST CYCLE: no fixed action or time limit. Authorized test environments only; Stop and safety checks remain active.");
    }else{
        println!("LOCAL BOUNDED TEST {}: {total_label} actions maximum. Authorized test environments only.",
            if cycle_steps.is_some(){"CYCLE"}else{"PLAN"});
    }
    if auto_setup{
        println!("Start plugin diagnostic stream, close its panel, then focus the authorized empty composer. Setup queries are read-only.");
    }else{
        println!("Start diagnostic stream, then manually run /stats. If cycle setup requests a shop quote, run /upgrade without arguments before input begins.");
    }
    let mut baseline=if auto_setup{
        let (baseline,_)=bridge.queue.recv_timeout(Duration::from_secs(120))?;
        if baseline.kind!=Kind::Start{return Err("setup requires a fresh bridge start".into());}
        println!("Bridge start observed. Return to the authorized test channel and focus its empty composer.");
        baseline
    }else{
        let setup_deadline=Instant::now()+Duration::from_secs(120);
        let mut started=false;
        let mut awaiting_shop=None;
        let baseline=loop{
            let remaining=setup_deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero(){return Err("setup timed out".into());}
            let (f,_)=bridge.queue.recv_timeout(remaining)?;
            if f.kind==Kind::Start{started=true;continue;}
            if !started||f.kind==Kind::End{return Err("diagnostic session ended or invalid start".into());}
            if plan::fresh_stats(f){
                if cycle_steps.is_none()||f.snapshot.timing.is_some(){break f;}
                awaiting_shop=Some(f);
                println!("Fresh stats received, but shovel effect unknown. Manually run /upgrade (shop, no purchase) now.");
                continue;
            }
            if let Some(stats)=awaiting_shop{
                use crate::bridge_protocol::{Command as WireCommand,ResultCode};
                if f.kind!=Kind::Event||f.command!=WireCommand::Upgrade||f.result!=ResultCode::Shop
                    ||stats.seq.checked_add(1)!=Some(f.seq)||stats.snapshot.inventory!=f.snapshot.inventory
                    ||stats.snapshot.counters!=f.snapshot.counters||f.snapshot.timing.is_none(){
                    return Err("setup stopped: shop quote missing, invalid, or inventory changed; no input".into());
                }
                println!("Validated shop quote received.");
                break f;
            }
        };
        println!("Fresh stats observed. Return to the authorized test channel and focus its empty composer.");
        baseline
    };
    // Preserve the initial user handoff. Do not select or activate windows.
    thread::sleep(Duration::from_secs(5));
    if bridge.poll()?.is_some(){return Err("unexpected Tracker update during setup".into());}
    let _apartment=Apartment::new()?;
    let mut automation:IUIAutomation=unsafe{CoCreateInstance(&CUIAutomation,None,CLSCTX_INPROC_SERVER)?};
    let handoff_deadline=Instant::now()+Duration::from_secs(10);
    // Only observe the foreground; never activate or search other windows.
    // Extra handoff time is allowed only with an explicitly configured label.
    let (hwnd,identity,initial)=loop{
        if bridge.poll()?.is_some(){return Err("Tracker changed during handoff; no input".into());}
        if Instant::now()>=handoff_deadline{return Err("test window handoff timed out; no input".into());}
        let hwnd=unsafe{GetForegroundWindow()};
        let mut title=[0u16;512];let len=unsafe{GetWindowTextW(hwnd,&mut title)};
        if len>0&&String::from_utf16_lossy(&title[..len as usize]).ends_with("Discord"){
            let read_started=Instant::now();
            let identity=window_identity(hwnd).ok_or("handoff window identity unavailable")?;
            let initial=snapshot_with_reacquisition(&automation,hwnd,identity,Some(handoff_deadline))?.ok_or("no unique visible composer")?;
            if unsafe{GetForegroundWindow()}!=hwnd{return Err("foreground changed during setup".into());}
            println!("Setup UIA sample: {} ms",read_started.elapsed().as_millis());
            break (hwnd,identity,initial);
        }
        if requested_label.is_none(){return Err("foreground window is not Discord".into());}
        thread::sleep(Duration::from_millis(250));
    };
    let bound_label=initial.composer_name.clone();
    if bound_label.trim().is_empty()||requested_label.is_some_and(|s|!configured_label_matches(s,&bound_label)){
        return Err("composer label missing or differs from configured channel".into());
    }
    // Readiness wait is limited to the already observed window and label.
    // No action is sent during this wait; existing drafts are left untouched.
    let ready_deadline=Instant::now()+Duration::from_secs(10);
    let mut sample=initial;
    let mut stable=false;
    let mut prompted=false;
    loop{
        if Instant::now()>=ready_deadline{return Err("composer readiness timed out; no input".into());}
        if unsafe{GetForegroundWindow()}!=hwnd{return Err("foreground changed during readiness wait".into());}
        if bridge.poll()?.is_some(){return Err("Tracker changed during readiness wait; no input".into());}
        match setup_readiness(&sample,&bound_label){
            SetupReadiness::Stop=>return Err("composer not safe or changed; no input".into()),
            SetupReadiness::Ready if stable=>break,
            SetupReadiness::Ready=>stable=true,
            SetupReadiness::Wait=>{
                stable=false;
                if !prompted{println!("Waiting for you to focus the same empty composer.");prompted=true;}
            }
        }
        thread::sleep(Duration::from_millis(250));
        if unsafe{GetForegroundWindow()}!=hwnd{return Err("foreground changed during readiness wait".into());}
        sample=snapshot_with_reacquisition(&automation,hwnd,identity,Some(ready_deadline))?.ok_or("composer no longer unique during readiness wait")?;
    }
    let label=bound_label.as_str();
    if window_identity(hwnd)!=Some(identity){return Err("bound window identity changed".into());}
    if bridge.poll()?.is_some(){return Err("Tracker changed after readiness; no input".into());}
    println!("Bound composer: {label}");
    if unlimited{
        *bound_window=Some(PassiveWindow{hwnd:hwnd.0 as usize,identity,label:label.to_owned()});
    }
    // Only the two fixed, argument-free setup queries are possible here.
    // They never count as gameplay steps or accept purchase arguments.
    if auto_setup{
        let query_deadline=Instant::now()+Duration::from_secs(60);
        baseline=run_setup_query(&automation,hwnd,label,bridge,baseline,Command::Stats,query_deadline,identity,None)?;
        println!("Fresh stats observed.");
        if cycle_steps.is_some()&&baseline.snapshot.timing.is_none(){
            baseline=run_setup_query(&automation,hwnd,label,bridge,baseline,Command::Shop,query_deadline,identity,None)?;
            println!("Validated shop quote received.");
        }
    }
    bridge.projection.replace(Some(plan::ObservationProjection::new(baseline)));
    let started=Instant::now();
    let deadline=cycle_steps.map_or(Some(started+Duration::from_secs(180)),|mode|mode.deadline(started));
    let mut scheduler=if cycle_steps.is_some(){
        let (cooldown,batch)=baseline.snapshot.timing.ok_or("cycle requires validated yield and cooldown from the v3 plugin")?;
        println!("Cycle timing: collect cooldown {cooldown}s + 1s margin, collect yield {batch}; full refill only; throw interval {}ms + 0–{}ms from {}, confirmation still required.",crate::cycle::THROW_INTERVAL.as_millis(),crate::cycle::THROW_JITTER_MAX_MS,if unlimited{"local input acceptance (estimate)"}else{"verified result"});
        Some(crate::cycle::Scheduler::new(Instant::now(),cooldown,batch).ok_or("invalid timing")?)
    }else{None};
    let mut index=0u64;
    'cycle: while total.is_none_or(|n|index<n){
        let step=index.checked_add(1).ok_or("step counter exhausted; no further input")?;
        let command=if let Some(scheduler)=scheduler.as_ref(){
            let mut waiting_reported=false;
            let mut idle_read=crate::cycle::IdleReadGate::default();
            loop{
                if crate::cycle::expired(deadline,Instant::now()){return Err("cycle time limit reached; no further input".into());}
                if unlimited&&window_identity(hwnd)!=Some(identity){return Err("bound window identity changed".into());}
                if unsafe{GetForegroundWindow()}!=hwnd{
                    if !unlimited{return Err("cycle stopped: foreground changed".into());}
                    wait_for_focus(&mut automation,hwnd,identity,label,bridge,&mut baseline,deadline)?;
                    idle_read.reset();
                    continue;
                }
                if unlimited{drain_idle_information(bridge,&mut baseline)?;}
                else if bridge.poll()?.is_some(){return Err("cycle stopped: unexpected Tracker update while waiting".into());}
                let (balls,capacity,_)=baseline.snapshot.inventory.ok_or("missing inventory")?;
                let now=Instant::now();
                // Only throttle passive observation; never reuse an old
                // readiness sample at the scheduler boundary.
                if !idle_read.due(now,scheduler.next(now,balls,capacity).is_some()){
                    thread::sleep(Duration::from_millis(250));
                    continue;
                }
                let sample=match idle_sample(snapshot_with_reacquisition(&automation,hwnd,identity,deadline),unlimited){
                    Ok(sample)=>sample,
                    Err(_) if unlimited=>{
                        wait_for_focus(&mut automation,hwnd,identity,label,bridge,&mut baseline,deadline)?;
                        idle_read.reset();
                        continue;
                    }
                    Err(e)=>return Err(e),
                };
                // Diagnostic reason only; the same readiness checks remain mandatory.
                // Recheck the window after sampling: the user may have switched during UIA.
                if unlimited&&(sample.is_none()||unsafe{GetForegroundWindow()}!=hwnd||sample.as_ref().is_some_and(|s|setup_readiness(s,label)!=SetupReadiness::Ready)){
                    // At this boundary no action is in flight. A manual draft
                    // is not ours: suspend input, never clear it, and require
                    // the existing empty-composer resume gate.
                    wait_for_focus(&mut automation,hwnd,identity,label,bridge,&mut baseline,deadline)?;
                    idle_read.reset();
                    continue;
                }
                if unsafe{GetForegroundWindow()}!=hwnd{return Err("cycle stopped: foreground changed".into());}
                let s=sample.ok_or("cycle snapshot unavailable")?;
                if s.composer_name!=label{return Err("cycle stopped: composer label changed".into());}
                if s.read_only{return Err("cycle stopped: composer read-only".into());}
                if !s.value.is_empty(){return Err("cycle stopped: composer contains text".into());}
                if s.document.as_ref()!=Some(&s.value){return Err("cycle stopped: composer text inconsistent".into());}
                if !s.suggestions.is_empty(){return Err("cycle stopped: slash suggestions visible".into());}
                if !s.argument_lists.is_empty(){return Err("cycle stopped: argument list visible".into());}
                if !s.focused{return Err("cycle stopped: composer focus lost".into());}
                if unlimited{drain_idle_information(bridge,&mut baseline)?;}
                else if bridge.poll()?.is_some(){return Err("cycle stopped: unexpected Tracker update while waiting".into());}
                idle_read.verified(Instant::now());
                if let Some(command)=scheduler.next(Instant::now(),balls,capacity){break command;}
                if !waiting_reported{
                    println!("Cycle waiting: inventory {balls}/{capacity}; no eligible action before its cooldown.");
                    waiting_reported=true;
                }
                thread::sleep(Duration::from_millis(250));
            }
        }else{commands[index as usize]};
        if !plan::ready(baseline,command){return Err("plan stopped: inventory precondition failed; no input".into());}
        println!("Plan step {step}/{total_label}: {}",command.text());
        let mut input_accepted_at:Option<Instant>=None;
        let mut settled_result=None;
        let mut refreshed_checkpoint=false;
        if let Some(t)=template.filter(|_|command==Command::Throw){
            let (frame,accepted_at,result,checkpoint)=run_template_throw(&mut automation,hwnd,label,bridge,baseline,t,own,target,deadline,cycle_steps.is_some(),unlimited,identity)?;
            baseline=frame;
            input_accepted_at=accepted_at;
            settled_result=Some(result);
            refreshed_checkpoint=checkpoint;
        }else{
        let preparation_started=Instant::now();
        let mut p=Preparation::with_send_once(command,true);
        let mut phase_start=Instant::now();
        let mut submit_started=None;
        let mut observed=None;
        let mut target_tab_sent=false;
        let mut chosen_target:Option<String>=None;
        let mut no_target_reported=false;
        let mut late_reported=false;
        let mut passive_read=crate::cycle::IdleReadGate::default();
        loop{
            if crate::cycle::expired(deadline,Instant::now()){
                return Err("test session time limit; no retry".into());
            }
            if window_identity(hwnd)!=Some(identity)||unsafe{GetForegroundWindow()}!=hwnd{
                return Err("plan stopped: foreground changed".into());
            }
            if let Some((f,received_at))=bridge.poll()?{
                if unlimited&&submit_started.is_none()&&plan::idle_information(baseline,f){
                    baseline=f;
                    println!("Informational observation #{}: verified unchanged state; not a test result.",f.seq);
                    continue;
                }
                let Some(t)=submit_started else{return Err("plan stopped: Tracker updated before submission".into());};
                if received_at<t||observed.is_some(){return Err("plan stopped: unexpected or multiple responses".into());}
                plan::verify_cycle_result(baseline,f,command,scheduler.is_some()).map_err(|e|format!("plan stopped: {e}; no retry"))?;
                println!("Observed response latency: {} ms",received_at.saturating_duration_since(t).as_millis());
                observed=Some(f);
            }
            if p.phase==Phase::Finished{
                let timeout_due=if let Some(accepted)=input_accepted_at.filter(|_|scheduler.is_some()){
                    crate::cycle::result_boundary_due(accepted.elapsed(),Duration::from_secs(8),late_reported)
                }else{phase_start.elapsed()>Duration::from_secs(8)};
                if !passive_read.due(Instant::now(),observed.is_some()||timeout_due){
                    thread::sleep(Duration::from_millis(500));
                    continue;
                }
            }
            let observation=if let Some(accepted)=input_accepted_at.filter(|_|p.phase==Phase::Finished){
                let boundary=if observed.is_some(){None}
                    else if scheduler.is_some(){
                        Some(accepted+crate::cycle::LATE_RESULT_LIMIT)
                    }else{Some(phase_start+Duration::from_secs(8))};
                snapshot_with_reacquisition(&automation,hwnd,identity,crate::cycle::read_retry_deadline(deadline,boundary))
            }else if (p.phase==Phase::AwaitClear&&input_accepted_at.is_some())||p.phase.can_reacquire_before_submit(submit_started.is_some()||input_accepted_at.is_some()){
                let boundary=Some(phase_start+Duration::from_secs(if p.phase==Phase::AwaitManualTarget{30}else{8}));
                snapshot_with_reacquisition(&automation,hwnd,identity,crate::cycle::read_retry_deadline(deadline,boundary))
            }else{
                let root=unsafe{automation.ElementFromHandle(hwnd)?};
                strict_snapshot(snapshot(&automation,&root,true)?)
            };
            let s=observation?.ok_or("plan stopped: UI snapshot unavailable")?;
            if window_identity(hwnd)!=Some(identity)||unsafe{GetForegroundWindow()}!=hwnd{
                return Err("plan stopped: foreground changed during read".into());
            }
            if composer_integrity(&s,label).is_err(){return Err("plan stopped: composer changed or inconsistent".into());}
            // Validate current readiness before any result timeout can
            // transfer control to recovery. A Finished phase is historical.
            if p.phase==Phase::Finished{
                result_readiness(&s,label).map_err(|reason|format!("plan stopped: {reason}"))?;
            }
            if !(p.phase==Phase::Finished&&observed.is_some()){
            if scheduler.is_some()&&p.phase==Phase::Finished&&observed.is_none()&&input_accepted_at.is_some(){
                let elapsed=input_accepted_at.expect("checked acceptance").elapsed();
                match crate::cycle::result_wait(elapsed,Duration::from_secs(8)){
                    crate::cycle::ResultWait::Normal=>{},
                    crate::cycle::ResultWait::Late=>{
                        if !late_reported{
                            println!("Awaiting late Tracker result: no further input; delivery unknown.");
                            late_reported=true;
                        }
                    },
                    crate::cycle::ResultWait::Expired=>return Err("Tracker result timed out; delivery may be unknown; no retry".into()),
                }
            }else if phase_start.elapsed()>Duration::from_secs(if p.phase==Phase::AwaitManualTarget{30}else{8}){
                return Err(format!("plan stopped: timeout in {:?}; result may be unknown; no retry",p.phase).into());
            }
            }
            if p.phase==Phase::Finished{
                passive_read.verified(Instant::now());
                if let Some(f)=observed{
                    if late_reported{println!("Late Tracker result verified; original action settled.");}
                    baseline=f;break;
                }
            }else{
                if confirm_target&&p.phase==Phase::AwaitManualTarget&&!target_tab_sent
                    &&s.value=="/throw target:"&&s.suggestions.is_empty(){
                    if bridge.poll()?.is_some(){return Err("Tracker changed before target confirmation".into());}
                    let fixed=if dynamic_target{None}else{Some(target)};
                    match confirm_highlighted_target(&automation,hwnd,label,&s.value,own,fixed,chosen_target.as_deref(),identity,
                        crate::cycle::read_retry_deadline(deadline,Some(phase_start+Duration::from_secs(30))),bridge)?{
                        TargetConfirmation::Selected(name)=>{chosen_target=Some(name);thread::sleep(Duration::from_millis(500));continue;},
                        TargetConfirmation::Accepted(name)=>{chosen_target=Some(name);target_tab_sent=true;thread::sleep(Duration::from_millis(500));continue;},
                        TargetConfirmation::NoEligible=>{
                            if !no_target_reported{println!("No unique eligible non-self test candidate visible. Waiting for the picker to change; no Enter.");no_target_reported=true;}
                        },
                        TargetConfirmation::Refused=>return Err("target confirmation refused or incomplete; no retry".into()),
                        TargetConfirmation::Wait=>{},
                    }
                }
                let old=p.phase;
                let mut outcome=p.observe(&s,label);
                if let Outcome::Act(action)=outcome{
                    if action==Action::Submit&&command==Command::Throw{
                        let expected=if dynamic_target{
                            if !target_tab_sent{return Err("dynamic target was not independently confirmed; no submission".into());}
                            chosen_target.as_deref().ok_or("missing selected candidate")?
                        }else{target};
                        if !plan::target_matches(&s.value,own,expected){
                            return Err("plan stopped: final target label differs or equals self; no submission".into());
                        }
                    }
                    if unlimited{drain_idle_information(bridge,&mut baseline)?;}
                    else if bridge.poll()?.is_some(){return Err("plan stopped: Tracker changed before UI action".into());}
                    let probe=match action{Action::Type=>Probe::Type(command),Action::Select=>Probe::Select(command),Action::Accept=>Probe::Accept(command),Action::Submit=>Probe::Submit(command)};
                    let (accepted,actual_start)=checked_control_timed(&automation,hwnd,label,probe,&s.value,identity,
                        crate::cycle::read_retry_deadline(deadline,Some(phase_start+Duration::from_secs(if p.phase==Phase::AwaitManualTarget{30}else{8}))),unlimited,||{
                            if unlimited{drain_idle_information(bridge,&mut baseline)?;}
                            else if bridge.poll()?.is_some(){return Err("Tracker changed during control guard".into());}
                            Ok(())
                        })?;
                    if action==Action::Submit{submit_started=actual_start;}
                    if action==Action::Submit&&accepted{
                        let accepted_at=Instant::now();
                        input_accepted_at=Some(accepted_at);
                        if let Some(submit_start)=submit_started{
                            report_preparation_timing(preparation_started,submit_start,accepted_at);
                        }
                    }
                    outcome=p.action_result(action,accepted);
                }
                if old!=p.phase{phase_start=Instant::now();println!("phase: {:?} -> {:?}",old,p.phase);}
                match outcome{
                    Outcome::TargetRequired=>println!("{}",if dynamic_target{
                        "Inspecting live member picker for an unambiguous non-self test participant; no fixed nickname required."
                    }else if confirm_target{
                        "Waiting for the configured highlighted target. If exact UIA name cannot be verified, select it manually with Tab. Do not press Enter."
                    }else{"Choose the configured consenting test participant manually with Tab. Do not press Enter."}),
                    Outcome::Stop(reason)=>return Err(format!("plan stopped: {reason}").into()),
                    // SubmissionReady changes only local state; the next
                    // iteration still independently reads and verifies the draft.
                    Outcome::SubmissionReady=>continue,
                    Outcome::SubmitRequested=>println!("Enter requested once; awaiting matching Tracker observation."),
                    _=>{}
                }
                if unlimited{
                    if let (Some(accepted),Some(sent))=(input_accepted_at,submit_started){
                        let settled=await_unlimited_result(&mut automation,hwnd,identity,label,bridge,baseline,command,
                            sent,accepted,Duration::from_secs(8))?;
                        baseline=settled.baseline;
                        settled_result=Some(settled.result);
                        refreshed_checkpoint=settled.checkpoint;
                        break;
                    }
                }
            }
            // Match the template preparation polling interval in the unlimited
            // authorized test cycle. Keep post-submit and other paths unchanged.
            let poll_ms=if unlimited&&command==Command::Collect
                &&p.phase.can_reacquire_before_submit(submit_started.is_some()||input_accepted_at.is_some()){
                250
            }else{500};
            thread::sleep(Duration::from_millis(poll_ms));
        }
        }
        let confirmed_result=settled_result.unwrap_or(baseline.result);
        if refreshed_checkpoint{
            // The refreshed inventory is authoritative; the original
            // operation may still be unverified. Rebuild timers rather
            // than guessing an outcome or replaying the action.
            let (cooldown,batch)=baseline.snapshot.timing.ok_or("recovery checkpoint timing unavailable")?;
            scheduler=Some(crate::cycle::Scheduler::new(Instant::now(),cooldown,batch).ok_or("recovery checkpoint timing invalid")?);
            if confirmed_result==crate::bridge_protocol::ResultCode::None{
                println!("Recovery resynchronized: fresh stats verified; original result remains unverified.");
                continue 'cycle;
            }
        }
        if confirmed_result==crate::bridge_protocol::ResultCode::None{
            return Err("unverified result without authoritative checkpoint; no input".into());
        }
        if confirmed_result==crate::bridge_protocol::ResultCode::Cooldown{
            let s=scheduler.as_mut().ok_or("server cooldown; fixed test plan stopped")?;
            input_accepted_at.ok_or("cooldown missing local acceptance time")?;
            // No confirmed step and no replay of the previous input. Wait
            // one full command cooldown from the verified refusal, plus margin.
            let delay=s.cooldown_refused(command,Instant::now());
            println!("Server cooldown confirmed: {} deferred for {} ms; no successful step counted.",command.text(),delay.as_millis());
            continue 'cycle;
        }
        if let Some(s)=scheduler.as_mut(){
            let accepted_at=input_accepted_at.ok_or("confirmed cycle action missing local acceptance time")?;
            let confirmed_at=Instant::now();
            if unlimited&&command==Command::Throw&&!refreshed_checkpoint{
                s.completed_throw_from_acceptance(accepted_at,confirmed_at);
                println!("Next throw wait: {} ms (remaining after verified result; local acceptance estimate).",s.next_throw_at().saturating_duration_since(confirmed_at).as_millis());
            }else{
                s.completed(command,confirmed_at);
                if command==Command::Throw{
                    println!("Next throw interval: {} ms (from verified result).",s.next_throw_at().saturating_duration_since(confirmed_at).as_millis());
                }
            }
        }
        println!("Step {step}/{total_label}: matching Tracker event observed ({})",confirmed_result.wire());
        index=step;
        // Scheduled cycles already wait for command eligibility and a
        // fresh empty composer at the top of the loop. Do not run a second
        // independent post-result wait. Explicit fixed plans keep their gap.
        if scheduler.is_none()&&total.is_none_or(|n|index<n){
            println!("Waiting {gap}s before the next action.");
            let next=Instant::now()+Duration::from_secs(gap);
            while Instant::now()<next{
                if crate::cycle::expired(deadline,Instant::now()){return Err("plan stopped: time limit during gap".into());}
                if unlimited&&unsafe{GetForegroundWindow()}!=hwnd{
                    wait_for_focus(&mut automation,hwnd,identity,label,bridge,&mut baseline,deadline)?;
                    continue 'cycle;
                }
                if unsafe{GetForegroundWindow()}!=hwnd{return Err("plan stopped: foreground changed during gap".into());}
                if bridge.poll()?.is_some(){return Err("plan stopped: unexpected Tracker update during gap".into());}
                let sample=focus_aware_sample(snapshot_with_reacquisition(&automation,hwnd,identity,deadline),unlimited,"plan stopped: UI snapshot unavailable")?;
                if unlimited&&(sample.is_none()||unsafe{GetForegroundWindow()}!=hwnd||sample.as_ref().is_some_and(|s|!s.focused||s.composer_name!=label)){
                    wait_for_focus(&mut automation,hwnd,identity,label,bridge,&mut baseline,deadline)?;
                    continue 'cycle;
                }
                if unsafe{GetForegroundWindow()}!=hwnd{return Err("plan stopped: foreground changed during gap".into());}
                let s=sample.ok_or("plan stopped: UI snapshot unavailable")?;
                if s.composer_name!=label||s.read_only||!s.value.is_empty()||s.document.as_ref()!=Some(&s.value)||!s.suggestions.is_empty()||!s.argument_lists.is_empty(){
                    return Err("plan stopped: composer no longer ready during gap".into());
                }
                if !s.focused{return Err("plan stopped: composer focus lost during gap".into());}
                if bridge.poll()?.is_some(){return Err("plan stopped: unexpected Tracker update during gap".into());}
                thread::sleep(Duration::from_millis(500));
            }
        }
    }
    let total=total.ok_or("unlimited cycle ended unexpectedly")?;
    println!("{} finished: all {total} steps matched observed outcomes. No further input. Correlation is observational, not interaction-ID proof.",
        if cycle_steps.is_some(){"Cycle"}else{"Plan"});
    Ok(())
}
// Timing only: no extra provider reads, waits or control requests.
fn report_preparation_timing(started:Instant,submit_start:Instant,accepted:Instant){
    println!("Preparation timing: before submit guard {} ms; submit guard + local input {} ms.",
        submit_start.saturating_duration_since(started).as_millis(),
        accepted.saturating_duration_since(submit_start).as_millis());
}

// Standalone read-only diagnostic: never reaches the preparation or submission code.
#[derive(Debug,PartialEq,Eq)]
struct BackgroundOptions{label:String,seconds:u64}
fn background_options(mut args:impl Iterator<Item=String>)->std::result::Result<BackgroundOptions,&'static str>{
    let mut label=None;
    let mut seconds=None;
    while let Some(arg)=args.next(){
        match arg.as_str(){
            "--test-composer" if label.is_none()=>{
                let value=args.next().ok_or("missing composer label")?;
                if value.trim().is_empty()||value.chars().count()>256||value.chars().any(char::is_control){
                    return Err("invalid composer label");
                }
                label=Some(value);
            }
            "--seconds" if seconds.is_none()=>{
                let value=args.next().ok_or("missing duration")?.parse::<u64>().map_err(|_|"invalid duration")?;
                if !(10..=120).contains(&value){return Err("duration must be 10..=120 seconds");}
                seconds=Some(value);
            }
            _=>return Err("background inspection accepts only --test-composer LABEL and --seconds 10..120"),
        }
    }
    Ok(BackgroundOptions{label:label.ok_or("exact --test-composer required")?,seconds:seconds.unwrap_or(30)})
}
fn window_identity(hwnd:windows::Win32::Foundation::HWND)->Option<(u32,u32)>{
    unsafe{
        if !IsWindow(hwnd).as_bool(){return None;}
        let mut pid=0u32;
        let tid=GetWindowThreadProcessId(hwnd,Some(&mut pid));
        (tid!=0&&pid!=0).then_some((tid,pid))
    }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum WindowState{Foreground=0,Background=1,Minimized=2}
impl WindowState{
    fn read(hwnd:windows::Win32::Foundation::HWND)->Self{
        unsafe{
            if IsIconic(hwnd).as_bool(){Self::Minimized}
            else if GetForegroundWindow()==hwnd{Self::Foreground}
            else{Self::Background}
        }
    }
    fn label(self)->&'static str{match self{Self::Foreground=>"foreground",Self::Background=>"background",Self::Minimized=>"minimized"}}
}
#[derive(Default)]
struct ReadCounts{samples:u64,available:u64,agreed:u64,focused:u64,empty:u64,errors:u64,read_times:Vec<Duration>}
// Nearest rank on a sorted, nonempty sample. The caller sorts once at the end.
fn percentile_ms(sorted:&[Duration],percent:usize)->Option<u128>{
    if sorted.is_empty()||!(1..=100).contains(&percent){return None;}
    let rank=(sorted.len()*percent).div_ceil(100);
    Some(sorted[rank-1].as_millis())
}
fn inspect_background(options:BackgroundOptions)->std::result::Result<(),Box<dyn std::error::Error>>{
    let _apartment=Apartment::new()?;
    let automation:IUIAutomation=unsafe{CoCreateInstance(&CUIAutomation,None,CLSCTX_INPROC_SERVER)?};
    println!("READ-ONLY background inspection. Open the configured empty test composer in 5 seconds.");
    thread::sleep(Duration::from_secs(5));
    let hwnd=unsafe{GetForegroundWindow()};
    let identity=window_identity(hwnd).ok_or("foreground window unavailable")?;
    let mut title=[0u16;512];let len=unsafe{GetWindowTextW(hwnd,&mut title)};
    if len<=0||!String::from_utf16_lossy(&title[..len as usize]).ends_with("Discord"){
        return Err("initial foreground window title does not end with Discord".into());
    }
    let root=unsafe{automation.ElementFromHandle(hwnd)?};
    let initial=strict_snapshot(snapshot(&automation,&root,false)?)?.ok_or("initial composer unavailable")?;
    if window_identity(hwnd)!=Some(identity)||WindowState::read(hwnd)!=WindowState::Foreground
        ||initial.composer_name!=options.label||!initial.value.is_empty()||initial.document.as_ref()!=Some(&initial.value){
        return Err("initial composer does not match the configured empty test composer".into());
    }
    println!("Bound initial window. Switch to another app, minimize Discord, then restore it manually. No input or activation is performed.");
    let deadline=Instant::now()+Duration::from_secs(options.seconds);
    let mut counts:[ReadCounts;3]=std::array::from_fn(|_|ReadCounts::default());
    let mut changed=0u64;
    let mut last=None;
    let mut reason="duration elapsed";
    while Instant::now()<deadline{
        if window_identity(hwnd)!=Some(identity){reason="window closed or changed identity";break;}
        let started=Instant::now();
        let state=WindowState::read(hwnd);
        let observation=unsafe{automation.ElementFromHandle(hwnd)}.and_then(|root|snapshot(&automation,&root,false));
        let read_elapsed=started.elapsed();
        if window_identity(hwnd)!=Some(identity){reason="window closed or changed identity";break;}
        if WindowState::read(hwnd)!=state{
            changed+=1;
        }else{
            let c=&mut counts[state as usize];
            c.samples+=1;
            c.read_times.push(read_elapsed);
            let (available,agreed,focused,empty,error)=match observation{
                Ok(ReadObservation::Observed(s))=>{
                    if s.composer_name!=options.label{reason="configured composer changed";break;}
                    c.available+=1;
                    let agreed=s.document.as_ref()==Some(&s.value);
                    let empty=s.value.is_empty();
                    c.agreed+=u64::from(agreed);
                    c.focused+=u64::from(s.focused);
                    c.empty+=u64::from(empty);
                    (true,agreed,s.focused,empty,false)
                },
                Ok(ReadObservation::Unavailable(_))=>(false,false,false,false,false),
                Err(_)=>{c.errors+=1;(false,false,false,false,true)}
            };
            let current=(state,available,agreed,focused,empty,error);
            if last!=Some(current){
                println!("Window: {} | composer available: {available} | text agrees: {agreed} | composer focused: {focused} | empty: {empty} | read error: {error}",state.label());
                last=Some(current);
            }
        }
        thread::sleep(Duration::from_millis(500).saturating_sub(started.elapsed()));
    }
    for state in [WindowState::Foreground,WindowState::Background,WindowState::Minimized]{
        let c=&mut counts[state as usize];
        println!("Summary {}: samples={} available={} agreed={} focused={} empty={} errors={}",state.label(),c.samples,c.available,c.agreed,c.focused,c.empty,c.errors);
        c.read_times.sort_unstable();
        if let (Some(p50),Some(p95),Some(max))=(percentile_ms(&c.read_times,50),percentile_ms(&c.read_times,95),percentile_ms(&c.read_times,100)){
            println!("UIA latency {}: p50={p50}ms p95={p95}ms max={max}ms (all stable-state reads, including errors).",state.label());
        }
    }
    println!("Transition samples discarded: {changed}. Finished: {reason}. No commands or input sent.");
    Ok(())
}
#[cfg(test)]
mod background_tests{
    use super::*;
    fn parse(args:&[&str])->std::result::Result<BackgroundOptions,&'static str>{
        background_options(args.iter().map(|s|s.to_string()))
    }
    #[test]fn read_latency_uses_nearest_rank(){
        let samples:Vec<_>=(1..=20).map(Duration::from_millis).collect();
        assert_eq!(percentile_ms(&samples,50),Some(10));
        assert_eq!(percentile_ms(&samples,95),Some(19));
        assert_eq!(percentile_ms(&samples,100),Some(20));
        assert_eq!(percentile_ms(&samples[..1],95),Some(1));
        assert_eq!(percentile_ms(&[],95),None);
        assert_eq!(percentile_ms(&samples,0),None);
    }
    #[test]fn background_inspection_is_standalone(){
        assert_eq!(parse(&["--test-composer","fixture"]).unwrap(),BackgroundOptions{label:"fixture".into(),seconds:30});
        assert_eq!(parse(&["--seconds","60","--test-composer","fixture"]).unwrap().seconds,60);
        for flag in ["--allow-submit","--send-once","--prepare","--run-plan","--cycle-unlimited","--focus-test","--show-draft"]{
            assert!(parse(&["--test-composer","fixture",flag]).is_err());
        }
        assert!(parse(&[]).is_err());
        assert!(parse(&["--test-composer"," "]).is_err());
        assert!(parse(&["--test-composer","fixture","--seconds","121"]).is_err());
        assert!(parse(&["--test-composer","fixture","--test-composer","other"]).is_err());
    }
}
pub fn run() -> std::result::Result<(), Box<dyn std::error::Error>> {
    if std::env::args().nth(1).as_deref()==Some("--inspect-background"){
        return inspect_background(background_options(std::env::args().skip(2))?);
    }
    let mut args = std::env::args().skip(1);
    let mut seconds = 30u64;
    let mut show_draft = false;
    let mut focus_test = false;
    let mut send_once = false;
    let mut prepare: Option<Command> = None;
    let mut test_composer: Option<String> = None;
    let mut inspect_arguments = false;
    let mut inspect_members = false;
    let mut interval_ms = 500u64;
    let mut plan_commands=None;
    let mut allow_submit=false;
    let mut capture_composer=false;
    let mut confirm_target=false;
    let mut dynamic_target=false;
    let mut use_template=false;
    let mut cycle_steps=None;
    let mut auto_setup=false;
    let mut own=String::new();let mut target=String::new();let mut gap=5u64;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--seconds" => {
                seconds = args.next().ok_or("missing duration")?.parse()?;
                if !(1..=120).contains(&seconds) {
                    return Err("duration must be 1..=120 seconds".into());
                }
            }
            "--run-plan" => {
                if plan_commands.is_some(){return Err("only one plan".into());}
                plan_commands=Some(crate::plan::parse(&args.next().ok_or("missing plan")?)?);
            }
            "--allow-submit" => allow_submit=true,
            "--auto-setup" => auto_setup=true,
            "--capture-composer" => capture_composer=true,
            "--confirm-target" => confirm_target=true,
            "--dynamic-test-target" => dynamic_target=true,
            "--clipboard-template" => use_template=true,
            "--cycle-steps" => {
                let n:usize=args.next().ok_or("missing cycle step limit")?.parse()?;
                if !(1..=crate::cycle::MAX_STEPS).contains(&n)||cycle_steps.is_some(){return Err(format!("cycle steps must be 1..={}",crate::cycle::MAX_STEPS).into());}
                cycle_steps=Some(crate::cycle::Limit::Bounded(n));
            },
            "--cycle-unlimited" => {
                if cycle_steps.is_some(){return Err("choose only one cycle mode".into());}
                cycle_steps=Some(crate::cycle::Limit::Unlimited);
            },
            "--self-display" => own=args.next().ok_or("missing own display label")?,
            "--target-display" => target=args.next().ok_or("missing target display label")?,
            "--gap-seconds" => {gap=args.next().ok_or("missing gap")?.parse()?;if !(1..=60).contains(&gap){return Err("gap must be 1..=60 seconds".into());}}
            "--show-draft" => show_draft = true,
            "--send-once" => send_once = true,
            "--inspect-arguments" => inspect_arguments = true,
            "--inspect-member-metadata" => {inspect_members=true;inspect_arguments=true;},
            "--test-composer" => test_composer = Some(args.next().ok_or("missing composer label")?),
            "--focus-test" => focus_test = true,
            "--prepare" => {
                let name = args.next().ok_or("missing command")?;
                if prepare.is_some() { return Err("only one command per run".into()); }
                prepare = Some(Command::parse(&name).ok_or("expected throw or collect")?);
            }
            "--interval-ms" => {
                interval_ms = args.next().ok_or("missing interval")?.parse()?;
                if !(250..=2000).contains(&interval_ms) {
                    return Err("interval must be 250..=2000 ms".into());
                }
            }
            "--help" | "-h" => {
                println!("snowball-companion [--seconds 1..120] [--show-draft] [--interval-ms 250..2000] [--inspect-arguments] [--inspect-member-metadata] [--focus-test|--prepare throw|collect --test-composer LABEL] [--send-once]");
                println!("Read-only background inspection: --inspect-background --test-composer LABEL [--seconds 10..120]");
                println!("Explicit test plan: --run-plan collect,throw --allow-submit (--capture-composer | --test-composer LABEL) --self-display OWN --target-display TARGET [--confirm-target | --clipboard-template] [--gap-seconds 1..60] [--cycle-steps 1..64 | --cycle-unlimited] [--auto-setup (requires exact test composer label)]");
                return Ok(());
            }
            _ => return Err(format!("unknown argument: {arg}").into()),
        }
    }
    if inspect_members&&(plan_commands.is_some()||prepare.is_some()||focus_test||send_once){return Err("member metadata inspection is read-only and cannot be combined with input modes".into());}
    if let Some(commands)=plan_commands{
        if !allow_submit||send_once||prepare.is_some()||focus_test{return Err("plan requires --allow-submit and cannot be combined with preparation modes".into());}
        let label=test_composer.as_deref().filter(|s|!s.trim().is_empty());
        if capture_composer==label.is_some(){return Err("choose --capture-composer or an exact --test-composer label".into());}
        if auto_setup&&label.is_none(){return Err("automatic setup requires an exact --test-composer label".into());}
        if matches!(cycle_steps,Some(crate::cycle::Limit::Unlimited))&&(!auto_setup||label.is_none()){
            return Err("unlimited cycle requires --auto-setup and an exact authorized --test-composer label".into());
        }
        if dynamic_target{return Err("dynamic target submission disabled: UIA does not verify human account status".into());}
        if dynamic_target&&(!confirm_target||!target.trim().is_empty()){
            return Err("--dynamic-test-target requires --confirm-target and no fixed target".into());
        }
        if commands.contains(&Command::Throw){
            if dynamic_target{
                if crate::plan::clean_label(&own).is_empty(){return Err("dynamic test target requires own display label".into());}
            }else if !crate::plan::target_matches(&format!("/throw target:@{target}"),&own,&target){
                return Err("throw plan requires distinct --self-display and --target-display labels".into());
            }
        }
        if cycle_steps.is_some()&&(!use_template||commands.as_slice()!=[Command::Throw]){return Err("cycle requires --run-plan throw and an imported clipboard template".into());}
        if use_template&&(!commands.contains(&Command::Throw)||confirm_target||dynamic_target){return Err("clipboard template requires a throw plan without picker mode".into());}
        let template=if use_template{Some(crate::template::Template::from_env()?)}else{None};
        if let Some(t)=template.as_ref(){
            let copied=t.text.strip_prefix("/throw target:@").unwrap_or("");
            if crate::plan::clean_label(copied)==crate::plan::clean_label(&own){return Err("copied target matches self label".into());}
        }
        return run_plan(commands,label,&own,&target,gap,confirm_target,dynamic_target,template.as_ref(),cycle_steps,auto_setup);
    }
    if allow_submit||capture_composer||confirm_target||dynamic_target||use_template||cycle_steps.is_some()||auto_setup{return Err("plan flags require --run-plan".into());}
    if send_once && prepare.is_none() { return Err("--send-once requires --prepare throw or collect".into()); }
    if focus_test && prepare.is_some() { return Err("choose one control test".into()); }
    if (focus_test || prepare.is_some()) && test_composer.as_ref().map_or(true, |s| s.trim().is_empty()) {
        return Err("control tests require exact --test-composer label".into());
    }
    let _apartment = Apartment::new()?;
    let automation: IUIAutomation = unsafe {
        CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER)?
    };
    if send_once {
        println!("ONE-SHOT SEND ENABLED. Open the permitted test channel in 5 seconds. One Enter maximum.");
    } else {
        println!("UIA diagnostic. Open Discord in 5 seconds. Never submits commands.");
    }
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
    let mut member_metadata_reported=false;
    let mut samples = 0u64;
    let mut failures = 0u64;
    let mut total_us = 0u128;
    let mut max_us = 0u128;
    let mut attempted = false;
    let mut preparation = prepare.map(|command| Preparation::with_send_once(command, send_once));
    let mut phase_start = Instant::now();
    while Instant::now() < deadline {
        if unsafe { GetForegroundWindow() } != hwnd {
            println!("Foreground window changed; stopped.");
            break;
        }
        let started = Instant::now();
        let observation = unsafe { automation.ElementFromHandle(hwnd) }
            .and_then(|root| snapshot(&automation, &root, inspect_arguments || prepare == Some(Command::Throw)));
        if unsafe { GetForegroundWindow() } != hwnd {
            println!("Foreground window changed during inspection; stopped.");
            break;
        }
        let elapsed = started.elapsed();
        samples += 1;
        total_us += elapsed.as_micros();
        max_us = max_us.max(elapsed.as_micros());
        match observation {
            Ok(ReadObservation::Observed(s)) => {
                missing = false;
                if inspect_members&&!member_metadata_reported&&s.value=="/throw target:"&&!s.argument_lists.is_empty(){
                    let root=unsafe{automation.ElementFromHandle(hwnd)?};
                    if unsafe{GetForegroundWindow()}!=hwnd{break;}
                    member_metadata_reported=inspect_member_metadata(&automation,&root,show_draft)?;
                }
                if previous.as_ref() != Some(&s) {
                    report(&s, show_draft, elapsed);
                    previous = Some(s.clone());
                }
                if let Some(label) = test_composer.as_deref() {
                    let agreed = s.document.as_ref() == Some(&s.value);
                    if focus_test && !attempted && agreed && !s.read_only && s.value.is_empty()
                        && !s.focused && s.suggestions.is_empty() {
                        attempted = true;
                        println!("focus test: {:?}", control_probe(&automation, hwnd, label, Probe::Focus, &s.value));
                    }
                    if let Some(p) = preparation.as_mut() {
                        if p.active() {
                            let old_phase = p.phase;
                            let timed_out = matches!(p.phase, Phase::AwaitMenu | Phase::AwaitSelection | Phase::AwaitDraft | Phase::ReadyToSubmit | Phase::AwaitClear)
                                && phase_start.elapsed() > Duration::from_secs(8);
                            let mut outcome = if timed_out {
                                p.stop(if p.phase == Phase::AwaitClear { "submission confirmation timeout; delivery unknown; no retry" } else { "phase timeout (no retry)" })
                            } else {
                                p.observe(&s, label)
                            };
                            if let Outcome::Act(action) = outcome {
                                attempted = true;
                                let kind = match action {
                                    Action::Type => Probe::Type(p.command),
                                    Action::Select => Probe::Select(p.command),
                                    Action::Accept => Probe::Accept(p.command),
                                    Action::Submit => Probe::Submit(p.command),
                                };
                                let result = control_probe(&automation, hwnd, label, kind, &s.value);
                                if !matches!(&result, Ok(true)) {
                                    println!("control request: {:?}", result);
                                }
                                outcome = p.action_result(action, matches!(result, Ok(true)));
                            }
                            if old_phase != p.phase {
                                println!("prepare phase: {:?} -> {:?}", old_phase, p.phase);
                                phase_start = Instant::now();
                            }
                            match outcome {
                                Outcome::TargetRequired => println!("prepare: /throw draft observed; select target manually with Tab{}", if send_once { "; Enter will be requested once after verification." } else { ". No further automated input." }),
                                Outcome::CollectDraftObserved => println!("prepare: /collect draft text observed; no command sent"),
                                Outcome::TargetDraftObserved => println!("prepare: mention-like target draft observed; identity/interaction unverified; no command sent"),
                                Outcome::SubmissionReady => println!("prepare: draft observed; rechecking before one-shot Enter"),
                                Outcome::SubmitRequested => println!("submit: input requested; awaiting composer clearance (not server acknowledgement)"),
                                Outcome::DraftClearedAfterSubmit => println!("submit: composer cleared after Enter; bot result not verified; no retry"),
                                Outcome::Stop(reason) => println!("prepare stopped: {reason}"),
                                _ => {}
                            }
                        }
                    }
                }
            }
            Ok(ReadObservation::Unavailable(reason)) => {
                if let Some(p) = preparation.as_mut().filter(|p| p.active()) {
                    p.stop("snapshot unavailable");
                    println!("prepare stopped: snapshot unavailable");
                }
                failures += 1;
                if !missing { println!("Snapshot unavailable: {}.",reason.reason()); }
                missing = true;
                previous = None;
            }
            Err(error) => {
                failures += 1;
                if let Some(p) = preparation.as_mut().filter(|p| p.active()) {
                    p.stop("UIA read failed");
                    println!("prepare stopped: UIA read failed");
                }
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
    if (focus_test || prepare.is_some()) && !attempted { println!("Control test not attempted: no eligible snapshot."); }
    if preparation.as_ref().is_some_and(|p| p.active()) { println!("prepare interrupted before draft verification"); }
    println!("Probe finished.");
    Ok(())
}

#[cfg(test)]
mod optional_read_tests{
    use super::*;
    use windows::core::{Error,HRESULT};

    #[test]
    fn snowball_labels_match_presentation_variants_not_other_channels(){
        for prefix in ["Написать #","Message #","Write to #"]{
            let first=format!("{prefix}⛄-snowball-bot");
            let second=format!("{prefix}☃\u{fe0f}-snowball-bot-2");
            assert!(configured_label_matches(&first,&format!("{prefix}⛄\u{fe0f}-snowball-bot")));
            assert!(configured_label_matches(&second,&format!("{prefix}☃-snowball-bot-2")));
            assert!(!configured_label_matches(&first,&second));
            assert!(!configured_label_matches(&second,&format!("{prefix}⛄-snowball-bot-2")));
            assert!(!configured_label_matches(&second,&format!("{prefix}☃-snowball-bot-3")));
        }
        assert!(!configured_label_matches("Message #other","Message #other\u{fe0f}"));
        assert!(configured_label_matches("Message #fixture","Message #fixture"));
    }

    #[test]
    fn control_read_preserves_original_hresult(){
        use windows::core::{Error,HRESULT};
        let stale=0x80040201u32 as i32;
        let result=control_read::<()>("fixture",Err(Error::from_hresult(HRESULT(stale))));
        assert_eq!(result.unwrap_err().code().0,stale);
        assert_eq!(control_read("fixture",Ok(42)).unwrap(),42);
    }

    #[test]
    fn passive_pause_keeps_strict_errors_outside_missing_or_stale_reads(){
        assert!(idle_sample(Ok(None),true).unwrap().is_none());
        assert!(idle_sample(Ok(None),false).is_err());
        let stale=||Error::from_hresult(HRESULT(crate::cycle::ELEMENT_NOT_AVAILABLE as i32));
        assert!(idle_sample(Err(stale().into()),true).unwrap().is_none());
        assert!(idle_sample(Err(stale().into()),false).is_err());
        assert!(idle_sample(Err(Error::from_hresult(HRESULT(0x80040204u32 as i32)).into()),true).is_err());
        assert!(idle_sample(strict_snapshot(ReadObservation::Unavailable(ReadAbsence::AmbiguousComposer)),true).is_err());
        assert!(idle_sample(Err(check_snapshot_window(false,true).unwrap_err()),true).is_err());
    }

    #[test]
    fn passive_recovery_reports_only_consistent_same_composer_reads(){
        let sample=Snapshot{
            composer_name:"fixture".into(),focused:false,read_only:true,
            value:"draft".into(),document:Some("draft".into()),
            suggestions:Vec::new(),argument_lists:Vec::new(),
        };
        // This is availability evidence, NOT permission to send input.
        assert!(passive_recovery_sample(Ok(ReadObservation::Observed(sample.clone())),"fixture").unwrap());
        assert!(passive_recovery_sample(Ok(ReadObservation::Observed(sample.clone())),"other").is_err());
        let mut incomplete=sample;
        incomplete.document=None;
        assert!(!passive_recovery_sample(Ok(ReadObservation::Observed(incomplete)),"fixture").unwrap());
        for absence in [ReadAbsence::MissingComposer,ReadAbsence::DraftChanged]{
            assert!(!passive_recovery_sample(Ok(ReadObservation::Unavailable(absence)),"fixture").unwrap());
        }
        assert!(!passive_recovery_sample(Err(Error::from_hresult(HRESULT(crate::cycle::ELEMENT_NOT_AVAILABLE as i32))),"fixture").unwrap());
        assert!(passive_recovery_sample(Ok(ReadObservation::Unavailable(ReadAbsence::AmbiguousComposer)),"fixture").is_err());
        assert!(passive_recovery_sample(Err(Error::from_hresult(HRESULT(0x80010108u32 as i32))),"fixture").is_err());
    }

    #[test]
    fn reacquisition_is_limited_to_transient_reads(){
        for reason in [ReadAbsence::MissingComposer,ReadAbsence::DraftChanged]{
            let read:Result<ReadObservation<()>>=Ok(ReadObservation::Unavailable(reason));
            assert!(reacquire_reason(&read).is_some());
        }
        for reason in [ReadAbsence::AmbiguousComposer,ReadAbsence::ComposerIdentityChanged,ReadAbsence::ListItemTypeChanged]{
            let read:Result<ReadObservation<()>>=Ok(ReadObservation::Unavailable(reason));
            assert!(reacquire_reason(&read).is_none());
        }
        let good:Result<ReadObservation<()>>=Ok(ReadObservation::Observed(()));
        assert!(reacquire_reason(&good).is_none());
        for code in [0x80040201u32,0x80040204,0x80010108,0x80004005]{
            let read:Result<ReadObservation<()>>=Err(Error::from_hresult(HRESULT(code as i32)));
            assert_eq!(reacquire_reason(&read).is_some(),code==crate::cycle::ELEMENT_NOT_AVAILABLE);
        }
    }

    #[test]
    fn snapshot_read_retries_transient_samples_within_budget_only(){
        use std::cell::Cell;
        for (budget,expected_reads) in [(0,1),(1,2),(2,3),(3,3)]{
            let reads=Cell::new(0);
            let actual=retry_snapshot_read(||{
                let n=reads.get();reads.set(n+1);
                Ok(match n{
                    0=>Err(Error::from_hresult(HRESULT(crate::cycle::ELEMENT_NOT_AVAILABLE as i32))),
                    1=>Ok(ReadObservation::Unavailable(ReadAbsence::DraftChanged)),
                    _=>Ok(ReadObservation::Observed(7u32)),
                })
            },|_,attempt|Ok(attempt<budget));
            assert_eq!(reads.get(),expected_reads);
            match budget{
                0=>assert!(actual.is_err()),
                1=>assert!(matches!(actual.unwrap(),ReadObservation::Unavailable(ReadAbsence::DraftChanged))),
                _=>assert!(matches!(actual.unwrap(),ReadObservation::Observed(7))),
            }
        }
    }

    #[test]
    fn snapshot_read_does_not_retry_structural_fault_or_context_loss(){
        let ambiguous=retry_snapshot_read(
            ||Ok(Ok(ReadObservation::<()>::Unavailable(ReadAbsence::AmbiguousComposer))),
            |_,_|panic!("ambiguous composer must not retry")).unwrap();
        assert!(matches!(ambiguous,ReadObservation::Unavailable(ReadAbsence::AmbiguousComposer)));
        let failure=retry_snapshot_read(
            ||Err::<Result<ReadObservation<()>>,_>("window identity changed".into()),
            |_,_|panic!("context loss must not retry"));
        assert!(failure.is_err());
    }

    #[test]
    fn incomplete_snapshot_never_becomes_a_focus_pause(){
        for reason in [ReadAbsence::MissingComposer,ReadAbsence::AmbiguousComposer,
            ReadAbsence::ComposerIdentityChanged,ReadAbsence::ListItemTypeChanged,ReadAbsence::DraftChanged]{
            let result=strict_snapshot(ReadObservation::Unavailable(reason));
            assert!(focus_aware_sample(result,true,"missing").is_err());
        }
    }

    #[test]
    fn only_same_window_focus_interruption_can_pause(){
        assert!(check_snapshot_window(true,true).is_ok());
        let lost=check_snapshot_window(true,false).unwrap_err();
        assert!(lost.is::<SnapshotFocusInterrupted>());
        assert!(focus_aware_sample(Err(lost),true,"missing").unwrap().is_none());
        assert!(focus_aware_sample(Err(Box::new(SnapshotFocusInterrupted)),false,"missing").is_err());
        for foreground in [false,true]{
            let replaced=check_snapshot_window(false,foreground).unwrap_err();
            assert!(!replaced.is::<SnapshotFocusInterrupted>());
            assert!(focus_aware_sample(Err(replaced),true,"missing").is_err());
        }
        assert!(focus_aware_sample(Ok(None),true,"missing").is_err());
        assert!(focus_aware_sample(Err(Error::from_hresult(HRESULT(0x80040201u32 as i32)).into()),true,"missing").is_err());
    }

    #[test]
    fn pre_submit_read_recovery_requires_two_fresh_guards_after_each_outage(){
        use std::cell::Cell;
        use GuardRecoverySample::*;
        let samples=Cell::new(0usize);
        let pauses=Cell::new(0usize);
        let recovered=await_guard_recovery(||{
            let n=samples.get();samples.set(n+1);
            Ok(match n{
                0..=999=>Waiting,
                1000=>Ready(1),
                1001=>Waiting,
                1002=>Ready(2),
                1003=>Ready(3),
                _=>panic!("read past settlement"),
            })
        },||pauses.set(pauses.get()+1)).unwrap();
        assert_eq!(recovered,Some(3));
        assert_eq!(samples.get(),1004);
        assert_eq!(pauses.get(),1003);
    }

    #[test]
    fn pre_submit_read_recovery_never_promotes_refusal_or_other_error(){
        use std::cell::Cell;
        use GuardRecoverySample::*;
        for refuse in [true,false]{
            let samples=Cell::new(0usize);
            let outcome=await_guard_recovery(||{
                let n=samples.get();samples.set(n+1);
                match n{
                    0=>Ok(Waiting),
                    1=>Ok(Ready(1)),
                    2 if refuse=>Ok(Refused),
                    2=>Err("fixture guard or bridge fault".into()),
                    _=>panic!("read past refusal"),
                }
            },||{});
            if refuse{assert_eq!(outcome.unwrap(),None);}
            else{assert!(outcome.is_err());}
            assert_eq!(samples.get(),3);
        }
        let stale=Error::from_hresult(HRESULT(crate::cycle::ELEMENT_NOT_AVAILABLE as i32));
        assert!(stale_guard_error(&stale));
        assert!(!stale_guard_error(&Error::from_hresult(HRESULT(0x80010108u32 as i32))));
        assert!(!stale_guard_error(&std::io::Error::other("0x80040201")));
    }

    #[test]
    fn submit_read_honors_single_retry_budget(){
        use std::cell::Cell;
        let stale=crate::cycle::ELEMENT_NOT_AVAILABLE;
        // Only reads are injected. No keyboard events or UI mutations.
        for (first,second,allow,expected_reads,expected_pauses,expected) in [
            (Ok(true),Ok(false),true,1,0,Ok(true)),
            (Ok(false),Ok(true),true,1,0,Ok(false)),
            (Err(stale),Ok(true),true,2,1,Ok(true)),
            (Err(stale),Ok(false),true,2,1,Ok(false)),
            (Err(stale),Err(stale),true,2,1,Err(stale)),
            (Err(stale),Ok(true),false,1,1,Err(stale)),
            (Err(0x80010108),Ok(true),true,1,0,Err(0x80010108)),
            (Err(0),Ok(true),true,1,0,Err(0)),
        ]{
            let reads=Cell::new(0);
            let pauses=Cell::new(0);
            let actual=retry_stale_read(||{
                let n=reads.get();reads.set(n+1);
                (if n==0{first}else{second}).map_err(|code|if code==0{Error::empty()}else{Error::from_hresult(HRESULT(code as i32))})
            },||{
                if pauses.get()!=0{return false;}
                pauses.set(pauses.get()+1);
                allow
            }).map_err(|e|e.code().0 as u32);
            assert_eq!(actual,expected);
            assert_eq!(reads.get(),expected_reads);
            assert_eq!(pauses.get(),expected_pauses);
        }
    }

    #[test]
    fn repeated_stale_reads_respect_budget_and_stop_on_refusal(){
        use std::cell::Cell;
        let stale=crate::cycle::ELEMENT_NOT_AVAILABLE;
        let other=0x80010108u32;
        // Two consecutive stale reads are the observed failure. Only fresh
        // evidence may succeed; exhausted budget or any other result ends reads.
        for (outcomes,budget,expected) in [
            (vec![Err(stale),Err(stale),Ok(true)],2,Ok(true)),
            (vec![Err(stale),Err(stale),Ok(false)],2,Ok(false)),
            (vec![Err(stale),Err(stale),Err(other)],3,Err(other)),
            (vec![Err(stale),Err(stale),Err(stale)],2,Err(stale)),
        ]{
            let reads=Cell::new(0usize);
            let pauses=Cell::new(0usize);
            let actual=retry_stale_read(||{
                let n=reads.get();
                reads.set(n+1);
                outcomes[n].map_err(|code|Error::from_hresult(HRESULT(code as i32)))
            },||{
                if pauses.get()>=budget{return false;}
                pauses.set(pauses.get()+1);
                true
            }).map_err(|e|e.code().0 as u32);
            assert_eq!(actual,expected);
            assert_eq!(reads.get(),outcomes.len());
            assert_eq!(pauses.get(),outcomes.len()-1);
        }
    }

    #[test]
    fn read_faults_preserve_absent_or_refused_evidence(){
        use std::cell::Cell;
        let stale=crate::cycle::ELEMENT_NOT_AVAILABLE;
        // The common production read helper is generic over the read result.
        // Never reinterpret an unavailable or refused observation as success.
        for stage in ["focus","type","select","accept","submit","target","paste"]{
            let attempts=Cell::new(0);
            let fresh=retry_stale_read(||{
                let n=attempts.get();attempts.set(n+1);
                if n==0{Err(Error::from_hresult(HRESULT(stale as i32)))}else{Ok(Some(n))}
            },||true).unwrap();
            assert_eq!(fresh,Some(1),"{stage}");
            assert_eq!(attempts.get(),2,"{stage}");
            let absent=retry_stale_read(||Ok(None::<u32>),||panic!("refusal must not retry")).unwrap();
            assert_eq!(absent,None,"{stage}");
        }
    }

    #[test]
    fn unavailable_property_invalidates_observation(){
        let code=crate::cycle::ELEMENT_NOT_AVAILABLE;
        let failure:Result<u32>=Err(Error::from_hresult(HRESULT(code as i32)));
        assert_eq!(optional_read(failure).unwrap_err().code().0 as u32,code);
    }
    // Executed by the isolated WPF fixture driver only. The normal test
    // suite does not inspect arbitrary foreground windows or send input.
    #[test]
    #[ignore = "requires the local WPF fixture process"]
    fn native_local_provider_read(){
        let raw:usize=std::env::var("SNOWBALL_LOCAL_FIXTURE_HWND").unwrap().parse().unwrap();
        let pid:u32=std::env::var("SNOWBALL_LOCAL_FIXTURE_PID").unwrap().parse().unwrap();
        let token=std::env::var("SNOWBALL_LOCAL_FIXTURE_TOKEN").unwrap();
        assert!(token.len()==32&&token.bytes().all(|c|c.is_ascii_hexdigit()));
        let hwnd=windows::Win32::Foundation::HWND(raw as *mut std::ffi::c_void);
        let identity=window_identity(hwnd).expect("fixture window unavailable");
        assert_eq!(identity.1,pid);
        let guard=||{
            assert_eq!(window_identity(hwnd),Some(identity));
            let mut title=[0u16;256];
            let n=unsafe{GetWindowTextW(hwnd,&mut title)};
            assert!(n>0);
            assert_eq!(String::from_utf16_lossy(&title[..n as usize]),format!("Snowball local read fixture {token}"));
        };
        guard();
        let _apartment=Apartment::new().unwrap();
        let automation:IUIAutomation=unsafe{CoCreateInstance(&CUIAutomation,None,CLSCTX_INPROC_SERVER)}.unwrap();
        // Exercise the real windows-rs provider boundary on a stable edit.
        // WPF's edit control has no Invoke pattern.
        unsafe{
            let root=automation.ElementFromHandle(hwnd).unwrap();
            assert_eq!(root.CurrentProcessId().unwrap(),pid as i32);
            let condition=automation.CreatePropertyCondition(UIA_AutomationIdPropertyId,&VARIANT::from("fixture-generation")).unwrap();
            let matches=root.FindAll(TreeScope_Descendants,&condition).unwrap();
            assert_eq!(matches.Length().unwrap(),1);
            let item=matches.GetElement(0).unwrap();
            assert_eq!(item.CurrentProcessId().unwrap(),pid as i32);
            let unsupported=item.GetCurrentPattern(UIA_InvokePatternId);
            assert!(optional_read(unsupported).unwrap().is_none(),"unexpected Invoke pattern on fixture edit");
        }
        let mut generations=std::collections::BTreeSet::new();
        let mut unavailable=0u32;
        let mut menu_reads=0u32;
        let mut injected=0u32;
        // The real production snapshot path reads an actual changing tree.
        // A missing/stale read is not a stable observation.
        for _ in 0..30{
            guard();
            let observation=unsafe{automation.ElementFromHandle(hwnd)}
                .and_then(|root|snapshot(&automation,&root,true));
            guard();
            match observation{
                Ok(ReadObservation::Observed(s))=>{
                    assert_eq!(s.composer_name,"Local fixture composer");
                    assert!(s.read_only);
                    assert!(s.value.starts_with("/fixture-generation-"));
                    generations.insert(s.value);
                },
                Ok(ReadObservation::Unavailable(ReadAbsence::MissingComposer|ReadAbsence::DraftChanged))=>unavailable+=1,
                Err(e) if e.code().0 as u32==crate::cycle::ELEMENT_NOT_AVAILABLE=>unavailable+=1,
                other=>panic!("unexpected fixture observation: {other:?}"),
            }
            // Native menu lookup: a stale first read is injected explicitly,
            // then the same production reader obtains new provider references.
            // Neither the fixture nor this test invokes a control effect.
            guard();
            let attempts=std::cell::Cell::new(0);
            let menu=retry_stale_read(||{
                guard();
                let n=attempts.get();attempts.set(n+1);
                let candidate=read_command_candidate(&automation,hwnd,Command::Collect)?;
                if n==0&&candidate.is_some(){
                    injected+=1;
                    return Err(Error::from_hresult(HRESULT(crate::cycle::ELEMENT_NOT_AVAILABLE as i32)));
                }
                Ok(candidate)
            },||{guard();attempts.get()==1});
            guard();
            match menu{
                Ok(Some(pattern))=>{
                    // Only read the candidate; never call Select.
                    match unsafe{pattern.CurrentIsSelected()}{
                        Ok(selected)=>{assert!(selected.as_bool());menu_reads+=1;},
                        Err(e) if e.code().0 as u32==crate::cycle::ELEMENT_NOT_AVAILABLE=>unavailable+=1,
                        Err(e)=>panic!("unexpected menu property error: {e:?}"),
                    }
                },
                Ok(None)=>unavailable+=1,
                Err(e) if e.code().0 as u32==crate::cycle::ELEMENT_NOT_AVAILABLE=>unavailable+=1,
                Err(e)=>panic!("unexpected menu read error: {e:?}"),
            }
            thread::sleep(Duration::from_millis(100));
        }
        assert!(generations.len()>=2,"no changing native UIA observations: {generations:?}, unavailable={unavailable}");
        assert!(menu_reads>0&&injected>0,"no verified native menu read or injected stale reference");
        println!("Native UIA fixture: {} generations, {unavailable} unavailable reads, {menu_reads} menu reads, {injected} injected stale reads",generations.len());
    }

    #[test]
    fn other_optional_failure_and_success_keep_existing_meaning(){
        let failure:Result<u32>=Err(Error::from_hresult(HRESULT(0x80040204u32 as i32)));
        assert_eq!(optional_read(failure).unwrap(),None);
        // windows-rs 0.58 maps a null COM interface to Error::empty(),
        // whose HRESULT is zero. It is not a successful value.
        let empty=Error::empty();
        assert_eq!(empty.code().0,0);
        assert_eq!(optional_read::<IUIAutomationSelectionItemPattern>(Err(empty)).unwrap(),None);
        assert_eq!(optional_read(Ok(7u32)).unwrap(),Some(7));
    }
}
