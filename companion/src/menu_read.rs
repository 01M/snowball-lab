//! Isolated, read-only menu accessibility diagnostic.
//! No fallback traversal, enumeration, selection mutation or input.
use super::{Result,Trace,WindowGuard,run_diagnostic};
use windows::{core::Interface,Win32::UI::Accessibility::*};

#[derive(Debug,PartialEq,Eq)]
struct Options{label:String,seconds:u64}
fn parse(args:impl IntoIterator<Item=String>)->Result<Options>{
    let mut args=args.into_iter();
    let(mut label,mut seconds)=(None,None);
    while let Some(arg)=args.next(){
        match arg.as_str(){
            "--menu-label" if label.is_none()=>{
                let s=args.next().ok_or("missing menu label")?;
                if s.trim().is_empty()||s.len()>1024||s.starts_with("--"){return Err("invalid menu label".into());}
                label=Some(s);
            }
            "--seconds" if seconds.is_none()=>{
                let n=args.next().ok_or("missing seconds")?.parse::<u64>()?;
                if !(10..=120).contains(&n){return Err("seconds must be 10..120".into());}
                seconds=Some(n);
            }
            _=>return Err("unknown or repeated menu diagnostic option".into()),
        }
    }
    Ok(Options{label:label.ok_or("exact --menu-label required")?,seconds:seconds.unwrap_or(30)})
}
fn same_process(expected:u32,actual:i32)->bool{u32::try_from(actual).ok()==Some(expected)}
fn item_ready(expected:u32,pid:i32,list_item:bool,focused:bool,visible:bool,enabled:bool)->bool{
    same_process(expected,pid)&&list_item&&focused&&visible&&enabled
}
fn container_ready(expected:u32,pid:i32,list:bool,visible:bool,enabled:bool,expected_label:&str,actual_label:&str)->bool{
    same_process(expected,pid)&&list&&visible&&enabled&&expected_label==actual_label
}
fn selection_status(before:bool,after:bool)->Option<&'static str>{
    if before!=after{None}else if after{Some("selected")}else{Some("not_selected")}
}
struct MenuReader<'a>{automation:&'a IUIAutomation,guard:&'a WindowGuard,label:&'a str}
impl MenuReader<'_>{
    fn sample(&self,trace:&mut Trace)->Result<()>{
        let g=self.guard;
        let item=trace.read(g,"menu.GetFocusedElement",||unsafe{self.automation.GetFocusedElement()})?;
        let pid=trace.read(g,"menu.Item.ProcessId",||unsafe{item.CurrentProcessId()})?;
        if !same_process(g.identity.1,pid){return Err("focused element belongs to another process".into());}
        let list_item=trace.read(g,"menu.Item.ControlType",||unsafe{item.CurrentControlType()})?==UIA_ListItemControlTypeId;
        if !list_item{return Err("focused element is not a list item; no fallback search".into());}
        let focused=trace.read(g,"menu.Item.HasKeyboardFocus",||unsafe{item.CurrentHasKeyboardFocus()})?.as_bool();
        let visible=!trace.read(g,"menu.Item.IsOffscreen",||unsafe{item.CurrentIsOffscreen()})?.as_bool();
        let enabled=trace.read(g,"menu.Item.IsEnabled",||unsafe{item.CurrentIsEnabled()})?.as_bool();
        if !item_ready(g.identity.1,pid,list_item,focused,visible,enabled){return Err("menu item guard failed".into());}
        let pattern=trace.read(g,"menu.GetCurrentPattern.SelectionItem",||unsafe{item.GetCurrentPattern(UIA_SelectionItemPatternId)})?;
        let pattern=trace.read(g,"menu.Cast.SelectionItem",||pattern.cast::<IUIAutomationSelectionItemPattern>())?;
        let container=trace.read(g,"menu.CurrentSelectionContainer",||unsafe{pattern.CurrentSelectionContainer()})?;
        let container_pid=trace.read(g,"menu.Container.ProcessId",||unsafe{container.CurrentProcessId()})?;
        if !same_process(g.identity.1,container_pid){return Err("selection container belongs to another process".into());}
        let list=trace.read(g,"menu.Container.ControlType",||unsafe{container.CurrentControlType()})?==UIA_ListControlTypeId;
        let visible=!trace.read(g,"menu.Container.IsOffscreen",||unsafe{container.CurrentIsOffscreen()})?.as_bool();
        let enabled=trace.read(g,"menu.Container.IsEnabled",||unsafe{container.CurrentIsEnabled()})?.as_bool();
        let label=trace.read(g,"menu.Container.Name",||unsafe{container.CurrentName()})?.to_string();
        if !container_ready(g.identity.1,container_pid,list,visible,enabled,self.label,&label){
            return Err("selection container guard failed".into());
        }
        let selection=trace.read(g,"menu.GetCurrentPattern.Selection",||unsafe{container.GetCurrentPattern(UIA_SelectionPatternId)})?;
        let _selection=trace.read(g,"menu.Cast.Selection",||selection.cast::<IUIAutomationSelectionPattern>())?;
        let selected=trace.read(g,"menu.CurrentIsSelected",||unsafe{pattern.CurrentIsSelected()})?.as_bool();
        let current=trace.read(g,"menu.GetFocusedElement.Recheck",||unsafe{self.automation.GetFocusedElement()})?;
        let same=trace.read(g,"menu.CompareElements.Item",||unsafe{self.automation.CompareElements(&item,&current)})?.as_bool();
        if !same{return Err("focused menu item changed during sample".into());}
        let current_container=trace.read(g,"menu.CurrentSelectionContainer.Recheck",||unsafe{pattern.CurrentSelectionContainer()})?;
        let same=trace.read(g,"menu.CompareElements.Container",||unsafe{self.automation.CompareElements(&container,&current_container)})?.as_bool();
        if !same{return Err("menu container changed during sample".into());}
        let current_label=trace.read(g,"menu.Container.Name.Recheck",||unsafe{current_container.CurrentName()})?.to_string();
        if current_label!=self.label{return Err("menu label changed during sample".into());}
        let selected_again=trace.read(g,"menu.CurrentIsSelected.Recheck",||unsafe{pattern.CurrentIsSelected()})?.as_bool();
        let status=selection_status(selected,selected_again).ok_or("menu selection changed during sample")?;
        if !trace.read(g,"menu.Item.HasKeyboardFocus.Recheck",||unsafe{item.CurrentHasKeyboardFocus()})?.as_bool(){
            return Err("menu focus changed during sample".into());
        }
        trace.event("menu.sample",status,None)
    }
}
pub(super) fn run(args:impl IntoIterator<Item=String>)->Result<()>{
    let options=parse(args)?;
    eprintln!("READ ONLY native menu diagnostic. Stop other Companion sessions and probes. Within 5 seconds open the configured menu manually in Discord and leave one list item focused. Do not submit anything.");
    run_diagnostic(options.seconds,|automation,guard,trace|{
        MenuReader{automation,guard,label:&options.label}.sample(trace)
    })
}
#[cfg(test)]
mod tests{
    use super::*;
    fn options(args:&[&str])->Result<Options>{parse(args.iter().map(|s|s.to_string()))}
    #[test]fn menu_options_are_strict(){
        assert_eq!(options(&["--menu-label","local"]).unwrap(),Options{label:"local".into(),seconds:30});
        for args in [vec![],vec!["--menu-label",""],vec!["--menu-label","local","--send-once"],vec!["--menu-label","local","--seconds","121"],vec!["--menu-label","local","--menu-label","other"]]{
            assert!(options(&args).is_err());
        }
    }
    #[test]fn focused_item_requires_all_guards(){
        assert!(item_ready(42,42,true,true,true,true));
        assert!(!item_ready(42,43,true,true,true,true));
        assert!(!item_ready(42,42,false,true,true,true));
        assert!(!item_ready(42,42,true,false,true,true));
        assert!(!item_ready(42,42,true,true,false,true));
        assert!(!item_ready(42,42,true,true,true,false));
    }
    #[test]fn container_requires_exact_identity(){
        assert!(container_ready(42,42,true,true,true,"local","local"));
        assert!(!container_ready(42,43,true,true,true,"local","local"));
        assert!(!container_ready(42,42,false,true,true,"local","local"));
        assert!(!container_ready(42,42,true,false,true,"local","local"));
        assert!(!container_ready(42,42,true,true,false,"local","local"));
        assert!(!container_ready(42,42,true,true,true,"local","other"));
    }
    #[test]fn changing_selection_is_not_stable(){
        assert_eq!(selection_status(true,true),Some("selected"));
        assert_eq!(selection_status(false,false),Some("not_selected"));
        assert_eq!(selection_status(true,false),None);
        assert_eq!(selection_status(false,true),None);
    }
}
