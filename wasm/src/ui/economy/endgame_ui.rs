//! Endgame reference and retained-observation comparison presentation.
use crate::{
    Hook, EconomySection, ACCOUNT, ECONOMY_DETAILS, ENDGAME_SETTINGS, HISTORY,
    JOURNAL, JOURNAL_COVERAGE, JOURNAL_STATUS, PREFERENCES, SHOP, SHOP_EVIDENCE,
    TRACKER, ICE, GOLD, GREEN, catalog, endgame, locale, performance, planner,
    progression, ui_state, decimal_ui, display_span, grouped, perf_begin,
    perf_end, planner_context, receipt_label, russian, tr, update,
};
use crate::board::utc;
use crate::core::TrackerView;
use crate::sunbird::plugin::{host::now, ui::{Node, TextStyle}};
use crate::ui::components::{cell, divider, grid, grid_node, metric_column, row, text};
use super::{collect_policy_controls, collect_policy_summary, economy_section_active, planner_button, scenario_controls, scenario_stepper, ScenarioDraft};
use super::planner_ui::planner_reason;

fn endgame_inventory(t:&TrackerView)->Option<u32>{
    // Only copy an explicitly verified, reference-compatible MAX inventory.
    let c=planner_context(t).ok()?;
    (c.remaining().count()==0).then(||c.start().balls())
}
fn endgame_observation(interval:u32,policy:progression::CollectPolicy)->Result<endgame::Comparison,endgame::ObservationError>{
    let account=ACCOUNT.with_borrow(|a|*a).ok_or(endgame::ObservationError::NoFreshStats)?;
    let observed=TRACKER.with_borrow(|t|SHOP.with_borrow(|q|HISTORY.with_borrow(|h|{
        let quotes=h.as_ref().filter(|h|h.account==account).map(|h|h.quotes.as_slice()).unwrap_or(&[]);
        JOURNAL.with_borrow(|j|endgame::observe_with_evidence(account,t,j.as_ref(),q.as_ref(),quotes,
            SHOP_EVIDENCE.get(),JOURNAL_COVERAGE.get()))
    })))?;
    endgame::compare_with_policy(observed,interval,policy)
}
fn endgame_reason(e:endgame::ObservationError)->String{
    use endgame::ObservationError::*;
    match e{
        NoFreshStats=>tr("Run /stats with no target, then press Refresh.").to_owned(),
        NotMax=>tr("Personal comparison requires a MAX account.").to_owned(),
        ReferenceConflict(e)=>planner_reason(planner::ContextError::Reference(e)),
        NoJournal=>tr("Personal journal unavailable.").to_owned(),
        WrongAccount|InconsistentJournal=>tr("Retained observations do not match verified state.").to_owned(),
        JournalGap=>tr("Known journal retention gap in this segment; personal comparison unavailable.").to_owned(),
        InsufficientSample=>lf!("Need at least {} accepted throws and {}s of eligible receipts.","Нужно не менее {} принятых бросков и {} с подходящих наблюдений.",endgame::MIN_THROWS,endgame::MIN_SPAN_MS/1000),
        InvalidInterval=>tr("Invalid throw interval.").to_owned(),
    }
}
fn endgame_number(value:f64)->String{decimal_ui(format!("{value:.1}"))}
fn endgame_comparison(root:&Node,c:endgame::Comparison)->Result<(),String>{
    let o=c.observed;let p=c.reference;
    text(root,"Observed MAX activity",TextStyle::Heading,Some(ICE))?;
    text(root,&lf!("Receipt span: {} · {} throws · {} retained events","Интервал получения: {} · {} бросков · {} записей",locale::precise_duration(PREFERENCES.get().language,o.span_ms),o.throws(),o.events),TextStyle::Body,None)?;
    text(root,&lf!("From {} to {}","С {} до {}",utc(o.first_ms),utc(o.last_ms)),TextStyle::Muted,None)?;
    text(root,&lf!("Last receipt: {}","Последнее наблюдение: {}",receipt_label(o.last_ms,now())),TextStyle::Muted,None)?;
    text(root,"Receipt span includes pauses; not active play time.",TextStyle::Muted,None)?;
    text(root,"Retained receipts only; complete coverage is not verified.",TextStyle::Muted,None)?;
    if ECONOMY_DETAILS.get(){text(root,"Retained receipts only; missing activity is not reconstructed.",TextStyle::Muted,None)?;}
    let table=grid_node(3)?;
    for label in ["PER HOUR","OBSERVED","MODEL"]{cell(&table,label,TextStyle::Label,None)?;}
    for (label,a,b,r) in [
        ("Throws",o.throws_per_hour(),p.throws_per_hour(),c.throw_rate_pct),
        ("Hits",o.hits_per_hour(),p.hits_per_hour(),c.hit_rate_pct_of_model),
        ("Gross coins",o.coins_per_hour(),p.coins_per_hour(),c.coin_rate_pct),
    ]{
        cell(&table,label,TextStyle::Body,None)?;
        let actual=metric_column()?;
        text(&actual,&endgame_number(a),TextStyle::Body,Some(ICE))?;
        text(&actual,&lf!("{}% of model","{}% от модели",endgame_number(r)),TextStyle::Muted,None)?;
        table.insert(&actual,None);
        cell(&table,&endgame_number(b),TextStyle::Body,None)?;
    }
    root.insert(&table,None);
    text(root,&lf!("Observed accuracy: {}% · {} hits / {} misses","Наблюдаемая точность: {}% · {} попад. / {} пром.",endgame_number(o.hit_rate_pct()),o.hits,o.misses),TextStyle::Body,None)?;
    text(root,&lf!("Earned: {} coins · Collected: {} in {} collects","Заработано: {} монет · Собрано: {} за {} сборов",grouped(u128::from(o.earned)),o.gathered,o.collects),TextStyle::Body,None)?;
    text(root,&lf!("Model uses the receipt span (rounded up), {}s interval and {} starting snowballs.","Модель использует интервал наблюдений (с округлением вверх), шаг {} с и {} начальных снежков.",p.interval,o.starting_balls),TextStyle::Muted,None)?;
    collect_policy_summary(root,p.collect_policy)?;
    text(root,"Ratios may exceed 100%; the model is not a hard limit.",TextStyle::Muted,None)?;
    if !o.shovel_checked{text(root,"Shovel yield assumed from level; no matching shop.",TextStyle::Muted,None)?;}
    if ECONOMY_DETAILS.get(){
        text(root,&lf!("Cooldown responses: throw {} · collect {} · empty {}","Ответы: кулдаун броска {} · сбора {} · пусто {}",o.throw_cooldowns,o.collect_cooldowns,o.empty),TextStyle::Body,None)?;
        text(root,&lf!("Largest receipt gap: {} · ending snowballs: {}","Наибольший разрыв наблюдений: {} · снежков в конце: {}",display_span(o.longest_receipt_gap_ms),o.ending_balls),TextStyle::Muted,None)?;
    }
    Ok(())
}
pub(super) fn endgame_view(root:&Node,t:&TrackerView,draft:&mut ScenarioDraft)->Result<(),String>{
    text(root,"Endgame analytics",TextStyle::Heading,Some(ICE))?;
    text(root,"Hypothetical scheduling rule; does not control game actions.",TextStyle::Muted,None)?;
    text(root,&lf!("Hypothetical reference MAX · {}","Справочный сценарий MAX · {}",catalog::REFERENCE_DATE),TextStyle::Label,None)?;
    let effects:[u32;4]=std::array::from_fn(|i|catalog::reference_effect(i,catalog::CAPS[i]).expect("reference MAX"));
    grid(root,&[("Capacity",&effects[0].to_string(),ICE),("Per collect",&effects[1].to_string(),ICE),
        ("Hit chance",&format!("{}%",effects[2]),GREEN),("Collect cooldown",&lf!("{}s","{} с",effects[3]),ICE)])?;
    let s=ENDGAME_SETTINGS.get();
    scenario_controls(root,draft,s.interval(),s.horizon(),Hook::EndgameIntervalSlider,Hook::EndgameIntervalDown,Hook::EndgameIntervalUp,
        Hook::EndgameHorizonDown,Hook::EndgameHorizonUp,endgame::Settings::HORIZONS[0],endgame::Settings::HORIZONS[5])?;
    if !draft.slider(root,Hook::EndgameBallsSlider,"Starting snowballs",0,effects[0],s.balls())?{
        scenario_stepper(root,"Starting snowballs",&format!("{} / {}",s.balls(),effects[0]),
            Hook::EndgameBallsDown,Hook::EndgameBallsUp,s.balls()==0,s.balls()==effects[0])?;
    }
    draft.finish(root)?;
    let controls=row()?;
    planner_button(&controls,Hook::EndgameEmpty,"Empty inventory",false,s.balls()==0)?;
    planner_button(&controls,Hook::EndgameFull,"Full inventory",false,s.balls()==effects[0])?;
    planner_button(&controls,Hook::EndgameCopyInventory,"Copy MAX inventory",false,endgame_inventory(t).is_none())?;
    planner_button(&controls,Hook::EndgameReset,"Reset endgame",false,s==endgame::Settings::DEFAULT)?;
    root.insert(&controls,None);
    collect_policy_controls(root,s.collect_policy(),Hook::EndgameCollectAny,Hook::EndgameCollectFull)?;
    let ticket=perf_begin();
    let p=s.project();
    perf_end(ticket,performance::Metric::EndgameProjection,true,u64::from(p.actions));
    divider(root)?;
    text(root,&lf!("Projected totals · {}","Расчётные итоги · {}",display_span(u64::from(p.horizon)*1000)),TextStyle::Heading,Some(ICE))?;
    grid(root,&[("Throws",&grouped(u128::from(p.throws)),ICE),
        ("Expected hits",&endgame_number(p.expected_hits_x100 as f64/100.0),GREEN),
        ("Expected gross coins",&endgame_number(p.expected_coins_x100 as f64/100.0),GOLD),
        ("Collects",&grouped(u128::from(p.collects)),ICE)])?;
    text(root,&lf!("Gathered: {} · Ending snowballs: {}","Собрано: {} · Снежков в конце: {}",p.gathered,p.ending_balls),TextStyle::Body,None)?;
    text(root,&lf!("Per hour: {} throws · {} hits · {} coins","За час: {} бросков · {} попад. · {} монет",endgame_number(p.throws_per_hour()),endgame_number(p.hits_per_hour()),endgame_number(p.coins_per_hour())),TextStyle::Muted,None)?;
    text(root,"Both cooldowns initially ready; network delay excluded.",TextStyle::Muted,None)?;
    text(root,"Expected rewards, not guaranteed results.",TextStyle::Muted,None)?;
    if ECONOMY_DETAILS.get(){text(root,&lf!("Modeled actions: {} · No purchases","Действий модели: {} · Без покупок",p.actions),TextStyle::Muted,None)?;}
    divider(root)?;
    let ticket=perf_begin();
    let observed=endgame_observation(s.interval(),s.collect_policy());
    perf_end(ticket,performance::Metric::EndgameCompare,observed.is_ok(),observed.as_ref().map_or(0,|c|u64::from(c.reference.actions)));
    match observed{
        Ok(c)=>endgame_comparison(root,c)?,
        Err(e)=>{
            text(root,"Observed MAX activity",TextStyle::Heading,Some(ICE))?;
            text(root,&endgame_reason(e),TextStyle::Body,Some(GOLD))?;
            text(root,"Reference projection does not require personal history.",TextStyle::Muted,None)?;
        },
    }
    let (status,warning)=ui_state::storage_display(JOURNAL_STATUS.with_borrow(|s|*s));
    text(root,&lf!("Journal storage: {}","Хранилище журнала: {}",tr(status)),TextStyle::Muted,if warning{Some(GOLD)}else{None})?;
    text(root,"Refresh updates the local snapshot; no automatic game actions.",TextStyle::Muted,None)?;
    Ok(())
}
pub(crate) fn endgame_press(tag:Hook)->Result<(),String>{
    if !economy_section_active(EconomySection::Endgame){return Ok(());}
    let mut s=ENDGAME_SETTINGS.get();
    match tag{
        Hook::EndgameIntervalDown=>s.adjust_interval(-1),
        Hook::EndgameIntervalUp=>s.adjust_interval(1),
        Hook::EndgameHorizonDown=>s.adjust_horizon(-1),
        Hook::EndgameHorizonUp=>s.adjust_horizon(1),
        Hook::EndgameBallsDown=>s.adjust_balls(-1),
        Hook::EndgameBallsUp=>s.adjust_balls(1),
        Hook::EndgameEmpty=>s.adjust_balls(i32::MIN),
        Hook::EndgameFull=>s.adjust_balls(i32::MAX),
        Hook::EndgameCopyInventory=>{
            if let Some(balls)=TRACKER.with_borrow(|t|endgame_inventory(&t.view())){s.copy_inventory(balls);}
        },
        Hook::EndgameCollectAny=>s.set_collect_policy(progression::CollectPolicy::AnySpace),
        Hook::EndgameCollectFull=>s.set_collect_policy(progression::CollectPolicy::FullYield),
        Hook::EndgameReset=>s=endgame::Settings::DEFAULT,
        _=>return Ok(()),
    }
    ENDGAME_SETTINGS.set(s);update(Hook::Economy)
}

