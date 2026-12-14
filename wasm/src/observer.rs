//! Passive Gateway event validation and observation. No outgoing game requests.
use crate::core::Outcome;
use crate::ui_state::StorageStatus;
use crate::{
    Hook, VERSION, BOARD, BOARD_REJECTED, BOARD_STATUS, FRESHNESS, MODEL_CACHE,
    OBSERVATION_SPAN, OWNER_FOREIGN, OWNER_UNVERIFIED, OWNER_VERIFIED, PERSONAL,
    PLANNER, RESTORED_SKIPPED, SHOP, SHOP_EVIDENCE, SHOP_STATUS, TRACKER,
    UPDATE_IGNORED, UPDATE_ROUTED, UPDATE_UNCERTAIN, core, journal,
    planner_observe, request_live_refresh, ui_state,
};
use crate::board::{Change, Metric, Snapshot, parse_board};
use crate::core::{
    Response, StatsOwner, UpdateDecision, UpdateFacts, parse_content, parse_stats,
    select_interaction, stats_owner, stats_title,
};
use crate::economy::parse_shop;
use crate::history::{Rank, clear_exact_live};
use crate::persistence::{
    invalidate_rank, persist, persist_journal, record_rank, storage_key_present,
    sync_account, update_history,
};
use crate::sunbird::plugin::{
    gateway::Payload, host::now, json::{Kind, Value}, log::{Level, write}, storage,
};
use std::rc::Rc;

const BOT:u64=1572007031743713323;
fn named(v:&Value,key:&str)->Option<String>{v.get(key)?.text()}
fn id(v:&Value,key:&str)->Option<u64>{v.get(key)?.unsigned()}
fn embed(v:&Value,title:&str)->Option<Value>{
    v.get("embeds")?.items().into_iter().find(|e|named(e,"title").is_some_and(|t|t.contains(title)))
}
fn observe_board(v:&Value,meta:&Value,me:u64,flags:u64){
    if flags&64!=0{return;}
    let Some(message)=id(v,"id") else{return;};
    let Some(embeds)=v.get("embeds") else{return;};
    let mut recognized=embeds.items().into_iter().filter_map(|e|{
        let metric=Metric::from_title(&named(&e,"title")?)?;Some((metric,e))
    });
    let Some((metric,e))=recognized.next() else{return;};
    if recognized.next().is_some(){return;}
    let i=metric.index();
    let Some(parsed)=named(&e,"description").and_then(|d|parse_board(metric,&d)) else{
        BOARD_REJECTED.with_borrow_mut(|n|*n=n.saturating_add(1));
        // A routed, recognized bot response with invalid rows no longer
        // supports an exact personal rank. Preserve previously accepted
        // public snapshots as historical observations, not live proof.
        if message!=0{
            invalidate_rank(me,metric,message);
            PERSONAL.with_borrow_mut(|slot|{clear_exact_live(&mut slot[i],message);});
        }
        write(Level::Warn,"Snowball: invalid leaderboard rows");return;
    };
    let scores=parsed.scores;
    let time=now();
    let (change,observed_at)=BOARD.with_borrow_mut(|slot|{
        let Some(b)=slot[i].as_mut() else{return (Change::Invalid,time);};
        let initial_missing=BOARD_STATUS.with_borrow(|s|ui_state::needs_initial_storage_check(s[i]));
        if initial_missing&&storage_key_present(metric.key()){
            slot[i]=None;BOARD_STATUS.with_borrow_mut(|s|s[i]=StorageStatus::ReloadRequired);
            return (Change::Invalid,time);
        }
        let change=Rc::make_mut(b).push(Snapshot{id:message,time,scores});
        let observed_at=b.rows.last().map_or(time,|s|s.time);
        if matches!(change,Change::Added|Change::Replaced){
            let status=match storage::set(metric.key(),&b.encode()){
                Ok(())=>StorageStatus::ArchiveQueued,
                Err(_) if initial_missing=>{slot[i]=None;StorageStatus::InitialUncertain},
                Err(_)=>StorageStatus::BoardError,
            };
            BOARD_STATUS.with_borrow_mut(|s|s[i]=status);
        }
        (change,observed_at)
    });
    if matches!(change,Change::Added|Change::Replaced|Change::Duplicate){
        // A public footer belongs to its verified interaction caller, not to
        // every viewer. Top-ten membership must independently agree.
        let own=meta.get("user").and_then(|u|id(&u,"id"))==Some(me);
        let p=if own{e.get("footer").and_then(|f|named(&f,"text")).and_then(|s|parsed.personal(metric,&s,me))}else{None};
        if let Some(p)=p{
            record_rank(me,metric,&p,message,observed_at);
            PERSONAL.with_borrow_mut(|slot|slot[i]=Some(Rank{message,time:observed_at,rank:p.rank,hits:p.hits}));
        }else{
            // Same-message edits can invalidate an old rank even if the
            // numeric position totals were unchanged.
            if own||matches!(change,Change::Replaced|Change::Duplicate){
                invalidate_rank(me,metric,message);
                PERSONAL.with_borrow_mut(|slot|{
                    if own{slot[i]=None;}else{clear_exact_live(&mut slot[i],message);}
                });
            }
        }
    }
    if matches!(change,Change::Added|Change::Replaced){write(Level::Info,&format!("Snowball: {} leaderboard snapshot accepted",metric.label()));}
}
// Select one exact stats embed; the same resource supplies subject and fields.
fn stats_embed(v:&Value)->Option<Value>{
    let mut matches=v.get("embeds")?.items().into_iter()
        .filter(|e|named(e,"title").is_some_and(|t|stats_title(&t)));
    let e=matches.next()?;
    if matches.next().is_some(){return None;}
    Some(e)
}
fn verify_stats_owner(v:&Value,e:Option<&Value>,me:u64)->StatsOwner{
    let description=e.and_then(|e|named(e,"description"));
    let mut targets=Vec::new();
    for field in ["interaction_metadata","interaction"]{
        if let Some(target)=v.get(field).and_then(|m|m.get("target_user")){
            // Null/absent does not establish a subject. Non-null malformed
            // values do not silently become absent.
            let parsed=match target.kind(){
                Kind::Null=>continue,
                Kind::Object=>id(&target,"id"),
                Kind::Text|Kind::Number=>target.unsigned(),
                _=>None,
            };
            targets.push(parsed);
        }
    }
    stats_owner(me,description.as_deref(),&targets)
}
fn response(v:&Value,command:&str,stats:Option<&Value>)->Response{
    match command {
        "stats"=>{
            let Some(e)=stats else{return Response::Invalid("missing stats embed");};
            let Some(f)=e.get("fields") else{return Response::Invalid("missing stats fields");};
            let fields:Option<Vec<_>>=f.items().iter().map(|x|Some((named(x,"name")?,named(x,"value")?))).collect();
            let Some(fields)=fields else{return Response::Invalid("stats field name/value missing");};
            match parse_stats(&fields) {
                Ok(s)=>Response::Stats(s),
                Err(field)=>{
                    // Fixed schema labels only, not account IDs, raw messages or personal values.
                    write(Level::Warn,&format!("Snowball {VERSION}: invalid stats field: {field}"));
                    Response::Invalid(field)
                }
            }
        }
        "upgrade"=>{
            // Select the first matching shop embed once; reuse that resource.
            // Non-shop upgrade replies still use the ordinary content parser.
            let Some(e)=embed(v,"Upgrade Shop") else{
                return parse_content(command,&named(v,"content").unwrap_or_default());
            };
            let fields:Option<Vec<_>>=e.get("fields").map(|f|f.items()).and_then(|f|f.iter().map(|x|Some((named(x,"name")?,named(x,"value")?))).collect());
            let footer=e.get("footer").and_then(|f|named(&f,"text"));
            match fields.zip(footer).and_then(|(f,footer)|parse_shop(&f,&footer)){
                Some(s)=>Response::ShopQuote(s),
                None=>Response::Invalid("invalid shop; refresh stats and shop"),
            }
        },
        _=>parse_content(command,&named(v,"content").unwrap_or_default()),
    }
}
// These values belong to this synchronous callback only. Never reuse
// interaction identity across messages or infer a missing update field.
#[derive(Clone,Copy)]
struct UpdateIdentity{message:u64,caller:Option<u64>,key:Option<u64>}
struct RoutedUpdate{meta:Value,command:String,flags:u64,identity:UpdateIdentity}
fn interaction_context(v:&Value)->(Option<Value>,Option<String>){
    select_interaction(v.get("interaction_metadata"),||v.get("interaction"),|m|named(m,"name"))
}
fn gate_update(v:&Value,me:u64)->Option<RoutedUpdate>{
    let message=id(v,"id").filter(|n|*n!=0)?;
    let known=TRACKER.with_borrow(|t|t.knows_message(message));
    let author=v.get("author").and_then(|a|id(&a,"id"));
    if !known&&author!=Some(BOT){return None;}
    let (meta,command)=interaction_context(v);
    let caller=meta.as_ref().and_then(|m|m.get("user")).and_then(|u|id(&u,"id"));
    let key=meta.as_ref().and_then(|m|id(m,"id")).filter(|n|*n!=0);
    let flags=id(v,"flags");
    let content=v.get("content");
    let embeds=v.get("embeds");
    let body_touched=content.is_some()||embeds.is_some();
    let (has_content,nonempty_content)={
        let text=content.as_ref().and_then(|c|c.text());
        (text.is_some(),text.as_ref().is_some_and(|s|!s.trim().is_empty()))
    };
    let has_embeds=embeds.is_some();
    let facts=UpdateFacts{known,bot_author:author==Some(BOT),own_caller:caller==Some(me),
        has_key:key.is_some(),command:command.as_deref(),flags,body_touched,has_content,
        nonempty_content,has_embeds};
    match facts.decision(){
        UpdateDecision::Route=>{
            UPDATE_ROUTED.set(UPDATE_ROUTED.get().saturating_add(1));
            // Route guarantees a named interaction and flags. Personal routes
            // also guarantee own caller and a nonzero interaction key.
            Some(RoutedUpdate{meta:meta?,command:command?,flags:flags?,
                identity:UpdateIdentity{message,caller,key}})
        }
        UpdateDecision::Ignore=>{
            UPDATE_IGNORED.set(UPDATE_IGNORED.get().saturating_add(1));None
        }
        UpdateDecision::Uncertain=>{
            if TRACKER.with_borrow_mut(|t|t.note_partial_update(message)){
                UPDATE_UNCERTAIN.set(UPDATE_UNCERTAIN.get().saturating_add(1));
                SHOP.set(None);MODEL_CACHE.set(None);PLANNER.with_borrow_mut(|w|w.clear());SHOP_STATUS.set("State stale; refresh stats and shop");
                write(Level::Warn,"Snowball Lab: incomplete update to known response; refresh stats");
                request_live_refresh();
            }
            None
        }
    }
}
pub(super) fn observe(tag:Hook,payload:&Payload){
    let Some(me)=sync_account() else{return;};
    let v=payload.json();
    if !core::game_channel(id(&v,"channel_id")){return;}
    let (meta,command,flags,update)=if tag==Hook::MessageUpdate{
        let Some(routed)=gate_update(&v,me) else{return;};
        (routed.meta,routed.command,routed.flags,Some(routed.identity))
    }else{
        if v.get("author").and_then(|a|id(&a,"id"))!=Some(BOT){return;}
        let (Some(meta),Some(command))=interaction_context(&v) else{return;};
        let Some(flags)=id(&v,"flags") else{return;};
        (meta,command,flags,None)
    };
    if command=="leaderboard"{observe_board(&v,&meta,me,flags);return;}
    if !matches!(command.as_str(),"stats"|"collect"|"throw"|"upgrade"){return;}
    let caller=match update{Some(u)=>u.caller,None=>meta.get("user").and_then(|u|id(&u,"id"))};
    if caller!=Some(me){return;}
    if command!="throw" && flags&64==0{return;}
    let message=match update{
        Some(u)=>u.message,
        None=>{let Some(message)=id(&v,"id").filter(|n|*n!=0) else{return;};message}
    };
    if TRACKER.with_borrow(|t|t.predates_saved(message)){
        RESTORED_SKIPPED.set(RESTORED_SKIPPED.get().saturating_add(1));return;
    }
    let stats=if command=="stats"{
        let e=stats_embed(&v);
        let owner=verify_stats_owner(&v,e.as_ref(),me);
        match owner{
            StatsOwner::Verified=>OWNER_VERIFIED.set(OWNER_VERIFIED.get().saturating_add(1)),
            StatsOwner::Foreign=>OWNER_FOREIGN.set(OWNER_FOREIGN.get().saturating_add(1)),
            StatsOwner::Unverified=>OWNER_UNVERIFIED.set(OWNER_UNVERIFIED.get().saturating_add(1)),
        }
        if owner!=StatsOwner::Verified{
            if TRACKER.with_borrow_mut(|t|t.note_stats_owner_conflict(message)){
                SHOP.set(None);MODEL_CACHE.set(None);PLANNER.with_borrow_mut(|w|w.clear());SHOP_STATUS.set("State stale; refresh stats and shop");
                request_live_refresh();
            }
            write(Level::Info,if owner==StatsOwner::Foreign{"Snowball Lab: foreign stats subject ignored"}else{"Snowball Lab: unverified stats subject ignored"});
            return;
        }
        e
    }else{None};
    // CREATE retains its original missing-key fallback, including passing a
    // present zero key through to Tracker rejection. UPDATE never falls back
    // on a second lookup; its personal routes already require a nonzero key.
    let key=match update{Some(u)=>u.key,None=>id(&meta,"id")}.unwrap_or(message);
    let result=response(&v,&command,stats.as_ref());
    let event=if let Response::Purchase(p)=&result{
        TRACKER.with_borrow(|t|t.state.as_ref().and_then(|s|s.coins.checked_sub(p.balance)))
            .filter(|cost|*cost>0).and_then(|cost|u8::try_from(p.index).ok().map(|index|journal::Event::Purchase{index,cost}))
    }else{journal::Event::from_response(&result,&command)};
    let is_purchase=matches!(&result,Response::Purchase(_));
    let needs_quote=is_purchase||matches!(&result,Response::InsufficientCoins{..});
    let quote=if let Response::ShopQuote(s)=&result{Some(s.clone())}else{None};
    let had_quote=quote.is_some();
    let stale_before=TRACKER.with_borrow(|t|t.stale);
    let outcome=TRACKER.with_borrow_mut(|t|{
        if needs_quote{SHOP.with_borrow(|q|t.apply_with_shop(message,key,result,q.as_ref()))}
        else{t.apply(message,key,result)}
    });
    if is_purchase&&outcome==Outcome::EventAccepted{
        SHOP.set(None);MODEL_CACHE.set(None);SHOP_STATUS.set("Purchase verified; refresh shop for next quote");
    }
    if outcome==Outcome::ShopObserved {
        if let Some(q)=quote{
            // The legacy quote slot still follows the original validation
            // rules. The reference models retain a separate conflict latch.
            let mut evidence=SHOP_EVIDENCE.get();
            TRACKER.with_borrow(|t|evidence.observe(t.state.as_ref().filter(|_|t.stale.is_none()),&q));
            SHOP_EVIDENCE.set(evidence);
            let valid=TRACKER.with_borrow(|t|t.stale.is_none()&&t.state.as_ref().is_some_and(|s|q.input(s).is_some()&&q.coins==s.coins));
            if valid{update_history(me,|h|h.observe_shop(&q,message,now()));}
            SHOP.set(if valid{Some(q)}else{None});
            SHOP_STATUS.set(if valid{"Validated shop quote"}else{"Shop differs from stats; refresh both"});
            // Identical validated model inputs can reuse results; changed
            // input (including coins/inventory/offers) misses the cache.
            if !valid{MODEL_CACHE.set(None);PLANNER.with_borrow_mut(|w|w.clear());}
        }
    }
    if TRACKER.with_borrow(|t|t.stale.is_some()) {
        SHOP.set(None);MODEL_CACHE.set(None);PLANNER.with_borrow_mut(|w|w.clear());SHOP_STATUS.set("State stale; refresh stats and shop");
    }else if outcome==Outcome::StatsAccepted{
        let valid=SHOP.with_borrow(|q|q.as_ref().is_some_and(|q|TRACKER.with_borrow(|t|t.state.as_ref().is_some_and(|s|q.input(s).is_some()))));
        if !valid{SHOP.set(None);MODEL_CACHE.set(None);SHOP_STATUS.set("Waiting for fresh shop");}
    }
    let receipt=now();
    if outcome.accepted(){
        let mut freshness=FRESHNESS.get();freshness.observe(outcome,receipt);FRESHNESS.set(freshness);
        let mut span=OBSERVATION_SPAN.get();
        span.observe(TRACKER.with_borrow(|t|t.segment),outcome,receipt);
        OBSERVATION_SPAN.set(span);
        persist(me,message,receipt);
    }
    if let Some(event)=event{persist_journal(me,event,outcome,message,receipt);}
    planner_observe();
    let stale_changed=TRACKER.with_borrow(|t|t.stale)!=stale_before;
    if ui_state::live_observation(outcome,stale_changed,had_quote){request_live_refresh();}
    if outcome!=Outcome::Duplicate {write(Level::Info,&format!("Snowball {VERSION}: {command}: {}",outcome.label()));}
}
