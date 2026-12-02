//! Explicit, one-shot transport experiment. No automatic retries or loop.
use crate::automation::Action;
fn fresh_nonce(previous:u64,now_ms:u64)->Option<u64>{
    let millis=now_ms.checked_sub(1_420_070_400_000)?;
    if millis>u64::MAX>>22{return None;}
    let n=(millis<<22)|((previous.wrapping_add(1))&((1<<22)-1));
    (n>previous).then_some(n)
}
fn matches_delta(action:Action,before:u32,after:u32,capacity:u32)->bool{
    before<=capacity&&after<=capacity&&match action{
        Action::Collect=>after>before,Action::Throw=>before.checked_sub(1)==Some(after),
    }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum ManualOutcome{Ignore,Accepted,Retry,Recover}
fn manual_outcome(outcome:&str,valid:bool)->ManualOutcome{
    if matches!(outcome,"duplicate"|"ignored old response"){return ManualOutcome::Ignore;}
    if !valid{return ManualOutcome::Recover;}
    match outcome{
        "event accepted"=>ManualOutcome::Accepted,
        "cooldown; unchanged"|"empty; unchanged"=>ManualOutcome::Retry,
        _=>ManualOutcome::Recover,
    }
}
#[derive(Default)]
struct ProbeTrace {
    requests:u32, gateway:u32, observations:u32,
    last_request:&'static str, last_observation:String,
}
impl ProbeTrace{
    fn request(&mut self,reason:&'static str){
        self.requests=self.requests.saturating_add(1);self.last_request=reason;
    }
    fn observation(&mut self,command:&str,outcome:&str){
        self.observations=self.observations.saturating_add(1);
        self.last_observation=format!("{command}: {outcome}");
    }
}
fn same_attempt(wanted:Action,existing:Option<(Action,u64)>,now:u64)->bool{
    existing.is_some_and(|(a,until)|a==wanted&&now<=until)
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn nonce_is_new_and_time_bounded(){
        let ms=1_800_000_000_000;
        let old=((ms-1-1_420_070_400_000)<<22)|17;
        let n=fresh_nonce(old,ms).unwrap();
        assert!(n>old);assert_eq!(n>>22,ms-1_420_070_400_000);
        assert!(fresh_nonce(n,ms-1).is_none());
        assert!(fresh_nonce(0,0).is_none());
        assert!(fresh_nonce(0,u64::MAX).is_none());
    }
    #[test]fn manual_outcomes_distinguish_retries_from_stale(){
        assert_eq!(manual_outcome("cooldown; unchanged",true),ManualOutcome::Retry);
        assert_eq!(manual_outcome("empty; unchanged",true),ManualOutcome::Retry);
        assert_eq!(manual_outcome("event accepted",true),ManualOutcome::Accepted);
        assert_eq!(manual_outcome("event accepted",false),ManualOutcome::Recover);
        assert_eq!(manual_outcome("collection inventory mismatch",false),ManualOutcome::Recover);
        assert_eq!(manual_outcome("ignored old response",true),ManualOutcome::Ignore);
        assert_eq!(manual_outcome("duplicate",true),ManualOutcome::Ignore);
    }
    #[test]fn repeated_arm_preserves_only_same_unexpired_attempt(){
        assert!(same_attempt(Action::Collect,Some((Action::Collect,100)),100));
        assert!(!same_attempt(Action::Collect,Some((Action::Collect,100)),101));
        assert!(!same_attempt(Action::Throw,Some((Action::Collect,100)),99));
        assert!(!same_attempt(Action::Collect,None,99));
    }
    #[test]fn diagnostic_counts_keep_request_and_observation_separate(){
        let mut t=ProbeTrace::default();
        t.request("Non-JSON body");t.observation("collect","event accepted");
        assert_eq!((t.requests,t.gateway,t.observations),(1,0,1));
        assert_eq!(t.last_request,"Non-JSON body");
        assert_eq!(t.last_observation,"collect: event accepted");
    }
    #[test]fn only_expected_inventory_changes_match(){
        assert!(matches_delta(Action::Collect,2,5,5));
        assert!(!matches_delta(Action::Collect,5,5,5));
        assert!(!matches_delta(Action::Collect,2,6,5));
        assert!(matches_delta(Action::Throw,2,1,5));
        assert!(!matches_delta(Action::Throw,2,0,5));
        assert!(!matches_delta(Action::Throw,0,0,5));
    }
}
#[cfg(not(test))]
mod live{
    use super::*;
    use crate::{Hook,Node,TextStyle,Component,TRACKER,PAGE,CHANNEL,BOT,ICE,GOLD,
        id,named,node,button,text,row,divider,update,current_user,now};
    use crate::sunbird::plugin::{
        discord::{Request,Method,Route,Endpoint,Pattern,Interceptor},
        discord_write::{self,Write,WriteMethod},
        entities::Body,host::sleep,json::Value,
    };
    use crate::exports::sunbird::plugin::discord_write_handler::RequestVerdict;
    use std::cell::{Cell,RefCell};
    const WINDOW:u64=120_000;
    const RESPONSE_WAIT:u32=15_000;
    struct Capture{action:Action,body:String,nonce:u64,until:u64,ready_at:Option<u64>}
    struct Pending{generation:u64,action:Action,nonce:u64,before:u32,capacity:u32,
        http:Option<u16>,observed:Option<bool>}
    #[derive(Default)]
    struct State{generation:u64,account:Option<u64>,armed:Option<(Action,u64)>,
        capture:Option<Capture>,pending:Option<Pending>,status:String}
    thread_local!{
        static STATE:RefCell<State>=RefCell::new(State::default());
        static TRACE:RefCell<ProbeTrace>=RefCell::new(ProbeTrace::default());
        static DIRTY:Cell<bool>=const{Cell::new(false)};
        static WATCH:RefCell<Option<Interceptor>>=const{RefCell::new(None)};
    }
    fn reset(s:&mut State,status:&str){
        let generation=s.generation.wrapping_add(1);
        *s=State{generation,status:status.to_owned(),..State::default()};
    }
    pub fn clear(reason:&str){
        STATE.with_borrow_mut(|s|reset(s,reason));
        TRACE.set(ProbeTrace::default());DIRTY.set(true);
    }
    fn active()->bool{STATE.with_borrow(|s|s.armed.is_some()||s.capture.is_some()||s.pending.is_some())}
    fn request_seen(reason:&'static str){TRACE.with_borrow_mut(|t|t.request(reason));DIRTY.set(true);}
    fn request_result(reason:&'static str){TRACE.with_borrow_mut(|t|t.last_request=reason);DIRTY.set(true);}
    pub fn gateway_seen(){
        if active(){TRACE.with_borrow_mut(|t|t.gateway=t.gateway.saturating_add(1));DIRTY.set(true);}
    }
    pub fn refresh_if_dirty(){
        if DIRTY.get()&&PAGE.with_borrow(|p|p.as_ref().is_some_and(|p|p.screen==Hook::Automation)){
            if update(Hook::Automation).is_ok(){DIRTY.set(false);}
        }
    }
    pub fn diagnostics(root:&Node)->Result<(),String>{
        TRACE.with_borrow(|t|->Result<(),String>{
            text(root,&format!("Probe · request callbacks {} · bot gateway events {} · tracker observations {}",t.requests,t.gateway,t.observations),TextStyle::Muted,None)?;
            text(root,&format!("Last request check: {}",if t.last_request.is_empty(){"none"}else{t.last_request}),TextStyle::Muted,None)?;
            text(root,&format!("Last tracker outcome: {}",if t.last_observation.is_empty(){"none"}else{&t.last_observation}),TextStyle::Muted,None)
        })
    }
    fn name(a:Action)->&'static str{match a{Action::Collect=>"collect",Action::Throw=>"throw"}}
    fn action(v:&Value)->Option<Action>{
        let d=v.get("data")?;
        match named(&d,"name")?.as_str(){
            "collect"=>Some(Action::Collect),"throw"=>Some(Action::Throw),_=>None,
        }
    }
    pub fn install(){
        let route=Route{method:Some(Method::Post),endpoint:Endpoint::Path(Pattern{
            prefix:"/interactions".to_owned(),suffix:None,
        })};
        WATCH.set(Some(discord_write::intercept_requests(Hook::ProbeRequest.into(),&route)));
    }
    pub fn arm(a:Action){
        let me=current_user();let timestamp=now();
        let (valid,reason)=TRACKER.with_borrow(|t|(t.stale.is_none()&&t.state.is_some(),t.stale));
        STATE.with_borrow_mut(|s|{
            if s.pending.is_some(){return;}
            if s.account==me&&me.is_some()&&valid&&(
                same_attempt(a,s.armed,timestamp)||same_attempt(a,s.capture.as_ref().map(|c|(c.action,c.until)),timestamp)
            ){return;}
            reset(s,"");TRACE.set(ProbeTrace::default());DIRTY.set(true);
            if me.is_none()||!valid{
                s.status=format!("Fresh self /stats required: {}",reason.unwrap_or("no current account or snapshot"));
                return;
            }
            s.account=me;s.armed=Some((a,timestamp.saturating_add(WINDOW)));
            s.status=format!("Armed: manually run /{} once, then Refresh",name(a));
        });
    }
    pub fn request(request:&Request,body:&Body)->RequestVerdict{
        // Never modify, block, persist or log the client's request.
        if !active(){return RequestVerdict::Keep;}
        request_seen("Callback entered");
        if !matches!(request.method,Method::Post)||request.path.split('?').next()!=Some("/interactions"){
            request_result("Unexpected method or path");return RequestVerdict::Keep;
        }
        let Some(v)=body.json() else{request_result("Body not JSON");return RequestVerdict::Keep;};
        if id(&v,"channel_id")!=Some(CHANNEL){request_result("Channel missing or differs");return RequestVerdict::Keep;}
        if id(&v,"application_id")!=Some(BOT){request_result("Application missing or differs");return RequestVerdict::Keep;}
        if id(&v,"type")!=Some(2){request_result("Not an application command");return RequestVerdict::Keep;}
        let Some(a)=action(&v) else{request_result("Not collect/throw");return RequestVerdict::Keep;};
        let nonce=id(&v,"nonce");let timestamp=now();
        STATE.with_borrow_mut(|s|{
            if s.account!=current_user(){request_result("Account changed");reset(s,"Account changed");return;}
            if let Some(p)=&s.pending{
                request_result("Request while send pending");
                if nonce!=Some(p.nonce){s.status="Concurrent command; outcome uncertain; refresh stats".to_owned();if let Some(p)=s.pending.as_mut(){p.observed=Some(false);}}
                return;
            }
            if s.capture.is_some(){request_result("Another command invalidated capture");reset(s,"Another manual command invalidated the template");return;}
            let Some((wanted,until))=s.armed else{return;};
            if timestamp>until||a!=wanted{request_result("Wrong action or expired");reset(s,"Wrong command or capture expired; arm again");return;}
            let Some(nonce)=nonce.filter(|n|*n>0) else{request_result("Nonce missing or invalid");reset(s,"No usable request nonce; not captured");return;};
            let Some(d)=v.get("data") else{return;};
            if id(&d,"id").filter(|n|*n>0).is_none()||id(&d,"version").filter(|n|*n>0).is_none()
                ||named(&v,"session_id").filter(|x|!x.is_empty()).is_none(){
                request_result("Command metadata/session missing");reset(s,"Command metadata/session missing; not captured");return;
            }
            let allowed=["type","application_id","guild_id","channel_id","session_id","data","nonce","analytics_location"];
            if v.entries().iter().any(|(k,_)|!allowed.contains(&k.as_str())){request_result("Unexpected request fields");reset(s,"Unexpected request fields; not captured");return;}
            s.armed=None;s.capture=Some(Capture{action:a,body:v.to_text(),nonce,until:timestamp.saturating_add(WINDOW),ready_at:None});
            request_result("Template captured");
            s.status=format!("Captured /{}; waiting for manual result",name(a));
        });
        RequestVerdict::Keep
    }
    pub fn observed(command:&str,outcome:&str){
        if active(){
            TRACE.with_borrow_mut(|t|t.observation(command,outcome));DIRTY.set(true);
        }
        if matches!(outcome,"duplicate"|"ignored old response"){return;}
        let timestamp=now();
        let (balls,capacity,cooldown,valid)=TRACKER.with_borrow(|t|{
            t.state.as_ref().map(|x|(x.balls,x.capacity,x.cooldown,t.stale.is_none())).unwrap_or((0,0,0,false))
        });
        STATE.with_borrow_mut(|s|{
            if let Some(p)=s.pending.as_mut(){
                if command!=name(p.action){
                    if matches!(command,"collect"|"throw"|"stats"|"upgrade"){p.observed=Some(false);}
                }else if p.observed.is_none(){
                    p.observed=Some(outcome=="event accepted"&&valid&&capacity==p.capacity&&matches_delta(p.action,p.before,balls,capacity));
                }else{p.observed=Some(false);}
                if p.http.is_some()&&p.observed.is_some(){finish(s);}
                return;
            }
            if s.capture.is_none(){
                if let Some((wanted,_))=s.armed{
                    if command==name(wanted){
                        s.status=format!("Manual /{}: {outcome}; request template not captured. Check transport diagnostics.",name(wanted));
                    }
                }
                return;
            }
            let Some(c)=s.capture.as_mut() else{return;};
            if command!=name(c.action){
                if matches!(command,"collect"|"throw"|"stats"|"upgrade"){reset(s,"Source changed; arm again");}return;
            }
            if c.ready_at.is_some(){reset(s,"Additional observation invalidated the template");return;}
            match manual_outcome(outcome,valid){
                ManualOutcome::Ignore=>return,
                ManualOutcome::Accepted=>{},
                ManualOutcome::Retry=>{
                    let a=c.action;
                    s.capture=None;
                    s.armed=Some((a,timestamp.saturating_add(WINDOW)));
                    s.status=format!("Manual /{}: {outcome}. Wait for cooldown or resolve inventory, then retry manually; no new stats needed.",name(a));
                    return;
                }
                ManualOutcome::Recover=>{
                    let reason=format!("Manual /{}: {outcome}; refresh stats and arm again",name(c.action));
                    reset(s,&reason);return;
                }
            }
            let wait=match c.action{Action::Collect=>u64::from(cooldown).saturating_mul(1000),Action::Throw=>5000};
            c.ready_at=Some(timestamp.saturating_add(wait));
            s.status=format!("Manual /{} accepted; wait {}s, then test once",name(c.action),wait/1000);
        });
    }
    fn finish(s:&mut State){
        let Some(p)=s.pending.take() else{return;};
        s.status=match (p.http,p.observed){
            (Some(code),Some(true)) if (200..300).contains(&code)=>format!("HTTP {code}; matching Tracker update (not nonce-correlated)"),
            (Some(code),Some(false))=>format!("HTTP {code}; no valid matching inventory change; refresh stats"),
            (Some(code),_)=>format!("HTTP {code}; game outcome uncertain; refresh stats"),
            _=>"No transport confirmation; refresh stats".to_owned(),
        };
    }
    fn refresh(){
        if PAGE.with_borrow(|p|p.as_ref().is_some_and(|p|p.screen==Hook::Automation)){let _=update(Hook::Automation);}
    }
    pub async fn send_once(){
        let timestamp=now();let me=current_user();
        let tracked=TRACKER.with_borrow(|t|if t.stale.is_none(){t.state.as_ref().map(|x|(x.balls,x.capacity))}else{None});
        let prepared=STATE.with_borrow_mut(|s|{
            if s.pending.is_some(){return None;}
            let Some((balls,capacity))=tracked else{reset(s,"Fresh self /stats required");return None;};
            if s.account!=me||me.is_none(){reset(s,"Account changed");return None;}
            let Some(c)=s.capture.as_ref() else{return None;};
            if timestamp>c.until{reset(s,"Template expired; arm again");return None;}
            if !c.ready_at.is_some_and(|t|timestamp>=t){s.status="Wait for accepted manual result and cooldown; Refresh".to_owned();return None;}
            if match c.action{Action::Collect=>balls>=capacity,Action::Throw=>balls==0}{
                s.status="Inventory does not permit this action".to_owned();return None;
            }
            let c=s.capture.take().unwrap();
            let Some(nonce)=fresh_nonce(c.nonce,timestamp) else{reset(s,"Unable to generate fresh nonce");return None;};
            let Some(v)=Value::parse(&c.body) else{reset(s,"Template decode failed");return None;};
            if !v.set("nonce",&format!("\"{nonce}\"")){reset(s,"Template nonce update failed");return None;}
            let generation=s.generation;
            s.pending=Some(Pending{generation,action:c.action,nonce,before:balls,capacity,http:None,observed:None});
            s.status=format!("Sending /{} once; no retries",name(c.action));
            Some((generation,v.to_text()))
        });
        refresh();
        let Some((generation,body))=prepared else{return;};
        let result=discord_write::send(Write{method:WriteMethod::Post,path:"/interactions".to_owned(),body:Some(body)}).await;
        STATE.with_borrow_mut(|s|{
            let Some(p)=s.pending.as_mut().filter(|p|p.generation==generation) else{return;};
            match result{
                Ok(r)=>{
                    p.http=Some(r.status);
                    if !(200..300).contains(&r.status)||p.observed.is_some(){finish(s);}
                    else{s.status=format!("HTTP {}; awaiting game observation",r.status);}
                }
                Err(_)=>{s.pending=None;s.status="Transport error; outcome uncertain; refresh stats".to_owned();}
            }
        });
        refresh();
        if !STATE.with_borrow(|s|s.pending.as_ref().is_some_and(|p|p.generation==generation)){return;}
        sleep(RESPONSE_WAIT).await;
        STATE.with_borrow_mut(|s|{
            if s.pending.as_ref().is_some_and(|p|p.generation==generation){
                s.pending=None;s.status="Game response timeout; outcome uncertain; refresh stats".to_owned();
            }
        });
        refresh();
    }
    pub fn view(root:&Node)->Result<(),String>{
        text(root,"Transport experiment · one action",TextStyle::Heading,Some(ICE))?;
        text(root,"Authorized testing only. One command per attempt; no automatic retries.",TextStyle::Muted,None)?;
        let controls=row()?;
        STATE.with_borrow(|s|->Result<(),String>{
            let pending=s.pending.is_some();
            let timestamp=now();
            let selected=s.armed.or_else(||s.capture.as_ref().map(|c|(c.action,c.until)));
            let awaiting=s.armed.filter(|(_,until)|timestamp<=*until);
            let captured=s.capture.as_ref().filter(|c|timestamp<=c.until);
            let phase=if pending{"Sending or waiting for response"}
                else if captured.is_some_and(|c|c.ready_at.is_some()){"Manual response accepted"}
                else if captured.is_some(){"Request captured; waiting for response"}
                else if awaiting.is_some(){"Waiting for manual command"}
                else if selected.is_some(){"Attempt expired"}
                else{"No active attempt"};
            text(root,phase,TextStyle::Heading,Some(ICE))?;
            if let Some((a,_))=awaiting{
                text(root,&format!("Run /{} once in the game channel. Do not press Arm again.",name(a)),TextStyle::Body,None)?;
            }
            if let Some(c)=captured{
                if let Some(t)=c.ready_at{
                    let seconds=t.saturating_sub(timestamp).saturating_add(999)/1000;
                    text(root,&format!("Cooldown remaining: {seconds}s at last refresh. Refresh to update.",),TextStyle::Muted,None)?;
                }
            }
            for (tag,label,enabled) in [
                (Hook::ProbeCollect,"Arm /collect",!pending&&!same_attempt(Action::Collect,selected,timestamp)),
                (Hook::ProbeThrow,"Arm /throw",!pending&&!same_attempt(Action::Throw,selected,timestamp)),
                (Hook::ProbeSend,"Send captured once",!pending&&captured.is_some_and(|c|c.ready_at.is_some())),
                (Hook::ProbeClear,"Clear experiment",!pending),
            ]{
                let mut c=button(label,false);
                if let Component::Button(b)=&mut c{b.disabled=!enabled;}
                controls.insert(&node(tag,c)?,None);
            }
            text(root,if s.status.is_empty(){"No transport template captured"}else{&s.status},TextStyle::Body,Some(GOLD))?;
            Ok(())
        })?;
        root.insert(&controls,None);diagnostics(root)?;divider(root)
    }
}
#[cfg(not(test))]
pub use live::*;
