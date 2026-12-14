//! Endgame reference and retained-observation comparison presentation.
use crate::{
    Hook, EconomySection, PREFERENCES, ICE, GOLD, GREEN, catalog, endgame, locale, performance, planner,
    progression, ui_state, display_span, grouped, perf_begin,
    perf_end, planner_context, receipt_label, russian, tr, scenario::{Edit,Field},
};
use crate::board::utc;
use crate::core::TrackerView;
use crate::sunbird::plugin::{host::now, ui::{Node, TextStyle}};
use crate::ui::components::{cell, divider, grid_metrics, grid_node, metric_column, row, text};
use super::{collect_policy_summary, economy_section_active, ScenarioDraft};
use super::sliders::scenario_edit;
use super::planner_ui::planner_reason;

fn endgame_inventory(t:&TrackerView)->Option<u32>{
    // Only copy an explicitly verified, reference-compatible MAX inventory.
    let c=planner_context(t).ok()?;
    (c.remaining().count()==0).then(||c.start().balls())
}
fn endgame_observation(interval:u32,policy:progression::CollectPolicy)->Result<endgame::Comparison,endgame::ObservationError>{
    let account=crate::account_state(|owned|owned.data.user).ok_or(endgame::ObservationError::NoFreshStats)?;
    let observed=crate::account_state(|owned|crate::read_field(&owned.data.tracker,|t|crate::account_state(|owned|crate::read_field(&owned.data.shop,|q|crate::account_state(|owned|crate::read_field(&owned.data.history,|h|{
        let quotes=h.as_ref().filter(|h|h.account==account).map(|h|h.quotes.as_slice()).unwrap_or(&[]);
        crate::account_state(|owned|crate::read_field(&owned.data.journal,|j|endgame::observe_with_evidence(account,t,j.as_ref(),q.as_ref(),quotes,
            crate::account_state(|owned|owned.data.shop_evidence.get()),crate::account_state(|owned|owned.data.journal_coverage.get()))))
    }))))))?;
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
fn endgame_number(value:f64)->String{locale::grouped_fixed(PREFERENCES.get().language,&format!("{value:.1}"))}
fn endgame_comparison(root:&Node,c:endgame::Comparison)->Result<(),String>{
    let o=c.observed;let p=c.reference;
    text(root,"Observed MAX activity",TextStyle::Heading,Some(ICE))?;
    text(root,&lf!("Receipt span: {} · {} throws · {} retained events","Интервал получения: {} · {} бросков · {} записей",locale::precise_duration(PREFERENCES.get().language,o.span_ms),o.throws(),o.events),TextStyle::Body,None)?;
    text(root,&lf!("From {} to {}","С {} до {}",utc(o.first_ms),utc(o.last_ms)),TextStyle::Muted,None)?;
    text(root,&lf!("Last receipt: {}","Последнее наблюдение: {}",receipt_label(o.last_ms,now())),TextStyle::Muted,None)?;
    text(root,"Receipt span includes pauses; not active play time.",TextStyle::Muted,None)?;
    text(root,"Retained receipts only; complete coverage is not verified.",TextStyle::Muted,None)?;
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
    if crate::account_state(|owned|owned.economy_details.get()){
        text(root,&lf!("Cooldown responses: throw {} · collect {} · empty {}","Ответы: кулдаун броска {} · сбора {} · пусто {}",o.throw_cooldowns,o.collect_cooldowns,o.empty),TextStyle::Body,None)?;
        text(root,&lf!("Largest receipt gap: {} · ending snowballs: {}","Наибольший разрыв наблюдений: {} · снежков в конце: {}",display_span(o.longest_receipt_gap_ms),o.ending_balls),TextStyle::Muted,None)?;
    }
    Ok(())
}
pub(super) fn endgame_view(root:&Node,t:&TrackerView,draft:&mut ScenarioDraft)->Result<(),String>{
    text(root,"Endgame analytics",TextStyle::Heading,Some(ICE))?;
    text(root,&lf!("Reference MAX · {} · offline model, no game actions.","Справочный MAX · {} · локальная модель, без игровых действий.",catalog::REFERENCE_DATE),TextStyle::Muted,None)?;
    let effects:[u32;4]=std::array::from_fn(|i|catalog::reference_effect(i,catalog::CAPS[i]).expect("reference MAX"));
    let reference=row()?;
    for (label,value) in [("Capacity",effects[0].to_string()),("Per collect",effects[1].to_string()),
        ("Hit chance",format!("{}%",effects[2])),("Collect cooldown",lf!("{}s","{} с",effects[3]))]{
        text(&reference,&format!("{}: {}",tr(label),value),TextStyle::Body,None)?;
    }
    root.insert(&reference,None);
    let s=crate::account_state(|owned|owned.endgame_settings.get());
    let ticket=perf_begin();
    let p=s.project();
    perf_end(ticket,performance::Metric::EndgameProjection,true,u64::from(p.actions));
    divider(root)?;
    text(root,&lf!("Projected totals · {}","Расчётные итоги · {}",locale::horizon_label(PREFERENCES.get().language,p.horizon)),TextStyle::Heading,Some(ICE))?;
    text(root,&lf!("Applied: {}s · {} starting snowballs · {}","Применено: {} с · {} начальных снежков · {}",p.interval,p.starting_balls,tr(super::collect_policy_label(p.collect_policy))),TextStyle::Muted,None)?;
    grid_metrics(root,4,&[("Throws",&grouped(u128::from(p.throws)),ICE),
        ("Expected hits",&endgame_number(p.expected_hits_x100 as f64/100.0),GREEN),
        ("Expected gross coins",&endgame_number(p.expected_coins_x100 as f64/100.0),GOLD),
        ("Collects",&grouped(u128::from(p.collects)),ICE)])?;
    text(root,&lf!("Gathered: {} · Ending snowballs: {}","Собрано: {} · Снежков в конце: {}",grouped(u128::from(p.gathered)),grouped(u128::from(p.ending_balls))),TextStyle::Body,None)?;
    if p.horizon!=3600{text(root,&lf!("Per hour: {} throws · {} hits · {} coins","За час: {} бросков · {} попад. · {} монет",endgame_number(p.throws_per_hour()),endgame_number(p.hits_per_hour()),endgame_number(p.coins_per_hour())),TextStyle::Muted,None)?;}
    text(root,&lf!("Expected, not guaranteed rewards · both cooldowns initially ready; network delay excluded.","Ожидаемые, не гарантированные награды · в начале оба кулдауна готовы; сетевые задержки не учитываются."),TextStyle::Muted,None)?;
    if crate::account_state(|owned|owned.economy_details.get()){text(root,&lf!("Modeled actions: {} · No purchases","Действий модели: {} · Без покупок",p.actions),TextStyle::Muted,None)?;}
    divider(root)?;
    text(root,"Scenario settings",TextStyle::Heading,Some(ICE))?;
    draft.endgame_form(root,effects[0],endgame_inventory(t))?;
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
    let (status,warning)=ui_state::storage_display(crate::account_state(|owned|crate::read_field(&owned.data.journal_status,|s|*s)));
    if warning||crate::account_state(|owned|owned.economy_details.get()){
        text(root,&lf!("Journal storage: {}","Хранилище журнала: {}",tr(status)),TextStyle::Muted,if warning{Some(GOLD)}else{None})?;
    }
    Ok(())
}
pub(crate) fn endgame_press(tag:Hook)->Result<(),String>{
    if !economy_section_active(EconomySection::Endgame){return Ok(());}
    let edit=match tag{
        Hook::EndgameIntervalDown=>Edit::Step(Field::Interval,-1),
        Hook::EndgameIntervalUp=>Edit::Step(Field::Interval,1),
        Hook::EndgameHorizonDown=>Edit::Step(Field::Horizon,-1),
        Hook::EndgameHorizonUp=>Edit::Step(Field::Horizon,1),
        Hook::EndgameBallsDown=>Edit::Step(Field::Balls,-1),
        Hook::EndgameBallsUp=>Edit::Step(Field::Balls,1),
        Hook::EndgameEmpty=>Edit::Step(Field::Balls,i32::MIN),
        Hook::EndgameFull=>Edit::Step(Field::Balls,i32::MAX),
        Hook::EndgameCopyInventory=>match crate::account_state(|owned|crate::read_field(&owned.data.tracker,|t|endgame_inventory(&t.view()))){
            Some(balls)=>Edit::Set(Field::Balls,balls),None=>return Ok(()),
        },
        Hook::EndgameCollectAny=>Edit::Policy(progression::CollectPolicy::AnySpace),
        Hook::EndgameCollectFull=>Edit::Policy(progression::CollectPolicy::FullYield),
        Hook::EndgameReset=>Edit::Reset,
        _=>return Ok(()),
    };
    scenario_edit(edit)
}
