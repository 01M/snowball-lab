//! Economy presentation, shared scenario controls and section validation.
use crate::{account_state, read_field, mutate_field, preferences};
mod planner_ui;
mod endgame_ui;
mod sliders;
pub(crate) use sliders::{scenario_input, scenario_apply, ScenarioDraft};
pub(crate) use planner_ui::planner_press;
pub(crate) use endgame_ui::endgame_press;
use planner_ui::planner_view;
use endgame_ui::endgame_view;
use crate::{
    Hook, EconomySection, ACTION_EPOCH, PAGE, ICE, GOLD, GREEN, catalog, locale, progression, ui_state,
    decimal_ui, display_effect, effect_change, grouped, russian, tr,
};
use crate::board::utc;
use crate::core::{NAMES, TrackerView};
use crate::economy::{GAP, HORIZON, MAX_INTERVAL, OBSERVED_THROW_COOLDOWN, ModelCache, project};
use crate::sunbird::plugin::ui::{Component, Node, TextStyle};
use super::components::{
    AIM_ICON, MITTEN_ICON, POCKET_ICON, SHOVEL_ICON, button, cell, compact_column,
    divider, grid_metrics, grid_node, metric_column, node, row, segments, success_badge, text, upgrade_card,
};

fn remaining_view(root:&Node,t:&TrackerView,show_balance:bool)->Result<(),String>{
    let Some(s)=t.state.as_ref().filter(|_|t.stale.is_none()) else{
        text(root,"Road to MAX",TextStyle::Heading,Some(ICE))?;
        text(root,"Fresh stats required for remaining cost.",TextStyle::Muted,None)?;
        return Ok(());
    };
    let q=account_state(|owned|read_field(&owned.data.shop,Clone::clone));
    let result=account_state(|owned|owned.data.shop_evidence.get()).check().and_then(|_|account_state(|owned|read_field(&owned.data.history,|h|{
        let account=account_state(|owned|owned.data.user);
        let quotes=h.as_ref().filter(|h|Some(h.account)==account).map(|h|h.quotes.as_slice()).unwrap_or(&[]);
        catalog::remaining(s,q.as_ref(),quotes)
    })));
    let r=match result{
        Ok(r)=>r,
        Err(e)=>{
            let reason=match e{
                catalog::RemainingError::Caps=>tr("Upgrade caps differ from reference.").to_owned(),
                catalog::RemainingError::Effects=>tr("Current effects differ from reference.").to_owned(),
                catalog::RemainingError::ShopMismatch=>tr("Shop no longer matches stats. Refresh both.").to_owned(),
            catalog::RemainingError::ShopBalanceMismatch=>tr("Shop balance differs from stats. Refresh stats and shop.").to_owned(),
            catalog::RemainingError::ShopNeedsStats=>tr("Shop could not be verified. Refresh stats and shop.").to_owned(),
                catalog::RemainingError::RemainingConflict{index,level}=>lf!(
                    "{} Lv {} differs from reference.","{} ур. {} отличается от справочника.",tr(NAMES[index]),level),
            };
            text(root,"Road to MAX",TextStyle::Heading,Some(ICE))?;
            text(root,"Full upgrade estimate unavailable.",TextStyle::Body,Some(GOLD))?;
            text(root,&reason,TextStyle::Muted,None)?;
            return Ok(());
        }
    };
    let count=r.count();
    if count==0{
        return text(root,"All 30 levels completed · MAX",TextStyle::Heading,Some(GREEN));
    }
    text(root,"Road to MAX",TextStyle::Heading,Some(ICE))?;
    text(root,&lf!("{} / 30 levels completed","{} / 30 уровней куплено",30-count),TextStyle::Label,Some(ICE))?;
    segments(root,"Road to MAX",30-count,30,10)?;
    text(root,&lf!("Estimated remaining cost: {} coins","Остаточная стоимость: ≈ {} монет",grouped(u128::from(r.total))),TextStyle::Heading,Some(GOLD))?;
    if show_balance{text(root,&lf!("Balance: {} coins","Баланс: {} монет",grouped(u128::from(s.coins))),TextStyle::Body,None)?;}
    if r.missing==0{
        text(root,"Balance covers the estimated remaining cost.",TextStyle::Body,Some(GREEN))?;
    }else{
        text(root,&lf!("Estimated additional coins needed: {}","Примерно не хватает: {} монет",grouped(u128::from(r.missing))),TextStyle::Body,Some(GOLD))?;
    }
    let table=grid_node(3)?;
    for label in ["UPGRADE","LEVELS LEFT","PRICE (COINS)"]{cell(&table,label,TextStyle::Label,None)?;}
    // Completed levels are already represented in the upgrade cards/catalog.
    // The remaining-cost table is only for upgrades with remaining levels.
    for i in 0..4{
        if r.levels[i]==0{continue;}
        cell(&table,NAMES[i],TextStyle::Body,Some(ICE))?;
        cell(&table,&r.levels[i].to_string(),TextStyle::Body,None)?;
        cell(&table,&grouped(u128::from(r.costs[i])),TextStyle::Body,Some(GOLD))?;
    }
    root.insert(&table,None);
    text(root,&lf!("{} reference · {} saved · {} matching shop","{} справочных · {} сохранённых · {} из магазина",r.reference_count,r.saved_count,r.shop_count),TextStyle::Muted,None)?;
    text(root,"Reference estimate, not a guarantee of future prices.",TextStyle::Muted,None)?;
    if !r.shovel_checked{
        text(root,"Shovel yield assumed from level; no matching shop.",TextStyle::Muted,None)?;
    }
    if !ui_state::storage_count_known(account_state(|owned|read_field(&owned.data.history_status,|s|*s))){
        text(root,"Saved catalog unavailable.",TextStyle::Muted,None)?;
    }
    Ok(())
}
fn catalog_view(root:&Node,t:&TrackerView)->Result<(),String>{
    let quotes=account_state(|owned|read_field(&owned.data.history,|h|h.as_ref().map(|h|h.quotes.clone()).unwrap_or_default()));
    let q=account_state(|owned|read_field(&owned.data.shop,Clone::clone));
    let matching=q.as_ref().zip(t.state.as_ref().filter(|_|t.stale.is_none()));
    let rows=catalog::rows(&quotes,matching);
    remaining_view(root,t,true)?;
    divider(root)?;
    text(root,"Upgrade catalog",TextStyle::Heading,Some(ICE))?;
    text(root,&lf!("Reference snapshot: {} · 30 levels","Справочник от {} · 30 уровней",catalog::REFERENCE_DATE),TextStyle::Muted,None)?;
    let reference_count=rows.iter().filter(|r|r.source==catalog::Source::Reference).count();
    let differences=rows.iter().filter(|r|r.differs).count();
    text(root,&lf!("{} reference · {} observed","{} справочных · {} наблюдаемых",reference_count,rows.len()-reference_count),TextStyle::Label,None)?;
    if differences>0{
        text(root,&lf!("{} observed rows differ from reference.","{} наблюдаемых строк отличаются от справочника.",differences),TextStyle::Body,Some(GOLD))?;
    }
    let status=account_state(|owned|read_field(&owned.data.history_status,|s|*s));
    if !ui_state::storage_count_known(status){
        text(root,"Saved catalog unavailable.",TextStyle::Muted,None)?;
    }
    for index in 0..4{
        if index>0{divider(root)?;}
        text(root,NAMES[index],TextStyle::Heading,Some(ICE))?;
        let table=grid_node(2)?;
        for label in ["LEVEL / EFFECT","PRICE / SOURCE"]{cell(&table,label,TextStyle::Label,None)?;}
        for r in rows.iter().filter(|r|r.value.index==index){
            let v=r.value;
            let effect=metric_column()?;
            text(&effect,&lf!("Lv {}","Ур. {}",v.level),TextStyle::Body,Some(ICE))?;
            text(&effect,&effect_change(v.index,v.from,v.to),TextStyle::Body,None)?;
            table.insert(&effect,None);
            let price=metric_column()?;
            text(&price,&lf!("{} coins","{} монет",grouped(u128::from(v.cost))),TextStyle::Body,Some(GOLD))?;
            let source=match r.source{
                catalog::Source::Reference=>tr("Reference").to_owned(),
                catalog::Source::MatchingShop=>tr("Matching shop").to_owned(),
                catalog::Source::Saved{time}=>{
                    let stamp=utc(time);
                    lf!("Saved · {stamp}","Сохранено · {stamp}")
                }
            };
            let source=if r.differs{lf!("{source} · differs","{source} · отличие")}else{source};
            text(&price,&source,TextStyle::Muted,if r.differs{Some(GOLD)}else{None})?;
            table.insert(&price,None);
        }
        root.insert(&table,None);
    }
    text(root,"Matching shop first, then saved quotes, then reference. Prices may change.",TextStyle::Muted,None)?;
    if account_state(|owned|owned.economy_details.get()){
        text(root,"Saved times are receipts, not purchases. Reference rows are not live offers or journal entries.",TextStyle::Muted,None)?;
        text(root,"The existing comparison and simulation still use validated next-level offers only.",TextStyle::Muted,None)?;
    }
    Ok(())
}
fn model_number(value:f64)->String{locale::grouped_fixed(preferences().language,&format!("{value:.1}"))}
fn economy_delta_cell(parent:&Node,value:i64,best:Option<i64>)->Result<(),String>{
    let mut label=decimal_ui(ui_state::delta_label(value));
    if best==Some(value){label.push_str(" ★");}
    cell(parent,&label,TextStyle::Body,Some(if value>0{GREEN}else if value<0{GOLD}else{ICE}))
}
// Shared by the non-scenario diagnostics controls.
pub(crate) fn planner_button(parent:&Node,tag:Hook,label:&str,active:bool,disabled:bool)->Result<(),String>{
    let mut component=button(label,active&&!disabled);
    if let Component::Button(b)=&mut component{b.disabled=disabled;}
    parent.insert(&node(tag,component)?,None);Ok(())
}
fn collect_policy_label(policy:progression::CollectPolicy)->&'static str{
    match policy{
        progression::CollectPolicy::AnySpace=>"Any space",
        progression::CollectPolicy::FullYield=>"Full yield",
    }
}
fn collect_policy_summary(root:&Node,policy:progression::CollectPolicy)->Result<(),String>{
    text(root,&lf!("Collect policy: {}","Правило сбора: {}",tr(collect_policy_label(policy))),TextStyle::Muted,None)
}
fn planner_active()->bool{economy_section_active(EconomySection::Planner)}
fn economy_section_active(section:EconomySection)->bool{
    let account=account_state(|owned|owned.data.user);
    account_state(|owned|read_field(&owned.economy_section,|s|*s==section))&&
        PAGE.with_borrow(|p|p.as_ref().is_some_and(|p|p.screen==Hook::Economy&&p.view.body_valid()
            &&p.account==account&&p.account_epoch==ACTION_EPOCH.get().account))
}
fn offer_methodology(root:&Node,section:EconomySection)->Result<(),String>{
    if account_state(|owned|owned.economy_details.get()){
        let explanation=if section==EconomySection::Shop{
            "Levels come from your /stats. Catalog also shows saved prices and reference values."
        }else{
            "Estimates use fresh /stats and matching /upgrade offers. Saved prices alone are insufficient."
        };
        text(root,explanation,TextStyle::Muted,None)?;
    }
    Ok(())
}
pub(crate) fn economy_view(root:&Node,t:&TrackerView,draft:&mut ScenarioDraft)->Result<(),String>{
    let section=account_state(|owned|read_field(&owned.economy_section,|s|*s));

    if section==EconomySection::Planner{return planner_view(root,t,draft);}
    if section==EconomySection::Endgame{return endgame_view(root,t,draft);}
    if section==EconomySection::Catalog{
        return catalog_view(root,t);
    }
    if section==EconomySection::Timing{
    text(root,"Timing · Observations and assumptions",TextStyle::Heading,Some(ICE))?;
    let collect=t.state.as_ref().filter(|_|t.stale.is_none()).map(|s|lf!("{}s","{} с",s.cooldown)).unwrap_or_else(||tr("Unknown").to_owned());
    text(root,&lf!("Throw: {}s (manual observation) · Collect: {} (from /stats)","Бросок: {} с (ручное наблюдение) · Сбор: {} (из /stats)",OBSERVED_THROW_COOLDOWN,collect),TextStyle::Body,Some(ICE))?;
    text(root,"Slow mode and network delay not modeled.",TextStyle::Muted,None)?;
    if account_state(|owned|owned.economy_details.get()){text(root,"Separate cooldowns observed manually; channel slow mode and network delay not modeled.",TextStyle::Muted,None)?;}
    let timing=account_state(|owned|read_field(&owned.timing,|t|*t));
    let intervals=timing.intervals();
    text(root,&lf!("Hypothetical throw intervals · {}–{}s · {}s assumed action gap","Гипотетические интервалы бросков · {}–{} с · допущение между действиями {} с",OBSERVED_THROW_COOLDOWN,MAX_INTERVAL,GAP),TextStyle::Label,None)?;
    let table=grid_node(3)?;
    for (j,(minus,plus)) in [(Hook::TimingAMinus,Hook::TimingAPlus),(Hook::TimingBMinus,Hook::TimingBPlus),(Hook::TimingCMinus,Hook::TimingCPlus)].into_iter().enumerate(){
        let controls=compact_column()?;
        text(&controls,&lf!("Scenario {}","Сценарий {}",["A","B","C"][j]),TextStyle::Label,None)?;
        text(&controls,&lf!("{}s","{} с",intervals[j]),TextStyle::Heading,Some(ICE))?;
        let buttons=row()?;
        for (tag,label,disabled) in [(minus,"-1s",intervals[j]<=OBSERVED_THROW_COOLDOWN),(plus,"+1s",intervals[j]>=MAX_INTERVAL)]{
            let mut component=button(label,false);
            if let Component::Button(b)=&mut component{b.disabled=disabled;}
            buttons.insert(&node(tag,component)?,None);
        }
        controls.insert(&buttons,None);table.insert(&controls,None);
    }
    root.insert(&table,None);
    root.insert(&node(Hook::TimingReset,button("Reset scenarios",false))?,None);
    text(root,"Both analysis screens use these settings. Reset on restart or account change.",TextStyle::Muted,None)?;

        return Ok(());
    }
    let Some(s)=t.state.as_ref().filter(|_|t.stale.is_none()) else{
        text(root,if account_state(|owned|owned.data.user.is_some()){"Run /stats for yourself, then Refresh."}else{"Waiting for account"},TextStyle::Body,Some(GOLD))?;
        return offer_methodology(root,section);
    };
    if section==EconomySection::Shop{
        let balance=metric_column()?;
        text(&balance,"BALANCE",TextStyle::Label,None)?;
        text(&balance,&lf!("{} coins","{} монет",grouped(u128::from(s.coins))),TextStyle::Heading,Some(GOLD))?;
        root.insert(&balance,None);
    }
    let q=account_state(|owned|read_field(&owned.data.shop,Clone::clone));
    let input=q.as_ref().and_then(|q|q.input(s));
    if input.is_none()&&section==EconomySection::Shop{
        super::overview::stats_upgrades(root,t,s)?;
        if q.is_some(){
            text(root,"Shop no longer matches stats. Refresh both.",TextStyle::Body,Some(GOLD))?;
        }
        if s.upgrades.iter().all(|(level,cap)|level==cap){
            text(root,"All upgrades maxed.",TextStyle::Heading,Some(GREEN))?;
        }else{
            divider(root)?;
            if q.is_none(){text(root,"Run /upgrade, then Refresh.",TextStyle::Body,Some(GOLD))?;}
            remaining_view(root,t,false)?;
        }
        return offer_methodology(root,section);
    }
    let Some(q)=q else{
        text(root,"Run /upgrade, then Refresh.",TextStyle::Body,Some(GOLD))?;
        return offer_methodology(root,section);
    };
    let Some(i)=input else{
        text(root,"Shop no longer matches stats. Refresh both.",TextStyle::Body,Some(GOLD))?;
        return offer_methodology(root,section);
    };
    if section==EconomySection::Shop{
        text(root,"Upgrades",TextStyle::Heading,Some(ICE))?;
    let cards=grid_node(2)?;
    for (j,path) in [POCKET_ICON,SHOVEL_ICON,AIM_ICON,MITTEN_ICON].into_iter().enumerate(){
        let c=upgrade_card(NAMES[j],q.levels[j].0,q.levels[j].1,path,true)?;
        if let Some(o)=q.offers.iter().find(|o|o.index==j){
            let effect=effect_change(j,q.current[j],o.value);
            text(&c,&match j{0=>lf!("Capacity: {effect}","Вместимость: {effect}"),3=>lf!("Collect cooldown: {effect}","Задержка сбора: {effect}"),_=>effect},TextStyle::Body,Some(ICE))?;
            let price=row()?;
            text(&price,&lf!("Price: {} coins","Цена: {} монет",grouped(u128::from(o.cost))),TextStyle::Body,Some(GOLD))?;
            if s.coins>=o.cost{success_badge(&price,"Affordable",TextStyle::Label)?;}
            else{text(&price,&lf!("Need {} more coins","Не хватает {} монет",grouped(u128::from(o.cost-s.coins))),TextStyle::Label,Some(GOLD))?;}
            c.insert(&price,None);
        }else{
            // The shared header already reports MAX from the observed level.
            text(&c,&display_effect(j,q.current[j]),TextStyle::Body,None)?;
        }
        cards.insert(&c,None);
    }
    root.insert(&cards,None);
    let total=q.offers.iter().map(|o|u64::from(o.cost)).sum::<u64>();
    if !q.offers.is_empty(){
        text(root,&lf!("All listed offers: {} coins","Все указанные предложения: {} монет",grouped(u128::from(total))),TextStyle::Body,Some(GOLD))?;
        let missing=total.saturating_sub(u64::from(s.coins));
        if missing>0{text(root,&lf!("{} more coins for all at listed prices","Для всех по указанным ценам не хватает {} монет",grouped(u128::from(missing))),TextStyle::Muted,None)?;}
        text(root,"Affordability is per offer. Observed prices may change.",TextStyle::Muted,None)?;
    }
    if !q.offers.is_empty(){divider(root)?;}
    remaining_view(root,t,false)?;
    if account_state(|owned|owned.economy_details.get()){text(root,"Prices and effects are observed offers, not purchase actions. Refresh redraws local state only.",TextStyle::Muted,None)?;}

        return Ok(());
    }
    let timing=account_state(|owned|read_field(&owned.timing,|t|*t));
    let intervals=timing.intervals();
    text(root,&lf!("Offline estimates · {} / {} / {}s scenarios","Локальные оценки · сценарии {} / {} / {} с",intervals[0],intervals[1],intervals[2]),TextStyle::Muted,None)?;
    text(root,"Collect whenever any space is available (legacy).",TextStyle::Muted,None)?;
    if section==EconomySection::Compare{
        text(root,&lf!("Upgrade comparison · {} hour (offline)","Сравнение улучшений · {} ч (локально)",HORIZON/3600),TextStyle::Heading,Some(ICE))?;
        text(root,"Hypothetical upfront purchase, even if not affordable.",TextStyle::Muted,None)?;
        let scenarios=timing.scenarios();
        let baseline=scenarios.map(|scenario|project(i.current,i.balls,scenario));
        let table=grid_node(4)?;
        cell(&table,"BASELINE",TextStyle::Label,None)?;
        for (j,interval) in intervals.into_iter().enumerate(){cell(&table,&lf!("{} · {interval}s","{} · {interval} с",["A","B","C"][j]),TextStyle::Label,None)?;}
        cell(&table,"Baseline hits",TextStyle::Body,None)?;
        for p in baseline{cell(&table,&model_number(p.hits),TextStyle::Body,None)?;}
        cell(&table,"Baseline gross coins",TextStyle::Body,None)?;
        for p in baseline{cell(&table,&model_number(p.earned),TextStyle::Body,None)?;}
        root.insert(&table,None);
        if i.offers.is_empty(){
            text(root,"No next-level offers to compare.",TextStyle::Muted,None)?;
            return offer_methodology(root,section);
        }
        let deltas:Vec<_>=i.offers.iter().map(|o|{
            let mut p=i.current;p[o.index]=o.value;
            let rows=scenarios.map(|scenario|project(p,i.balls,scenario));
            let hits=std::array::from_fn::<_,3,_>(|j|ui_state::delta_tenths(rows[j].hits-baseline[j].hits));
            let net=std::array::from_fn::<_,3,_>(|j|ui_state::delta_tenths(rows[j].earned-baseline[j].earned-f64::from(o.cost)));
            (o,hits,net)
        }).collect();
        let best_hits=std::array::from_fn::<_,3,_>(|j|ui_state::best_positive(deltas.iter().map(|(_,hits,_)|hits[j])));
        let best_net=std::array::from_fn::<_,3,_>(|j|ui_state::best_positive(deltas.iter().map(|(_,_,net)|net[j])));
        divider(root)?;text(root,"Change versus no purchase",TextStyle::Heading,Some(ICE))?;
        let table=grid_node(4)?;
        cell(&table,"UPGRADE / METRIC",TextStyle::Label,None)?;
        for (j,interval) in intervals.into_iter().enumerate(){cell(&table,&lf!("{} · {interval}s","{} · {interval} с",["A","B","C"][j]),TextStyle::Label,None)?;}
        if best_net.iter().all(Option::is_none){text(root,"No positive coin change at displayed precision in these scenarios.",TextStyle::Muted,None)?;}
        for (o,hits,net) in deltas{
            cell(&table,&lf!("{} · Δ hits","{} · Δ попаданий",tr(NAMES[o.index])),TextStyle::Body,Some(ICE))?;
            for j in 0..3{economy_delta_cell(&table,hits[j],best_hits[j])?;}
            cell(&table,&lf!("Δ coins · cost {}","Δ монет · цена {}",grouped(u128::from(o.cost))),TextStyle::Label,None)?;
            for j in 0..3{economy_delta_cell(&table,net[j],best_net[j])?;}
        }
        root.insert(&table,None);
        text(root,"★ Largest positive change per metric and scenario; ties shown.",TextStyle::Muted,None)?;
        if account_state(|owned|owned.economy_details.get()){
            text(root,"Coin change = upgraded gross earnings − baseline gross earnings − purchase price. Stars compare observed next-level offers at displayed precision, not overall optimal strategies.",TextStyle::Muted,None)?;
        }
        return Ok(());
    }
    text(root,"Monte Carlo · Offline comparison",TextStyle::Heading,Some(ICE))?;
    text(root,"Hypothetical sequences · not a live forecast.",TextStyle::Muted,None)?;
    text(root,"Goal: most simulated hits, then ending coins.",TextStyle::Body,Some(ICE))?;
    if account_state(|owned|owned.economy_details.get()){
        text(root,"16 screening / 64 held-out runs per scenario. Each observed offer at most once; no unknown levels. Independent hits; existing collection deadline unchanged.",TextStyle::Muted,None)?;
        text(root,"Screening ties prefer shorter plans. Purchases require coins and consume the assumed action gap; comparison assumes an immediate purchase without that gap.",TextStyle::Muted,None)?;
    }
    let result=account_state(|owned|mutate_field(&owned.data.model_cache,|cache|ModelCache::evaluate(cache,&i,timing)));
    let count=(0..=i.offers.len()).map(|k|(0..k).fold(1usize,|a,j|a*(i.offers.len()-j))).sum::<usize>();
    text(root,&lf!("{count} candidate sequences · {} hour horizon","Вариантов: {count} · горизонт {} ч",HORIZON/3600),TextStyle::Label,None)?;
    for (j,m) in result.iter().enumerate(){
        let sequence=m.sequence.iter().map(|o|tr(NAMES[o.index])).collect::<Vec<_>>().join(" → ");
        text(root,&lf!("Scenario {} · {}s","Сценарий {} · {} с",["A","B","C"][j],intervals[j]),TextStyle::Heading,Some(ICE))?;
        text(root,&lf!("Model-selected sequence: {}","Выбранный моделью план: {}",if sequence.is_empty(){tr("No purchase")}else{&sequence}),TextStyle::Body,None)?;
        let a=model_number(m.baseline.mean_hits());let b=model_number(m.result.mean_hits());
        let difference=ui_state::delta_tenths(m.result.mean_hits()-m.baseline.mean_hits());
        let delta=decimal_ui(ui_state::delta_label(difference));let coins=model_number(m.result.mean_coins());
        grid_metrics(root,4,&[("MODEL HITS",&b,GREEN),("HIT CHANGE",&delta,if difference>0{GREEN}else if difference<0{GOLD}else{ICE}),("BASELINE HITS",&a,ICE),("ENDING COINS",&coins,GOLD)])?;
        let coin_difference=ui_state::delta_tenths(m.result.mean_coins()-m.baseline.mean_coins());
        text(root,&decimal_ui(lf!("Baseline balance: {:.1} · Δ ending coins: {}","Баланс без покупки: {:.1} · Δ итоговых монет: {}",m.baseline.mean_coins(),ui_state::delta_label(coin_difference))),TextStyle::Body,Some(if coin_difference>0{GREEN}else if coin_difference<0{GOLD}else{ICE}))?;
        text(root,&lf!("P10–P90: {}–{} hits · Plan completed: {:.0}%","P10–P90: {}–{} попад. · План выполнен: {:.0}%",m.result.p10,m.result.p90,100.0*f64::from(m.result.completed)/f64::from(m.result.count)),TextStyle::Body,None)?;
        divider(root)?;
    }
    text(root,"Selected plans are not proven optimal.",TextStyle::Muted,None)?;
    if account_state(|owned|owned.economy_details.get()){
        text(root,"Screen-selected hypothetical sequences, not proven optimal or live forecasts. Refresh redraws local state only.",TextStyle::Muted,None)?;
        text(root,"P10–P90 summarizes held-out trial hit counts; plan completion is the share of trials purchasing every selected offer.",TextStyle::Muted,None)?;
    }Ok(())
}
