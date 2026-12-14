//! Strategy, MAX forecast and payback presentation and explicit local requests.
use crate::{
    Hook, PlannerPane, PREFERENCES, ICE, GOLD, GREEN,
    catalog, forecast, locale, optimizer, planner, progression,
    display_span, effect_change, grouped, notify, perf_begin, perf_task,
    planner_context, russian, tr, update,
    scenario::{Edit,Field},
};
use crate::core::{NAMES, TrackerView};
use crate::sunbird::plugin::{log::{Level, write}, ui::{Node, TextStyle}};
use super::{collect_policy_label, planner_active, ScenarioDraft};
use super::sliders::{require_applied,scenario_edit};
use crate::ui::components::{cell, dense_cell, divider, grid, grid_metrics, grid_node, row, text};

pub(super) fn planner_reason(e:planner::ContextError)->String{
    use planner::ContextError::*;
    match e{
        NoAccount=>tr("Waiting for account").to_owned(),
        NoFreshStats=>tr("Run /stats with no target, then press Refresh.").to_owned(),
        Reference(e)=>match e{
            catalog::RemainingError::Caps=>tr("Upgrade caps differ from reference.").to_owned(),
            catalog::RemainingError::Effects=>tr("Current effects differ from reference.").to_owned(),
            catalog::RemainingError::ShopMismatch=>tr("Shop no longer matches stats. Refresh both.").to_owned(),
            catalog::RemainingError::ShopBalanceMismatch=>tr("Shop balance differs from stats. Refresh stats and shop.").to_owned(),
            catalog::RemainingError::ShopNeedsStats=>tr("Shop could not be verified. Refresh stats and shop.").to_owned(),
            catalog::RemainingError::RemainingConflict{index,level}=>lf!(
                "{} Lv {} differs from reference.","{} ур. {} отличается от справочника.",tr(NAMES[index]),level),
        }
    }
}
fn planner_snapshot(root:&Node,c:planner::Context)->Result<(),String>{
    let start=c.start();let s=c.settings();let levels=start.levels();
    let line=format!("{} · {} · {} · {}",levels[0],levels[1],levels[2],levels[3]);
    text(root,&lf!("Levels (pockets / shovel / aim / mittens): {line}","Уровни (карманы / лопата / меткость / варежки): {line}"),TextStyle::Body,Some(ICE))?;
    text(root,&lf!("Balance: {} · Snowballs: {}","Баланс: {} · Снежки: {}",grouped(u128::from(start.coins())),start.balls()),TextStyle::Body,None)?;
    text(root,&lf!("{}s · {} · {}","{} с · {} · {}",s.interval(),locale::horizon_label(PREFERENCES.get().language,s.horizon()),tr(collect_policy_label(s.collect_policy()))),TextStyle::Body,None)?;
    let r=c.remaining();
    if crate::account_state(|owned|owned.economy_details.get()){
        text(root,&lf!("{} reference · {} saved · {} matching shop","{} справочных · {} сохранённых · {} из магазина",r.reference_count,r.saved_count,r.shop_count),TextStyle::Muted,None)?;
    }
    if !r.shovel_checked{text(root,"Shovel yield assumed from level; no matching shop.",TextStyle::Muted,None)?;}
    if !c.saved_available(){text(root,"Saved catalog unavailable; reference estimate may miss changes.",TextStyle::Muted,Some(GOLD))?;}
    Ok(())
}
pub(super) fn planner_goal_description(o:optimizer::Objective)->&'static str{
    use optimizer::Objective;
    match o{
        Objective::Hits=>"Maximize hits over the horizon; ending balance breaks ties.",
        Objective::Coins=>"Maximize ending balance after upgrade costs, not gross earnings.",
        Objective::FastestMax=>"Prefer more MAX completions, then shorter time; if none complete, reduce the funding deficit.",
    }
}
fn planner_plan_summary(root:&Node,c:planner::Context,r:&optimizer::SearchResult)->Result<(),String>{
    let summary=planner::plan_summary(c.start(),&r.plan).map_err(|_|"Invalid cached planner sequence".to_owned())?;
    text(root,&lf!("Plan: {} of {} remaining levels · listed cost {} coins",
        "План: {} из {} оставшихся уровней · стоимость {} монет",
        summary.planned,summary.planned+summary.omitted,grouped(u128::from(summary.planned_cost))),TextStyle::Body,Some(ICE))?;
    if summary.omitted>0{
        text(root,&lf!("{} levels omitted; this fixed plan cannot reach MAX.",
            "Не включено уровней: {}. Этот фиксированный план не достигает MAX.",summary.omitted),TextStyle::Body,Some(GOLD))?;
        text(root,"A longer horizon or a different goal may select a different plan.",TextStyle::Muted,None)?;
    }else if summary.planned>0{
        text(root,"All levels included; affordability and time can still stop purchases.",TextStyle::Muted,None)?;
    }
    text(root,"Listed plan cost is not necessarily the amount spent within the horizon.",TextStyle::Muted,None)?;
    Ok(())
}
fn planner_result(root:&Node,c:planner::Context,r:&optimizer::SearchResult)->Result<(),String>{
    use optimizer::Objective;
    let a=r.held_out;let b=r.held_out_baseline;
    let mean=|sum:u64,n:u32|locale::grouped_fixed(PREFERENCES.get().language,&format!("{:.1}",sum as f64/f64::from(n.max(1))));
    text(root,"Strategy results",TextStyle::Heading,Some(ICE))?;
    let compact_max=c.remaining().count()==0&&r.plan.is_empty()&&a==b&&!crate::account_state(|owned|owned.economy_details.get());
    if compact_max{
        text(root,"Snapshot starts at MAX.",TextStyle::Body,Some(GREEN))?;
        grid_metrics(root,2,&[
            ("Mean hits",&mean(a.hits,a.samples),GREEN),
            ("Mean ending coins",&mean(a.coins,a.samples),GOLD),
            ("MAX reached",&format!("{}/{}",a.completed,a.samples),ICE),
            ("Mean remaining deficit",&mean(a.deficit,a.samples),ICE),
        ])?;
        if r.objective==Objective::FastestMax{
            let time=planner::completed_mean(a,c.settings().horizon()).map(|s|planner_time(Some(s))).unwrap_or_else(||"—".to_owned());
            text(root,&lf!("{}: {}","{}: {}",tr("Mean MAX time (completed only)"),time),TextStyle::Body,None)?;
        }
        text(root,&lf!("{} independent validation runs · same as no purchases","{} независимых проверочных прогонов · как без покупок",a.samples),TextStyle::Muted,None)?;
    }else{
    let table=grid_node(3)?;
    for label in ["MODEL","PLAN","NO PURCHASES"]{dense_cell(&table,label,TextStyle::Label,None)?;}
    for (label,x,y) in [
        ("Mean hits",mean(a.hits,a.samples),mean(b.hits,b.samples)),
        ("Mean ending coins",mean(a.coins,a.samples),mean(b.coins,b.samples)),
        ("MAX reached",format!("{}/{}",a.completed,a.samples),format!("{}/{}",b.completed,b.samples)),
        ("Mean remaining deficit",mean(a.deficit,a.samples),mean(b.deficit,b.samples)),
    ]{
        dense_cell(&table,label,TextStyle::Body,None)?;
        dense_cell(&table,&x,TextStyle::Body,Some(ICE))?;
        dense_cell(&table,&y,TextStyle::Body,None)?;
    }
    if r.objective==Objective::FastestMax{
        dense_cell(&table,"Mean MAX time (completed only)",TextStyle::Body,None)?;
        for v in [a,b]{
            let time=planner::completed_mean(v,c.settings().horizon()).map(|s|planner_time(Some(s)))
                .unwrap_or_else(||"—".to_owned());
            dense_cell(&table,&time,TextStyle::Body,Some(ICE))?;
        }
    }
    text(root,"Plan vs no purchases · independent 16 runs",TextStyle::Label,None)?;
    root.insert(&table,None);
    }
    text(root,"Ending balance includes starting coins and subtracts purchases. Funding deficit is remaining upgrade cost minus balance, floored at zero.",TextStyle::Muted,None)?;
    if r.objective==Objective::FastestMax{
        text(root,"MAX time mean includes only completed runs; compare completion counts as well.",TextStyle::Muted,None)?;
        if r.training.completed==0{
            text(root,"No training run reached MAX; the search selected a funding-deficit fallback.",TextStyle::Body,Some(GOLD))?;
        }
    }
    if planner::validation_weaker(r){
        text(root,"The selected plan underperforms the no-purchase baseline on the evaluated goal. No reselection on validation runs.",TextStyle::Body,Some(GOLD))?;
    }
    if r.objective==Objective::FastestMax&&a.completed==0{
        text(root,"MAX not reached in validation runs.",TextStyle::Body,Some(GOLD))?;
    }
    let steps=planner::plan_steps(c.start(),&r.plan).map_err(|_|"Invalid cached planner sequence".to_owned())?;
    if !compact_max{planner_plan_summary(root,c,r)?;}
    if let Some(first)=steps.first(){
        text(root,&lf!("First planned purchase: {} Lv {} · {} coins","Первая покупка в плане: {} ур. {} · {} монет",
            tr(NAMES[first.index]),first.level,grouped(u128::from(first.cost))),TextStyle::Body,None)?;
    }
    if steps.is_empty(){
        if !compact_max{text(root,"No purchases selected.",TextStyle::Body,None)?;}
    }else{
        text(root,"Planned purchase order",TextStyle::Heading,Some(ICE))?;
        let table=grid_node(3)?;
        for label in ["UPGRADE","LEVEL","PRICE (COINS)"]{dense_cell(&table,label,TextStyle::Label,None)?;}
        for (i,s) in steps.iter().enumerate(){
            dense_cell(&table,&format!("{}. {}",i+1,tr(NAMES[s.index])),TextStyle::Body,None)?;
            dense_cell(&table,&s.level.to_string(),TextStyle::Body,Some(ICE))?;
            dense_cell(&table,&grouped(u128::from(s.cost)),TextStyle::Body,Some(GOLD))?;
        }
        root.insert(&table,None);
    }
    text(root,if r.exhaustive_training{"Exact on four search seeds only."}else{"Bounded heuristic, not globally optimal."},TextStyle::Muted,None)?;
    if r.reduced_search{
        text(root,&lf!("Reduced search · beam {} · {} training runs","Сокращённый поиск · ширина {} · {} поисковых прогонов",r.beam_width,r.training.samples),TextStyle::Label,Some(GOLD))?;
        text(root,"Reduced search may find a weaker plan; full horizon and validation unchanged.",TextStyle::Muted,None)?;
    }
    if crate::account_state(|owned|owned.economy_details.get()){
        text(root,&lf!("{} candidates · beam {} · {} training actions","{} вариантов · ширина {} · {} поисковых действий",r.candidates,r.beam_width,grouped(u128::from(r.training_actions))),TextStyle::Muted,None)?;
        text(root,"No forecast of rank or guaranteed rewards.",TextStyle::Muted,None)?;
    }
    Ok(())
}
fn planner_time(t:Option<u32>)->String{
    match t{
        Some(s)=>locale::precise_duration(PREFERENCES.get().language,u64::from(s)*1000),
        None=>tr("Not reached").to_owned(),
    }
}
fn planner_timing_table(root:&Node,rows:&[(&str,forecast::TimingDistribution)])->Result<(),String>{
    let language=PREFERENCES.get().language;
    for (label,t) in rows{
        text(root,label,TextStyle::Body,Some(ICE))?;
        text(root,&lf!("Reached: {}/{} runs","Достигли: {}/{} прогонов",t.reached,t.samples),TextStyle::Muted,None)?;
        let table=grid_node(3)?;
        for label in ["P10","P50","P90"]{cell(&table,label,TextStyle::Label,None)?;}
        for v in planner::timing_values(*t){
            cell(&table,&locale::forecast_quantile(language,v),TextStyle::Body,if v.is_some(){Some(ICE)}else{None})?;
        }
        root.insert(&table,None);
    }
    text(root,"— = not reached by horizon. Times are from scenario start; all runs count.",TextStyle::Muted,None)?;
    text(root,"P10 / P50 / P90 are model outcome quantiles, not confidence intervals.",TextStyle::Muted,None)?;
    Ok(())
}
fn planner_max_result(root:&Node,r:&planner::Results)->Result<(),String>{
    if let Some(strategy)=r.strategy(optimizer::Objective::FastestMax){
        planner_plan_summary(root,r.context(),strategy)?;
        text(root,&lf!("Strategy validation: {}/{} MAX completions","Проверка стратегии: {}/{} достигли MAX",
            strategy.held_out.completed,strategy.held_out.samples),TextStyle::Body,None)?;
    }
    let Some(f)=r.max_forecast()else{
        text(root,"No MAX forecast for this snapshot.",TextStyle::Muted,None)?;return Ok(());
    };
    text(root,"Time to MAX",TextStyle::Heading,Some(ICE))?;
    if !f.plan_can_reach_max{
        text(root,"Selected plan cannot reach MAX: some levels are not included.",TextStyle::Body,Some(GOLD))?;
        text(root,&lf!("Completed: {}/{} model runs","Завершено: {}/{} прогонов",f.timing.reached,f.timing.samples),TextStyle::Body,None)?;
    }else{
        planner_timing_table(root,&[("MAX reached",f.timing)])?;
    }
    text(root,&lf!("Horizon: {} · {} forecast runs","Горизонт: {} · {} прогнозных прогонов",display_span(u64::from(f.horizon)*1000),f.timing.samples),TextStyle::Muted,None)?;
    text(root,"Fixed Fastest MAX plan; no new search or guaranteed completion.",TextStyle::Muted,None)?;
    Ok(())
}
fn planner_payback_result(root:&Node,r:&planner::Results,index:usize)->Result<(),String>{
    let Some(f)=r.payback(index)else{
        text(root,"No payback calculation for this upgrade in this snapshot.",TextStyle::Muted,None)?;return Ok(());
    };
    let u=f.upgrade;
    text(root,&lf!("{} · Lv {} · {} coins","{} · ур. {} · {} монет",tr(NAMES[u.index]),u.level,grouped(u128::from(u.cost))),TextStyle::Heading,Some(ICE))?;
    text(root,&effect_change(u.index,u.from,u.to),TextStyle::Body,None)?;
    planner_timing_table(root,&[("Purchase",f.purchase),("First recovery",f.first_recovery),
        ("Sustained recovery",f.sustained_recovery)])?;
    let mean=|sum:i64|planner::signed_mean(sum,f.purchase.samples)
        .map(|x|locale::grouped_fixed(PREFERENCES.get().language,&format!("{x:+.1}"))).unwrap_or_else(||"—".to_owned());
    let coins=mean(f.ending_delta_sum);let hits=mean(f.hits_delta_sum);
    grid(root,&[("Mean balance difference",&coins,if f.ending_delta_sum<0{GOLD}else{GREEN}),
        ("Mean hit difference",&hits,if f.hits_delta_sum<0{GOLD}else{GREEN})])?;
    text(root,&lf!("Positive / equal / negative final difference: {} / {} / {}","Итоговая разница + / = / −: {} / {} / {}",f.profitable,f.tied,f.unprofitable),TextStyle::Body,None)?;
    if f.purchase.reached==0{text(root,"Upgrade not purchased in any model run.",TextStyle::Body,Some(GOLD))?;}
    for (label,sum,n) in [
        ("Mean time after purchase to first recovery",f.first_after_purchase_sum,f.first_recovery.reached),
        ("Mean time after purchase to sustained recovery",f.sustained_after_purchase_sum,f.sustained_recovery.reached),
    ]{
        let value=planner::recovered_mean(sum,n).map(|s|planner_time(Some(s)))
            .unwrap_or_else(||"—".to_owned());
        text(root,&lf!("{}: {} ({} recovered runs)","{}: {} (прогонов с возвратом: {})",tr(label),value,n),TextStyle::Body,None)?;
    }
    text(root,"Recovery means are conditional on recovery, not all runs.",TextStyle::Muted,None)?;
    text(root,"An equal ending balance may mean the upgrade was never purchased.",TextStyle::Muted,None)?;
    text(root,"Sustained recovery means no later loss through this horizon, not forever.",TextStyle::Muted,None)?;
    text(root,"One next-level purchase vs no purchases; price and saving time included.",TextStyle::Muted,None)?;
    Ok(())
}
pub(super) fn planner_view(root:&Node,t:&TrackerView,draft:&mut ScenarioDraft)->Result<(),String>{
    text(root,"Strategy planner",TextStyle::Heading,Some(ICE))?;
    text(root,"Offline model · Refresh does not calculate. No automatic game actions.",TextStyle::Muted,None)?;
    let pane=crate::account_state(|owned|owned.planner_pane.get());
    let nav=row()?;
    for (tag,label,p) in [(Hook::PlannerStrategyPane,"Strategy",PlannerPane::Strategy),
        (Hook::PlannerForecastPane,"MAX forecast",PlannerPane::Forecast),
        (Hook::PlannerPaybackPane,"Payback",PlannerPane::Payback)]{
        draft.action_button(&nav,tag,label,pane==p,false)?;
    }
    root.insert(&nav,None);
    let objective=crate::account_state(|owned|owned.planner_objective.get());
    let current=match planner_context(t){
        Ok(c)=>c,
        Err(e)=>{
            crate::account_state(|owned|crate::mutate_field(&owned.data.planner,|w|w.observe(None)));
            text(root,"Planner reference estimate unavailable.",TextStyle::Body,Some(GOLD))?;
            text(root,&planner_reason(e),TextStyle::Muted,None)?;
            draft.planner_form(root,pane==PlannerPane::Strategy)?;
            return Ok(());
        }
    };
    crate::account_state(|owned|crate::mutate_field(&owned.data.planner,|w|w.observe(Some(&current))));
    let index=crate::account_state(|owned|owned.planner_payback.get());
    // A compact preview of the exact retained result, never of the draft.
    // Leave detailed tables below the editable form.
    crate::account_state(|owned|crate::read_field(&owned.data.planner,|w|->Result<(),String>{
        let (r,outdated)=match w.view(Some(&current)){
            planner::View::Empty=>return Ok(()),
            planner::View::Current(r)=>(r,false),
            planner::View::Outdated(r)=>(r,true),
        };
        let summary=match pane{
            PlannerPane::Strategy=>r.strategy(objective).map(|r|{
                let a=r.held_out;
                let mean=|sum:u64|locale::grouped_fixed(PREFERENCES.get().language,&format!("{:.1}",sum as f64/f64::from(a.samples.max(1))));
                let goal=match r.objective{optimizer::Objective::Hits=>"Maximum hits",optimizer::Objective::Coins=>"Maximum coins",optimizer::Objective::FastestMax=>"Fastest MAX"};
                lf!("{} · Mean hits: {} · ending coins: {} · MAX: {}/{}","{} · Средние попадания: {} · итоговые монеты: {} · MAX: {}/{}",tr(goal),mean(a.hits),mean(a.coins),a.completed,a.samples)
            }),
            PlannerPane::Forecast=>r.max_forecast().map(|f|
                lf!("MAX reached: {}/{} · P50: {}","Достигли MAX: {}/{} · P50: {}",f.timing.reached,f.timing.samples,locale::forecast_quantile(PREFERENCES.get().language,f.timing.median))),
            PlannerPane::Payback=>r.payback(index).map(|f|
                lf!("{} Lv {} · sustained recovery P50 from start: {}","{} ур. {} · устойчивый возврат P50 от начала: {}",tr(NAMES[f.upgrade.index]),f.upgrade.level,locale::forecast_quantile(PREFERENCES.get().language,f.sustained_recovery.median))),
        };
        if let Some(summary)=summary{
            let c=r.context();let s=c.settings();
            text(root,if outdated{"Planner snapshot · outdated"}else{"Planner snapshot · matches at last redraw"},TextStyle::Label,Some(if outdated{GOLD}else{ICE}))?;
            text(root,&lf!("{}s · {} · {} · {} coins · {} snowballs","{} с · {} · {} · {} монет · {} снежков",s.interval(),locale::horizon_label(PREFERENCES.get().language,s.horizon()),tr(collect_policy_label(s.collect_policy())),grouped(u128::from(c.start().coins())),c.start().balls()),TextStyle::Muted,None)?;
            text(root,&summary,TextStyle::Body,Some(if outdated{GOLD}else{ICE}))?;
            divider(root)?;
        }
        Ok(())
    }))?;
    draft.planner_form(root,pane==PlannerPane::Strategy)?;
    let task=match pane{
        PlannerPane::Strategy=>planner::Task::Strategy(objective),
        PlannerPane::Forecast=>planner::Task::MaxForecast,
        PlannerPane::Payback=>planner::Task::Payback(index),
    };
    let bound=planner::task_bound(current,task);
    let allowed=bound<=planner::INTERACTIVE_ACTION_LIMIT;
    match pane{
        PlannerPane::Strategy=>{
            if let Some(profile)=planner::strategy_profile(current).filter(|p|p.reduced){
                text(root,&lf!("Reduced search · beam {} · {} training runs","Сокращённый поиск · ширина {} · {} поисковых прогонов",profile.beam_width,profile.training_samples),TextStyle::Label,Some(GOLD))?;
                text(root,"Reduced search may find a weaker plan; full horizon and validation unchanged.",TextStyle::Muted,None)?;
            }
            draft.calculation_button(root,Hook::PlannerCalculate,"Calculate strategy",true,allowed)?;
        },
        PlannerPane::Forecast=>{
            let (ready,frozen)=crate::account_state(|owned|crate::read_field(&owned.data.planner,|w|(planner::max_ready(w,&current),planner::frozen_max_ready(w,&current))));
            if current.remaining().count()==0{
                text(root,"Current account already MAX.",TextStyle::Body,Some(GREEN))?;
            }else if !ready{
                text(root,"Calculate Fastest MAX for these exact inputs first.",TextStyle::Body,Some(GOLD))?;
                draft.action_button(root,Hook::PlannerFindMax,"Open Fastest MAX strategy",false,false)?;
                if frozen{text(root,"Alternatively, calculate from the retained original snapshot below.",TextStyle::Muted,None)?;}
            }
            if current.remaining().count()!=0{
                draft.calculation_button(root,Hook::PlannerForecastCalculate,"Calculate MAX forecast",true,ready&&allowed)?;
            }
        },
        PlannerPane::Payback=>{
            let controls=row()?;
            for (i,tag) in [Hook::PlannerPayback0,Hook::PlannerPayback1,Hook::PlannerPayback2,Hook::PlannerPayback3].into_iter().enumerate(){
                draft.action_button(&controls,tag,NAMES[i],index==i,false)?;
            }
            root.insert(&controls,None);
            let maxed=current.remaining().levels[index]==0;
            if maxed{
                text(root,"Selected upgrade already MAX.",TextStyle::Body,Some(GREEN))?;
            }else{
                let tag=[Hook::PlannerPaybackCalculate0,Hook::PlannerPaybackCalculate1,Hook::PlannerPaybackCalculate2,Hook::PlannerPaybackCalculate3][index];
                draft.calculation_button(root,tag,"Calculate payback",true,allowed)?;
            }
        },
    }
    if !allowed{text(root,"Choose a shorter horizon: synchronous work limit.",TextStyle::Body,Some(GOLD))?;}
    text(root,"Both cooldowns initially ready; network delay excluded.",TextStyle::Muted,None)?;
    if crate::account_state(|owned|owned.economy_details.get()){
        text(root,&lf!("Work bound: {} / {} simulated actions","Оценка нагрузки: {} / {} действий модели",grouped(u128::from(bound)),grouped(u128::from(planner::INTERACTIVE_ACTION_LIMIT))),TextStyle::Muted,None)?;
    }
    divider(root)?;
    if pane==PlannerPane::Strategy{
        let goal=match objective{optimizer::Objective::Hits=>"Maximum hits",optimizer::Objective::Coins=>"Maximum coins",optimizer::Objective::FastestMax=>"Fastest MAX"};
        text(root,&lf!("Applied goal: {}","Применённая цель: {}",tr(goal)),TextStyle::Muted,None)?;
    }
    let render=|c:planner::Context,r:&planner::Results|->Result<(),String>{
        match pane{
            PlannerPane::Strategy=>{
                if let Some(result)=r.strategy(objective){planner_result(root,c,result)}
                else{text(root,"Planner has no calculation for this goal.",TextStyle::Muted,None)}
            },
            PlannerPane::Forecast=>{
                if c.remaining().count()==0{text(root,"Snapshot starts at MAX.",TextStyle::Body,Some(GREEN))}
                else{planner_max_result(root,r)}
            },
            PlannerPane::Payback=>planner_payback_result(root,r,index),
        }
    };
    crate::account_state(|owned|crate::read_field(&owned.data.planner,|w|{
        match w.view(Some(&current)){
            planner::View::Empty=>{
                text(root,"Planner reference snapshot",TextStyle::Label,None)?;
                planner_snapshot(root,current)?;
                // The forecast controls already explain why MAX needs no calculation.
                if pane!=PlannerPane::Forecast||current.remaining().count()!=0{
                    text(root,match pane{
                        PlannerPane::Strategy=>"Planner has no calculation for this goal.",
                        PlannerPane::Forecast=>"No MAX forecast for this snapshot.",
                        PlannerPane::Payback=>"No payback calculation for this upgrade in this snapshot.",
                    },TextStyle::Muted,None)?;
                }
            },
            planner::View::Current(r)=>{
                text(root,"Planner snapshot · matches at last redraw",TextStyle::Label,Some(ICE))?;
                planner_snapshot(root,current)?;
                render(current,r)?;
            },
            planner::View::Outdated(r)=>{
                text(root,"Planner snapshot · outdated",TextStyle::Heading,Some(GOLD))?;
                text(root,"Planner input changed; calculate again for current data.",TextStyle::Muted,None)?;
                text(root,"A calculation with new inputs replaces all results in the previous snapshot.",TextStyle::Muted,None)?;
                planner_snapshot(root,r.context())?;
                if pane==PlannerPane::Forecast&&planner::frozen_max_ready(w,&current){
                    text(root,"Only balance or inventory changed. Forecast uses the original inputs shown here, not the current account balance.",TextStyle::Body,Some(GOLD))?;
                    draft.calculation_button(root,Hook::PlannerFrozenMaxCalculate,"Calculate MAX for this snapshot",false,true)?;
                }
                render(r.context(),r)?;
            }
        }
        Ok::<(),String>(())
    }))?;
    Ok(())
}
pub(crate) fn planner_press(tag:Hook)->Result<(),String>{
    if !planner_active(){return Ok(());}
    if matches!(tag,Hook::PlannerCalculate|Hook::PlannerForecastCalculate|Hook::PlannerFrozenMaxCalculate|Hook::PlannerPaybackCalculate0|Hook::PlannerPaybackCalculate1|Hook::PlannerPaybackCalculate2|Hook::PlannerPaybackCalculate3)&&!require_applied(){return Ok(());}
    use optimizer::Objective;
    let edit=match tag{
        Hook::PlannerHits|Hook::PlannerCoins|Hook::PlannerMax if crate::account_state(|owned|owned.planner_pane.get())==PlannerPane::Strategy=>Some(Edit::Goal(match tag{Hook::PlannerHits=>Objective::Hits,Hook::PlannerCoins=>Objective::Coins,_=>Objective::FastestMax})),
        Hook::PlannerIntervalDown=>Some(Edit::Step(Field::Interval,-1)),
        Hook::PlannerIntervalUp=>Some(Edit::Step(Field::Interval,1)),
        Hook::PlannerHorizonDown=>Some(Edit::Step(Field::Horizon,-1)),
        Hook::PlannerHorizonUp=>Some(Edit::Step(Field::Horizon,1)),
        Hook::PlannerCollectAny=>Some(Edit::Policy(progression::CollectPolicy::AnySpace)),
        Hook::PlannerCollectFull=>Some(Edit::Policy(progression::CollectPolicy::FullYield)),
        Hook::PlannerReset=>Some(Edit::Reset),
        _=>None,
    };
    if let Some(edit)=edit{return scenario_edit(edit);}
    match tag{
        Hook::PlannerStrategyPane=>crate::account_state(|owned|owned.planner_pane.set(PlannerPane::Strategy)),
        Hook::PlannerForecastPane=>crate::account_state(|owned|owned.planner_pane.set(PlannerPane::Forecast)),
        Hook::PlannerPaybackPane=>crate::account_state(|owned|owned.planner_pane.set(PlannerPane::Payback)),
        Hook::PlannerFindMax if crate::account_state(|owned|owned.planner_pane.get())==PlannerPane::Forecast=>{
            scenario_edit(Edit::Goal(Objective::FastestMax))?;crate::account_state(|owned|owned.planner_pane.set(PlannerPane::Strategy));
        },
        Hook::PlannerPayback0|Hook::PlannerPayback1|Hook::PlannerPayback2|Hook::PlannerPayback3 if crate::account_state(|owned|owned.planner_pane.get())==PlannerPane::Payback=>{
            crate::account_state(|owned|owned.planner_payback.set(match tag{Hook::PlannerPayback0=>0,Hook::PlannerPayback1=>1,Hook::PlannerPayback2=>2,_=>3}));
        },
        Hook::PlannerFrozenMaxCalculate if crate::account_state(|owned|owned.planner_pane.get())==PlannerPane::Forecast=>{
            let current=crate::account_state(|owned|crate::read_field(&owned.data.tracker,|t|planner_context(&t.view()))).ok();
            let ticket=perf_begin();
            let result=crate::account_state(|owned|crate::mutate_field(&owned.data.planner,|w|w.calculate_frozen_max(current.as_ref())));
            perf_task(ticket,planner::Task::MaxForecast,&result,true);
            match result{
                Ok(planner::RunStatus::Computed{actions})=>write(Level::Info,&format!("Snowball Lab: frozen MAX calculation actions={actions}")),
                Ok(planner::RunStatus::Reused)=>{},
                Err(planner::RequestError::InteractiveBudget)=>notify("Choose a shorter horizon: synchronous work limit."),
                Err(_)=>notify("Original snapshot forecast unavailable; calculate a current strategy."),
            }
        },
        Hook::PlannerCalculate|Hook::PlannerForecastCalculate|Hook::PlannerPaybackCalculate0|Hook::PlannerPaybackCalculate1|Hook::PlannerPaybackCalculate2|Hook::PlannerPaybackCalculate3=>{
            let task=match (crate::account_state(|owned|owned.planner_pane.get()),tag){
                (PlannerPane::Strategy,Hook::PlannerCalculate)=>planner::Task::Strategy(crate::account_state(|owned|owned.planner_objective.get())),
                (PlannerPane::Forecast,Hook::PlannerForecastCalculate)=>planner::Task::MaxForecast,
                (PlannerPane::Payback,tag)=>{
                    let i=match tag{Hook::PlannerPaybackCalculate0=>0,Hook::PlannerPaybackCalculate1=>1,
                        Hook::PlannerPaybackCalculate2=>2,Hook::PlannerPaybackCalculate3=>3,_=>return Ok(())};
                    if i!=crate::account_state(|owned|owned.planner_payback.get()){return Ok(());}
                    planner::Task::Payback(i)
                },
                _=>return Ok(()),
            };
            let c=crate::account_state(|owned|crate::read_field(&owned.data.tracker,|t|planner_context(&t.view())));
            match c{
                Ok(c)=>{
                    if task==planner::Task::MaxForecast&&c.remaining().count()==0{return update(Hook::Economy);}
                    if let planner::Task::Payback(i)=task{
                        if c.remaining().levels[i]==0{return update(Hook::Economy);}
                    }
                    let ticket=perf_begin();
                    let result=crate::account_state(|owned|crate::mutate_field(&owned.data.planner,|w|match task{
                        planner::Task::Strategy(o)=>w.calculate_strategy_interactive(c,o),
                        _=>w.calculate_interactive(c,task),
                    }));
                    perf_task(ticket,task,&result,false);
                    match result{
                        Ok(planner::RunStatus::Computed{actions})=>write(Level::Info,&format!("Snowball Lab: planner calculation actions={actions}")),
                        Ok(planner::RunStatus::Reused)=>{},
                        Err(planner::RequestError::InteractiveBudget)=>notify("Choose a shorter horizon: synchronous work limit."),
                        Err(planner::RequestError::MissingMaxStrategy)=>notify("Calculate Fastest MAX for these exact inputs first."),
                        Err(_)=>notify("Planner calculation unavailable."),
                    }
                },
                Err(_)=>{crate::account_state(|owned|crate::mutate_field(&owned.data.planner,|w|w.observe(None)));notify("Planner calculation unavailable.");}
            }
        },
        _=>return Ok(()),
    }
    update(Hook::Economy)
}

