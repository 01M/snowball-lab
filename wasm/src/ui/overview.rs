//! Account snapshot, upgrades and current-segment overview.
use crate::{
    FRESHNESS, SHOP, ICE, GOLD, GREEN, VIOLET, ui_state,
    decimal_ui, display_effect, display_span, grouped, receipt_label, russian, tr,
};
use crate::core::{NAMES, Stats, TrackerView};
use crate::sunbird::plugin::{host::now, ui::{Node, TextStyle}};
use super::components::{
    AIM_ICON, MITTEN_ICON, POCKET_ICON, SHOVEL_ICON, compact_column, divider,
    grid_node, inventory_bar, row, text, upgrade_card,
};

/// Put primary totals in a direct wrapping row, leaving the full-width
/// grid for metrics that actually need a bar. No guessed column weights.
pub(crate) fn overview_metrics(root:&Node,s:&Stats)->Result<(),String>{
    let primary=row()?;
    text(&primary,&lf!("Balance: {}","Баланс: {}",grouped(u128::from(s.coins))),TextStyle::Heading,Some(GOLD))?;
    text(&primary,&lf!("Total hits: {}","Всего попаданий: {}",grouped(u128::from(s.hits))),TextStyle::Heading,Some(GREEN))?;
    root.insert(&primary,None);
    let indicators=grid_node(2)?;
    let inv=compact_column()?;
    text(&inv,"INVENTORY",TextStyle::Label,None)?;
    text(&inv,&format!("{} / {}",s.balls,s.capacity),TextStyle::Heading,Some(ICE))?;
    inventory_bar(&inv,"INVENTORY",s.balls,s.capacity)?;
    indicators.insert(&inv,None);
    let acc=compact_column()?;
    text(&acc,"ACCURACY",TextStyle::Label,None)?;
    let accuracy=ui_state::accuracy(s.hits,s.misses).map_or("—".to_owned(),|p|decimal_ui(format!("{p:.1}%")));
    text(&acc,&accuracy,TextStyle::Heading,Some(VIOLET))?;
    if let Some(fill)=ui_state::accuracy_fill(s.hits,s.misses){
        inventory_bar(&acc,"ACCURACY",fill,1000)?;
    }else{text(&acc,"No recorded throws",TextStyle::Muted,None)?;}
    indicators.insert(&acc,None);root.insert(&indicators,None);
    text(root,&lf!("Misses: {} · Listed chance: {}%","Промахи: {} · Заявленный шанс: {}%",grouped(u128::from(s.misses)),s.chance),TextStyle::Body,None)?;
    text(root,&lf!("Collected: {} · Times hit by others: {}","Собрано: {} · Попадания по вам: {}",grouped(u128::from(s.collected)),grouped(u128::from(s.times_hit))),TextStyle::Muted,None)?;
    Ok(())
}
pub(super) fn freshness_details(root:&Node)->Result<(),String>{
    let freshness=FRESHNESS.get();let clock=now();
    let stamp=|t:Option<u64>|t.map_or(tr("Not observed this account session").to_owned(),|ms|receipt_label(ms,clock));
    text(root,&lf!("Last accepted state: {}","Последнее принятое состояние: {}",stamp(freshness.accepted)),TextStyle::Body,None)?;
    text(root,&lf!("Last verified /stats: {}","Последний подтверждённый /stats: {}",stamp(freshness.stats)),TextStyle::Body,None)?;
    text(root,"Receipt age is not a freshness guarantee. Refresh redraws local data only.",TextStyle::Muted,None)?;
    Ok(())
}
pub(crate) fn overview_receipt(root:&Node)->Result<(),String>{
    let (label,color)=match ui_state::receipt_age(FRESHNESS.get().accepted,now()){
        ui_state::ReceiptAge::Elapsed(age)=>(lf!("Accepted snapshot · {} ago","Данные получены · {} назад",display_span(age)),GREEN),
        ui_state::ReceiptAge::Unknown=>(tr("Accepted snapshot · receipt time unavailable").to_owned(),GOLD),
        ui_state::ReceiptAge::ClockReversed=>(tr("Accepted snapshot · clock moved backwards").to_owned(),GOLD),
    };
    text(root,&label,TextStyle::Label,Some(color))
}
pub(crate) fn overview_view(root:&Node,t:&TrackerView,s:&Stats)->Result<(),String>{
    // Primary snapshot values first, then upgrades; session context
    // stays secondary. Stale and historical warnings remain visible.
    overview_metrics(root,s)?;
    divider(root)?;text(root,"Upgrades",TextStyle::Heading,None)?;
    let ups=grid_node(2)?;
    let shovel=if t.stale.is_none(){
        SHOP.with_borrow(|q|q.as_ref().and_then(|q|q.input(s)).map(|i|i.current[1]))
    }else{None};
    let effects=[
        display_effect(0,s.capacity),
        shovel.map_or_else(||tr("Current effect unknown · /upgrade").to_owned(),|n|display_effect(1,n)),
        display_effect(2,s.chance),
        display_effect(3,s.cooldown),
    ];
    for (i,path) in [POCKET_ICON,SHOVEL_ICON,AIM_ICON,MITTEN_ICON].into_iter().enumerate(){
        let card=upgrade_card(NAMES[i],s.upgrades[i].0,s.upgrades[i].1,path,t.stale.is_none())?;
        text(&card,&effects[i],TextStyle::Body,None)?;
        ups.insert(&card,None);
    }
    root.insert(&ups,None);divider(root)?;
    let summary=if t.stale.is_some(){tr("Review paused until a fresh /stats.").to_owned()}
        else if let Some(p)=ui_state::accuracy(t.review.hits,t.review.misses){
            decimal_ui(lf!("Accuracy: {p:.1}% · {} throws","Точность: {p:.1}% · бросков {}",grouped(u128::from(t.review.throws()))))
        }else{tr("No recorded throws").to_owned()};
    let segment=row()?;
    text(&segment,"Current segment",TextStyle::Label,None)?;
    text(&segment,&summary,TextStyle::Body,if t.stale.is_some(){Some(GOLD)}else{None})?;
    root.insert(&segment,None);
    Ok(())
}
