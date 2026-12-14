//! Account snapshot, upgrades and current-segment overview.
use crate::{
    ICE, GOLD, GREEN, VIOLET, catalog, ui_state,
    decimal_ui, display_effect, display_span, grouped, receipt_label, russian, tr,
};
use crate::core::{NAMES, Stats, TrackerView};
use crate::sunbird::plugin::{host::now, ui::{Node, TextStyle}};
use super::components::{
    AIM_ICON, MITTEN_ICON, POCKET_ICON, SHOVEL_ICON, compact_column, divider,
    grid_metrics, grid_node, inventory_bar, row, text, upgrade_card,
};

/// Use the same aligned two-column composition for totals and indicators.
/// Each value has its own label; color supplements, not replaces, meaning.
pub(crate) fn overview_metrics(root:&Node,s:&Stats)->Result<(),String>{
    grid_metrics(root,2,&[("BALANCE",&grouped(u128::from(s.coins)),GOLD),
        ("TOTAL HITS",&grouped(u128::from(s.hits)),GREEN)])?;
    let indicators=grid_node(2)?;
    let inv=compact_column()?;
    text(&inv,"INVENTORY",TextStyle::Label,None)?;
    text(&inv,&format!("{} / {}",s.balls,s.capacity),TextStyle::Heading,Some(ICE))?;
    inventory_bar(&inv,"INVENTORY",s.balls,s.capacity)?;
    text(&inv,&lf!("Collected: {}","Собрано: {}",grouped(u128::from(s.collected))),TextStyle::Muted,None)?;
    indicators.insert(&inv,None);
    let acc=compact_column()?;
    text(&acc,"ACCURACY",TextStyle::Label,None)?;
    let accuracy=ui_state::accuracy(s.hits,s.misses).map_or("—".to_owned(),|p|decimal_ui(format!("{p:.1}%")));
    text(&acc,&accuracy,TextStyle::Heading,Some(VIOLET))?;
    if let Some(fill)=ui_state::accuracy_fill(s.hits,s.misses){
        inventory_bar(&acc,"ACCURACY",fill,1000)?;
    }else{text(&acc,"No recorded throws",TextStyle::Muted,None)?;}
    text(&acc,&lf!("Misses: {} · Listed chance: {}%","Промахи: {} · Заявленный шанс: {}%",grouped(u128::from(s.misses)),s.chance),TextStyle::Body,None)?;
    indicators.insert(&acc,None);root.insert(&indicators,None);
    text(root,&lf!("Times hit by others: {}","Попадания по вам: {}",grouped(u128::from(s.times_hit))),TextStyle::Muted,None)?;
    Ok(())
}
pub(super) fn freshness_details(root:&Node)->Result<(),String>{
    let freshness=crate::account_state(|owned|owned.data.freshness.get());let clock=now();
    let stamp=|t:Option<u64>|t.map_or(tr("Not observed this account session").to_owned(),|ms|receipt_label(ms,clock));
    text(root,&lf!("Last accepted state: {}","Последнее принятое состояние: {}",stamp(freshness.accepted)),TextStyle::Body,None)?;
    text(root,&lf!("Last verified /stats: {}","Последний подтверждённый /stats: {}",stamp(freshness.stats)),TextStyle::Body,None)?;
    text(root,"Receipt age is not a freshness guarantee. Refresh redraws local data only.",TextStyle::Muted,None)?;
    Ok(())
}
pub(crate) fn overview_receipt(root:&Node)->Result<(),String>{
    let (label,color)=match ui_state::receipt_age(crate::account_state(|owned|owned.data.freshness.get()).accepted,now()){
        ui_state::ReceiptAge::Elapsed(age)=>(lf!("Accepted snapshot · age at redraw: {}","Данные получены · возраст при обновлении: {}",display_span(age)),GREEN),
        ui_state::ReceiptAge::Unknown=>(tr("Accepted snapshot · receipt time unavailable").to_owned(),GOLD),
        ui_state::ReceiptAge::ClockReversed=>(tr("Accepted snapshot · clock moved backwards").to_owned(),GOLD),
    };
    text(root,&label,TextStyle::Label,Some(color))
}
pub(crate) fn stats_upgrades(root:&Node,t:&TrackerView,s:&Stats)->Result<(),String>{
    text(root,"Upgrades",TextStyle::Heading,Some(ICE))?;
    let ups=grid_node(2)?;
    let shovel=if t.stale.is_some(){None}else{
        crate::account_state(|owned|crate::read_field(&owned.data.shop,|q|match q.as_ref(){
            Some(q)=>q.input(s).map(|i|display_effect(1,i.current[1])),
            None=>crate::account_state(|owned|crate::read_field(&owned.data.history,|h|{
                let account=crate::account_state(|owned|owned.data.user);
                let quotes=h.as_ref().filter(|h|Some(h.account)==account).map(|h|h.quotes.as_slice()).unwrap_or(&[]);
                catalog::reference_shovel(s,quotes,crate::account_state(|owned|owned.data.shop_evidence.get()))
                    .map(|n|lf!("{} · reference","{} · справочник",display_effect(1,n)))
            })),
        }))
    };
    let effects=[
        display_effect(0,s.capacity),
        shovel.unwrap_or_else(||tr("Current effect unknown · /upgrade").to_owned()),
        display_effect(2,s.chance),
        display_effect(3,s.cooldown),
    ];
    for (i,path) in [POCKET_ICON,SHOVEL_ICON,AIM_ICON,MITTEN_ICON].into_iter().enumerate(){
        let card=upgrade_card(NAMES[i],s.upgrades[i].0,s.upgrades[i].1,path,t.stale.is_none())?;
        text(&card,&effects[i],TextStyle::Body,None)?;
        ups.insert(&card,None);
    }
    root.insert(&ups,None);Ok(())
}
pub(crate) fn overview_view(root:&Node,t:&TrackerView,s:&Stats)->Result<(),String>{
    overview_metrics(root,s)?;
    divider(root)?;stats_upgrades(root,t,s)?;divider(root)?;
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
