//! Passive Gateway event validation and observation. No outgoing game requests.
use crate::{account_state, public_boards, read_field, mutate_field};
use crate::core::Outcome;
use crate::ui_state::StorageStatus;
use crate::{
    Hook, VERSION, core, journal,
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
        public_boards(|owned|mutate_field(&owned.board_rejected,|n|*n=n.saturating_add(1)));
        // A routed, recognized bot response with invalid rows no longer
        // supports an exact personal rank. Preserve previously accepted
        // public snapshots as historical observations, not live proof.
        if message!=0{
            invalidate_rank(me,metric,message);
            account_state(|owned|mutate_field(&owned.data.personal,|slot|{clear_exact_live(&mut slot[i],message);}));
        }
        write(Level::Warn,"Snowball: invalid leaderboard rows");return;
    };
    let scores=parsed.scores;
    let time=now();
    let (change,observed_at)=public_boards(|owned|mutate_field(&owned.board,|slot|{
        let Some(b)=slot[i].as_mut() else{return (Change::Invalid,time);};
        let initial_missing=public_boards(|owned|read_field(&owned.board_status,|s|ui_state::needs_initial_storage_check(s[i])));
        if initial_missing&&storage_key_present(metric.key()){
            slot[i]=None;public_boards(|owned|mutate_field(&owned.board_status,|s|s[i]=StorageStatus::ReloadRequired));
            return (Change::Invalid,time);
        }
        let change=Rc::make_mut(b).push(Snapshot{id:message,time,scores});
        let observed_at=b.rows.last().map_or(time,|s|s.time);
        if matches!(change,Change::Added|Change::Replaced){
            let (status,retain)=ui_state::storage_write_decision(initial_missing,storage::set(metric.key(),&b.encode()).is_ok(),StorageStatus::ArchiveQueued,StorageStatus::BoardError);
            if !retain{slot[i]=None;}
            public_boards(|owned|mutate_field(&owned.board_status,|s|s[i]=status));
        }
        (change,observed_at)
    }));
    if matches!(change,Change::Added|Change::Replaced|Change::Duplicate){
        // A public footer belongs to its verified interaction caller, not to
        // every viewer. Top-ten membership must independently agree.
        let own=meta.get("user").and_then(|u|id(&u,"id"))==Some(me);
        let p=if own{e.get("footer").and_then(|f|named(&f,"text")).and_then(|s|parsed.personal(metric,&s,me))}else{None};
        if let Some(p)=p{
            record_rank(me,metric,&p,message,observed_at);
            account_state(|owned|mutate_field(&owned.data.personal,|slot|slot[i]=Some(Rank{message,time:observed_at,rank:p.rank,hits:p.hits})));
        }else{
            // Same-message edits can invalidate an old rank even if the
            // numeric position totals were unchanged.
            if own||matches!(change,Change::Replaced|Change::Duplicate){
                invalidate_rank(me,metric,message);
                account_state(|owned|mutate_field(&owned.data.personal,|slot|{
                    if own{slot[i]=None;}else{clear_exact_live(&mut slot[i],message);}
                }));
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
    let known=account_state(|owned|read_field(&owned.data.tracker,|t|t.knows_message(message)));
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
            account_state(|owned|owned.data.update_routed.set(account_state(|owned|owned.data.update_routed.get()).saturating_add(1)));
            // Route guarantees a named interaction and flags. Personal routes
            // also guarantee own caller and a nonzero interaction key.
            Some(RoutedUpdate{meta:meta?,command:command?,flags:flags?,
                identity:UpdateIdentity{message,caller,key}})
        }
        UpdateDecision::Ignore=>{
            account_state(|owned|owned.data.update_ignored.set(account_state(|owned|owned.data.update_ignored.get()).saturating_add(1)));None
        }
        UpdateDecision::Uncertain=>{
            if account_state(|owned|mutate_field(&owned.data.tracker,|t|t.note_partial_update(message))){
                account_state(|owned|owned.data.update_uncertain.set(account_state(|owned|owned.data.update_uncertain.get()).saturating_add(1)));
                account_state(|owned|*owned.data.shop.borrow_mut()=None);account_state(|owned|*owned.data.model_cache.borrow_mut()=None);account_state(|owned|mutate_field(&owned.data.planner,|w|w.clear()));account_state(|owned|*owned.data.shop_status.borrow_mut()="State stale; refresh stats and shop");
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
    if account_state(|owned|read_field(&owned.data.tracker,|t|t.predates_saved(message))){
        account_state(|owned|owned.data.restored_skipped.set(account_state(|owned|owned.data.restored_skipped.get()).saturating_add(1)));return;
    }
    let stats=if command=="stats"{
        let e=stats_embed(&v);
        let owner=verify_stats_owner(&v,e.as_ref(),me);
        match owner{
            StatsOwner::Verified=>account_state(|owned|owned.data.owner_verified.set(account_state(|owned|owned.data.owner_verified.get()).saturating_add(1))),
            StatsOwner::Foreign=>account_state(|owned|owned.data.owner_foreign.set(account_state(|owned|owned.data.owner_foreign.get()).saturating_add(1))),
            StatsOwner::Unverified=>account_state(|owned|owned.data.owner_unverified.set(account_state(|owned|owned.data.owner_unverified.get()).saturating_add(1))),
        }
        if owner!=StatsOwner::Verified{
            if account_state(|owned|mutate_field(&owned.data.tracker,|t|t.note_stats_owner_conflict(message))){
                account_state(|owned|*owned.data.shop.borrow_mut()=None);account_state(|owned|*owned.data.model_cache.borrow_mut()=None);account_state(|owned|mutate_field(&owned.data.planner,|w|w.clear()));account_state(|owned|*owned.data.shop_status.borrow_mut()="State stale; refresh stats and shop");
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
        account_state(|owned|read_field(&owned.data.tracker,|t|t.state.as_ref().and_then(|s|s.coins.checked_sub(p.balance))))
            .filter(|cost|*cost>0).and_then(|cost|u8::try_from(p.index).ok().map(|index|journal::Event::Purchase{index,cost}))
    }else{journal::Event::from_response(&result,&command)};
    let is_purchase=matches!(&result,Response::Purchase(_));
    let needs_quote=is_purchase||matches!(&result,Response::InsufficientCoins{..});
    let quote=if let Response::ShopQuote(s)=&result{Some(s.clone())}else{None};
    let had_quote=quote.is_some();
    let stale_before=account_state(|owned|read_field(&owned.data.tracker,|t|t.stale));
    let outcome=account_state(|owned|mutate_field(&owned.data.tracker,|t|{
        if needs_quote{account_state(|owned|read_field(&owned.data.shop,|q|t.apply_with_shop(message,key,result,q.as_ref())))}
        else{t.apply(message,key,result)}
    }));
    if is_purchase&&outcome==Outcome::EventAccepted{
        account_state(|owned|*owned.data.shop.borrow_mut()=None);account_state(|owned|*owned.data.model_cache.borrow_mut()=None);account_state(|owned|*owned.data.shop_status.borrow_mut()="Purchase verified; refresh shop for next quote");
    }
    if outcome==Outcome::ShopObserved {
        if let Some(q)=quote{
            // The legacy quote slot still follows the original validation
            // rules. The reference models retain a separate conflict latch.
            let mut evidence=account_state(|owned|owned.data.shop_evidence.get());
            account_state(|owned|read_field(&owned.data.tracker,|t|evidence.observe(t.state.as_ref().filter(|_|t.stale.is_none()),&q)));
            account_state(|owned|owned.data.shop_evidence.set(evidence));
            let valid=account_state(|owned|read_field(&owned.data.tracker,|t|t.stale.is_none()&&t.state.as_ref().is_some_and(|s|q.input(s).is_some()&&q.coins==s.coins)));
            if valid{update_history(me,|h|h.observe_shop(&q,message,now()));}
            account_state(|owned|*owned.data.shop.borrow_mut()=if valid{Some(q)}else{None});
            account_state(|owned|*owned.data.shop_status.borrow_mut()=if valid{"Validated shop quote"}else{"Shop differs from stats; refresh both"});
            // Identical validated model inputs can reuse results; changed
            // input (including coins/inventory/offers) misses the cache.
            if !valid{account_state(|owned|*owned.data.model_cache.borrow_mut()=None);account_state(|owned|mutate_field(&owned.data.planner,|w|w.clear()));}
        }
    }
    if account_state(|owned|read_field(&owned.data.tracker,|t|t.stale.is_some())) {
        account_state(|owned|*owned.data.shop.borrow_mut()=None);account_state(|owned|*owned.data.model_cache.borrow_mut()=None);account_state(|owned|mutate_field(&owned.data.planner,|w|w.clear()));account_state(|owned|*owned.data.shop_status.borrow_mut()="State stale; refresh stats and shop");
    }else if outcome==Outcome::StatsAccepted{
        let valid=account_state(|owned|read_field(&owned.data.shop,|q|q.as_ref().is_some_and(|q|account_state(|owned|read_field(&owned.data.tracker,|t|t.state.as_ref().is_some_and(|s|q.input(s).is_some()))))));
        if !valid{account_state(|owned|*owned.data.shop.borrow_mut()=None);account_state(|owned|*owned.data.model_cache.borrow_mut()=None);account_state(|owned|*owned.data.shop_status.borrow_mut()="Waiting for fresh shop");}
    }
    let receipt=now();
    if outcome.accepted(){
        let mut freshness=account_state(|owned|owned.data.freshness.get());freshness.observe(outcome,receipt);account_state(|owned|owned.data.freshness.set(freshness));
        let mut span=account_state(|owned|owned.data.observation_span.get());
        span.observe(account_state(|owned|read_field(&owned.data.tracker,|t|t.segment)),outcome,receipt);
        account_state(|owned|owned.data.observation_span.set(span));
        persist(me,message,receipt);
    }
    if let Some(event)=event{persist_journal(me,event,outcome,message,receipt);}
    planner_observe();
    let stale_changed=account_state(|owned|read_field(&owned.data.tracker,|t|t.stale))!=stale_before;
    if ui_state::live_observation(outcome,stale_changed,had_quote){request_live_refresh();}
    if outcome!=Outcome::Duplicate {write(Level::Info,&format!("Snowball {VERSION}: {command}: {}",outcome.label()));}
}
