//! Standalone native read diagnostic. No input or bridge. Tree enumeration is explicit opt-in.
use std::{io::{self,Write}, thread, time::{Duration,Instant,SystemTime,UNIX_EPOCH}};
use windows::{
    core::{Interface,Result as WinResult},
    Win32::{
        Foundation::HWND,
        System::Com::{CoCreateInstance,CoInitializeEx,CoUninitialize,CLSCTX_INPROC_SERVER,COINIT_APARTMENTTHREADED},
        UI::{Accessibility::*,WindowsAndMessaging::{GetForegroundWindow,GetWindowThreadProcessId,GetWindowTextW,IsIconic,IsWindow}},
    },
};
type Result<T> = std::result::Result<T,Box<dyn std::error::Error>>;
#[path = "menu_read.rs"]
mod menu_read;
pub fn run_menu(args:impl IntoIterator<Item=String>)->Result<()>{menu_read::run(args)}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Level { Identity,Value,Text }
#[derive(Debug,PartialEq,Eq)]
struct Options { label:String, seconds:u64, level:Level, manual_draft:bool, compare_tree:bool, compare_elements:bool }
fn parse(args:impl IntoIterator<Item=String>)->Result<Options>{
    let mut args=args.into_iter();
    let(mut label,mut seconds,mut level)=(None,None,None);
    let mut manual_draft=false;
    let mut compare_tree=false;
    let mut compare_elements=false;
    while let Some(arg)=args.next(){
        match arg.as_str(){
            "--test-composer" if label.is_none()=>{
                let s=args.next().ok_or("missing composer label")?;
                if s.trim().is_empty()||s.len()>1024||s.starts_with("--"){return Err("invalid composer label".into());}
                label=Some(s);
            }
            "--seconds" if seconds.is_none()=>{
                let n=args.next().ok_or("missing seconds")?.parse::<u64>()?;
                if !(10..=120).contains(&n){return Err("seconds must be 10..120".into());}
                seconds=Some(n);
            }
            "--level" if level.is_none()=>{
                level=Some(match args.next().as_deref(){
                    Some("identity")=>Level::Identity,Some("value")=>Level::Value,
                    Some("text")=>Level::Text,_=>return Err("level must be identity, value or text".into()),
                });
            }
            "--manual-draft" if !manual_draft=>manual_draft=true,
            "--compare-tree" if !compare_tree=>compare_tree=true,
            "--compare-elements" if !compare_elements=>compare_elements=true,
            _=>return Err("unknown or repeated diagnostic option".into()),
        }
    }
    let level=level.unwrap_or(Level::Identity);
    if manual_draft && level!=Level::Text{return Err("manual draft requires --level text".into());}
    if compare_tree && level!=Level::Text{return Err("tree comparison requires --level text".into());}
    if compare_elements && !compare_tree{return Err("element comparison requires --compare-tree".into());}
    Ok(Options{label:label.ok_or("exact --test-composer required")?,seconds:seconds.unwrap_or(60),level,manual_draft,compare_tree,compare_elements})
}
fn identity(hwnd:HWND)->Option<(u32,u32)>{
    unsafe{
        if !IsWindow(hwnd).as_bool(){return None;}
        let mut pid=0;
        let tid=GetWindowThreadProcessId(hwnd,Some(&mut pid));
        (tid!=0&&pid!=0).then_some((tid,pid))
    }
}
struct WindowGuard{hwnd:HWND,identity:(u32,u32)}
impl WindowGuard{
    fn bind()->Result<Self>{
        let hwnd=unsafe{GetForegroundWindow()};
        let id=identity(hwnd).ok_or("foreground window unavailable")?;
        let mut title=[0u16;512];
        let len=unsafe{GetWindowTextW(hwnd,&mut title)};
        if len<=0||!String::from_utf16_lossy(&title[..len as usize]).ends_with("Discord"){
            return Err("select the expected Discord window".into());
        }
        let guard=Self{hwnd,identity:id};
        guard.check()?;
        Ok(guard)
    }
    fn check(&self)->Result<()>{
        if identity(self.hwnd)!=Some(self.identity)||
            unsafe{GetForegroundWindow()!=self.hwnd||IsIconic(self.hwnd).as_bool()}{
            return Err("bound foreground window changed; stop sampling".into());
        }
        Ok(())
    }
}
struct Apartment;
impl Apartment{
    fn new()->WinResult<Self>{
        unsafe{CoInitializeEx(None,COINIT_APARTMENTTHREADED).ok()?;}
        Ok(Self)
    }
}
impl Drop for Apartment{fn drop(&mut self){unsafe{CoUninitialize()}}}

#[derive(Clone,Copy,Default)]
struct TraceContext{element_index:Option<i32>,array_length:Option<i32>}
fn hresult_class(code:u32)->&'static str{
    match code{
        0x80040201=>"element_not_available",
        0x80040200=>"element_not_enabled",
        0x80040204=>"not_supported",
        0x80010108=>"rpc_disconnected",
        0x800706ba=>"rpc_server_unavailable",
        _=>"other",
    }
}
fn trace_details(context:TraceContext,code:Option<u32>)->String{
    let index=context.element_index.map(|v|v.to_string()).unwrap_or_else(||"null".into());
    let length=context.array_length.map(|v|v.to_string()).unwrap_or_else(||"null".into());
    let hresult=code.map(|v|format!("\"0x{v:08X}\"")).unwrap_or_else(||"null".into());
    let class=code.map(|v|format!("\"{}\"",hresult_class(v))).unwrap_or_else(||"null".into());
    format!("\"element_index\":{index},\"array_length\":{length},\"hresult\":{hresult},\"error_class\":{class}")
}
struct Trace{start:Instant,sequence:u64,sample:u64}
impl Trace{
    fn new()->Self{Self{start:Instant::now(),sequence:0,sample:0}}
    fn event(&mut self,operation:&'static str,status:&'static str,duration:Option<u128>)->Result<()>{
        self.event_details(operation,status,duration,TraceContext::default(),None)
    }
    fn event_details(&mut self,operation:&'static str,status:&'static str,duration:Option<u128>,context:TraceContext,code:Option<u32>)->Result<()>{
        self.sequence+=1;
        let utc=SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis();
        let duration=duration.map(|d|d.to_string()).unwrap_or_else(||"null".into());
        let details=trace_details(context,code);
        let mut out=io::stdout().lock();
        writeln!(out,"{{\"schema\":2,\"sequence\":{},\"sample\":{},\"utc_unix_ms\":{},\"elapsed_ms\":{},\"operation\":\"{}\",\"status\":\"{}\",\"duration_ms\":{},{} }}",
            self.sequence,self.sample,utc,self.start.elapsed().as_millis(),operation,status,duration,details)?;
        out.flush()?;
        Ok(())
    }
    fn read<T>(&mut self,guard:&WindowGuard,operation:&'static str,call:impl FnOnce()->WinResult<T>)->Result<T>{
        self.read_details(guard,operation,TraceContext::default(),call)
    }
    fn read_details<T>(&mut self,guard:&WindowGuard,operation:&'static str,context:TraceContext,call:impl FnOnce()->WinResult<T>)->Result<T>{
        guard.check()?;
        self.event_details(operation,"begin",None,context,None)?;
        let started=Instant::now();
        let result=call();
        let duration=started.elapsed().as_millis();
        let code=result.as_ref().err().map(|e|e.code().0 as u32);
        self.event_details(operation,if result.is_ok(){"end"}else{"error"},Some(duration),context,code)?;
        // Record the numeric failure before checking the window again.
        // Never emit provider-supplied error strings or text.
        if let Some(code)=code{
            return Err(format!("UIA operation failed: {operation}; HRESULT=0x{code:08X} ({})",hresult_class(code)).into());
        }
        guard.check()?;
        result.map_err(|_|format!("UIA operation failed: {operation}").into())
    }
}
fn valid_identity(expected:&str,expected_pid:u32,pid:i32,id:&str,label:&str,edit:bool,focused:bool,visible:bool,enabled:bool)->bool{
    u32::try_from(pid).ok()==Some(expected_pid)&&id=="chat-composer"&&label==expected&&edit&&focused&&visible&&enabled
}
fn empty_consistent(value:&str,document:Option<&str>,recheck:Option<&str>)->bool{
    value.is_empty()&&document.is_none_or(|v|v==value)&&recheck.is_none_or(|v|v==value)
}
// Bracket the document read with two independent value reads.
// A change is not a successful consistency check; no text is logged.
fn draft_status(first:&str,document:&str,last:&str)->&'static str{
    if first!=last{"transition"}
    else if first!=document{"inconsistent"}
    else if first.is_empty(){"stable_empty"}
    else{"stable_nonempty"}
}
// Compare enumeration alone or enumeration followed by control-type reads.
// Never read descendant names, content, selection or mutate the provider.
const MAX_DIAGNOSTIC_ELEMENTS:i32=4096;
fn element_count_allowed(length:i32)->bool{(1..=MAX_DIAGNOSTIC_ELEMENTS).contains(&length)}
fn compare_tree(automation:&IUIAutomation,g:&WindowGuard,trace:&mut Trace,compare_elements:bool)->Result<()>{
    let root=trace.read(g,"tree.ElementFromHandle",||unsafe{automation.ElementFromHandle(g.hwnd)})?;
    let pid=trace.read(g,"tree.Root.ProcessId",||unsafe{root.CurrentProcessId()})?;
    if u32::try_from(pid).ok()!=Some(g.identity.1){return Err("tree root process mismatch".into());}
    let condition=trace.read(g,"tree.CreateTrueCondition",||unsafe{automation.CreateTrueCondition()})?;
    let elements=trace.read(g,"tree.FindAll.Descendants",||unsafe{root.FindAll(TreeScope_Descendants,&condition)})?;
    let length=trace.read(g,"tree.Array.Length",||unsafe{elements.Length()})?;
    if length<=0{return Err("tree enumeration returned no descendants".into());}
    if compare_elements{
        if !element_count_allowed(length){return Err("element comparison exceeds bounded diagnostic size".into());}
        let array_context=TraceContext{element_index:None,array_length:Some(length)};
        trace.event_details("tree.elements","begin",None,array_context,None)?;
        let started=Instant::now();
        for index in 0..length{
            let context=TraceContext{element_index:Some(index),array_length:Some(length)};
            let item=trace.read_details(g,"tree.Array.GetElement",context,||unsafe{elements.GetElement(index)})?;
            let _kind=trace.read_details(g,"tree.Item.CurrentControlType",context,||unsafe{item.CurrentControlType()})?;
            // Release every element immediately; do not retain candidates.
        }
        trace.event_details("tree.elements","end",Some(started.elapsed().as_millis()),array_context,None)?;
    }
    drop(elements);
    trace.event("tree.sample","ok",None)
}
struct ComposerReader<'a>{automation:&'a IUIAutomation,guard:&'a WindowGuard,label:&'a str}
impl ComposerReader<'_>{
    fn sample(&self,trace:&mut Trace,level:Level,manual_draft:bool)->Result<()>{
        let g=self.guard;
        let element=trace.read(g,"GetFocusedElement",||unsafe{self.automation.GetFocusedElement()})?;
        let pid=trace.read(g,"CurrentProcessId",||unsafe{element.CurrentProcessId()})?;
        if u32::try_from(pid).ok()!=Some(g.identity.1){return Err("focused element belongs to another process".into());}
        let id=trace.read(g,"CurrentAutomationId",||unsafe{element.CurrentAutomationId()})?.to_string();
        if id!="chat-composer"{return Err("focused element is not the composer".into());}
        let label=trace.read(g,"CurrentName",||unsafe{element.CurrentName()})?.to_string();
        let edit=trace.read(g,"CurrentControlType",||unsafe{element.CurrentControlType()})?==UIA_EditControlTypeId;
        let focused=trace.read(g,"CurrentHasKeyboardFocus",||unsafe{element.CurrentHasKeyboardFocus()})?.as_bool();
        let visible=!trace.read(g,"CurrentIsOffscreen",||unsafe{element.CurrentIsOffscreen()})?.as_bool();
        let enabled=trace.read(g,"CurrentIsEnabled",||unsafe{element.CurrentIsEnabled()})?.as_bool();
        if !valid_identity(self.label,g.identity.1,pid,&id,&label,edit,focused,visible,enabled){
            return Err("composer identity or focus guard failed".into());
        }
        let mut status="ok";
        if level!=Level::Identity{
            let vp=trace.read(g,"GetCurrentPattern.Value",||unsafe{element.GetCurrentPattern(UIA_ValuePatternId)})?;
            let vp=trace.read(g,"Cast.Value",||vp.cast::<IUIAutomationValuePattern>())?;
            let value=trace.read(g,"CurrentValue",||unsafe{vp.CurrentValue()})?.to_string();
            if !manual_draft && !empty_consistent(&value,None,None){return Err("composer not empty".into());}
            if level==Level::Text{
                let tp=trace.read(g,"GetCurrentPattern.Text",||unsafe{element.GetCurrentPattern(UIA_TextPatternId)})?;
                let tp=trace.read(g,"Cast.Text",||tp.cast::<IUIAutomationTextPattern>())?;
                let range=trace.read(g,"DocumentRange",||unsafe{tp.DocumentRange()})?;
                let doc=trace.read(g,"GetText",||unsafe{range.GetText(-1)})?.to_string();
                let again=trace.read(g,"CurrentValue.Recheck",||unsafe{vp.CurrentValue()})?.to_string();
                if manual_draft{
                    status=draft_status(&value,&doc,&again);
                }else if !empty_consistent(&value,Some(&doc),Some(&again)){return Err("composer readings disagree".into());}
            }
        }
        // Independent focus check; no retained element across samples.
        if !trace.read(g,"CurrentHasKeyboardFocus.Recheck",||unsafe{element.CurrentHasKeyboardFocus()})?.as_bool(){
            return Err("composer focus changed".into());
        }
        trace.event("composer.sample",status,None)
    }
}
pub fn run(args:impl IntoIterator<Item=String>)->Result<()>{
    let options=parse(args)?;
    if options.manual_draft{
        eprintln!("READ ONLY native STA diagnostic. Stop other sessions. Focus the configured composer in 5 seconds. Manually type and erase harmless plain text; do not submit or open command menus.");
    }else{
        eprintln!("READ ONLY native STA diagnostic. Stop other Companion sessions and probes. Focus the configured empty composer in Discord in 5 seconds.");
    }
    if options.compare_tree{eprintln!("Explicit tree comparison: may reproduce the Phoenix accessibility crash. Save work; no automatic input or retry.");}
    run_diagnostic(options.seconds,|automation,guard,trace|{
        ComposerReader{automation,guard,label:&options.label}.sample(trace,options.level,options.manual_draft)?;
        if options.compare_tree{compare_tree(automation,guard,trace,options.compare_elements)?;}
        Ok(())
    })
}
fn run_diagnostic(seconds:u64,mut sample:impl FnMut(&IUIAutomation,&WindowGuard,&mut Trace)->Result<()>)->Result<()>{
    thread::sleep(Duration::from_secs(5));
    let guard=WindowGuard::bind()?;
    let mut trace=Trace::new();
    trace.event("diagnostic","begin",None)?;
    let result=(||->Result<()>{
        let _apartment=Apartment::new()?;
        let automation:IUIAutomation=trace.read(&guard,"CoCreateInstance",||unsafe{CoCreateInstance(&CUIAutomation,None,CLSCTX_INPROC_SERVER)})?;
        let deadline=Instant::now()+Duration::from_secs(seconds);
        while Instant::now()<deadline{
            trace.sample+=1;
            sample(&automation,&guard,&mut trace)?;
            thread::sleep(Duration::from_secs(1).min(deadline.saturating_duration_since(Instant::now())));
        }
        Ok(())
    })();
    trace.event("diagnostic",if result.is_ok(){"completed"}else{"stopped"},None)?;
    result
}
#[cfg(test)]
mod tests{
    use super::*;
    fn options(args:&[&str])->Result<Options>{parse(args.iter().map(|s|s.to_string()))}
    #[test]fn diagnostic_options_are_strict(){
        assert_eq!(options(&["--test-composer","local"]).unwrap(),Options{label:"local".into(),seconds:60,level:Level::Identity,manual_draft:false,compare_tree:false,compare_elements:false});
        assert_eq!(options(&["--test-composer","local","--seconds","10","--level","text"]).unwrap().level,Level::Text);
        for args in [vec![],vec!["--test-composer",""],vec!["--test-composer","local","--send-once"],vec!["--test-composer","local","--seconds","121"],vec!["--test-composer","local","--level","text","--level","value"]]{
            assert!(options(&args).is_err());
        }
    }
    #[test]fn manual_draft_requires_explicit_text_level(){
        assert!(options(&["--test-composer","local","--level","text","--manual-draft"]).unwrap().manual_draft);
        assert!(options(&["--test-composer","local","--manual-draft"]).is_err());
        assert!(options(&["--test-composer","local","--level","value","--manual-draft"]).is_err());
        assert!(options(&["--test-composer","local","--level","text","--manual-draft","--manual-draft"]).is_err());
    }
    #[test]fn tree_comparison_is_explicit_and_text_only(){
        let base=options(&["--test-composer","local","--level","text"]).unwrap();
        assert!(!base.compare_tree);
        assert!(options(&["--test-composer","local","--level","text","--compare-tree"]).unwrap().compare_tree);
        assert!(options(&["--test-composer","local","--level","text","--manual-draft","--compare-tree"]).unwrap().compare_tree);
        assert!(options(&["--test-composer","local","--compare-tree"]).is_err());
        assert!(options(&["--test-composer","local","--level","text","--compare-tree","--compare-tree"]).is_err());
    }
    #[test]fn element_comparison_requires_explicit_tree_comparison(){
        assert!(!options(&["--test-composer","local","--level","text","--compare-tree"]).unwrap().compare_elements);
        assert!(options(&["--test-composer","local","--level","text","--compare-tree","--compare-elements"]).unwrap().compare_elements);
        assert!(options(&["--test-composer","local","--level","text","--compare-elements"]).is_err());
        assert!(options(&["--test-composer","local","--level","text","--compare-tree","--compare-elements","--compare-elements"]).is_err());
    }
    #[test]fn element_comparison_size_is_bounded(){
        assert!(!element_count_allowed(-1));
        assert!(!element_count_allowed(0));
        assert!(element_count_allowed(1));
        assert!(element_count_allowed(MAX_DIAGNOSTIC_ELEMENTS));
        assert!(!element_count_allowed(MAX_DIAGNOSTIC_ELEMENTS+1));
    }
    #[test]fn hresult_classes_preserve_unknown_codes(){
        assert_eq!(hresult_class(0x80040201),"element_not_available");
        assert_eq!(hresult_class(0x80040200),"element_not_enabled");
        assert_eq!(hresult_class(0x80040204),"not_supported");
        assert_eq!(hresult_class(0x80010108),"rpc_disconnected");
        assert_eq!(hresult_class(0x800706ba),"rpc_server_unavailable");
        assert_eq!(hresult_class(0x80004005),"other");
    }
    #[test]fn trace_details_are_numeric_and_context_is_explicit(){
        let context=TraceContext{element_index:Some(361),array_length:Some(459)};
        assert_eq!(trace_details(context,Some(0x80040201)),
            "\"element_index\":361,\"array_length\":459,\"hresult\":\"0x80040201\",\"error_class\":\"element_not_available\"");
        assert_eq!(trace_details(TraceContext::default(),None),
            "\"element_index\":null,\"array_length\":null,\"hresult\":null,\"error_class\":null");
        assert!(trace_details(context,Some(0x80004005)).contains("\"hresult\":\"0x80004005\",\"error_class\":\"other\""));
        assert!(trace_details(context,None).contains("\"hresult\":null,\"error_class\":null"));
    }
    #[test]fn manual_draft_classification(){
        assert_eq!(draft_status("","",""),"stable_empty");
        assert_eq!(draft_status("abc","abc","abc"),"stable_nonempty");
        assert_eq!(draft_status("a","ab","ab"),"transition");
        assert_eq!(draft_status("a","b","a"),"inconsistent");
        assert_eq!(draft_status("a","a",""),"transition");
    }
    #[test]fn focused_identity_requires_all_guards(){
        let check=|pid,id,label,edit,focus,visible,enabled|valid_identity("local",42,pid,id,label,edit,focus,visible,enabled);
        assert!(check(42,"chat-composer","local",true,true,true,true));
        assert!(!check(43,"chat-composer","local",true,true,true,true));
        assert!(!check(42,"other","local",true,true,true,true));
        assert!(!check(42,"chat-composer","other",true,true,true,true));
        assert!(!check(42,"chat-composer","local",false,true,true,true));
        assert!(!check(42,"chat-composer","local",true,false,true,true));
        assert!(!check(42,"chat-composer","local",true,true,false,true));
        assert!(!check(42,"chat-composer","local",true,true,true,false));
    }
    #[test]fn read_only_diagnostic_rejects_nonempty_or_inconsistent(){
        assert!(empty_consistent("",Some(""),Some("")));
        assert!(empty_consistent("",None,None));
        assert!(!empty_consistent("draft",Some("draft"),Some("draft")));
        assert!(!empty_consistent("",Some("draft"),Some("")));
        assert!(!empty_consistent("",Some(""),Some("draft")));
    }
}
