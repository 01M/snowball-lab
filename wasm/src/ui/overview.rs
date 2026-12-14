//! Account snapshot, upgrades and current-segment overview.
use crate::{account_state, read_field, preferences, Hook};
use crate::{
    ICE, GOLD, GREEN, VIOLET, catalog, ui_state,
    decimal_ui, display_effect, display_span, grouped, receipt_label, russian, tr,
};
use crate::core::{NAMES, Stats, TrackerView};
use crate::sunbird::plugin::{host::now, ui::{Component, Node, Progress, Text, TextStyle}};
use super::components::{
    AIM_ICON, MITTEN_ICON, POCKET_ICON, SHOVEL_ICON, compact_column, divider,
    grid_node, inventory_bar_handle, metric_column, node, row, text, upgrade_card,
};

/// Existing native text nodes are updated only when their visible value changes.
pub(crate) struct LiveText{
    node:Node,
    value:String,
    style:TextStyle,
    color:Option<u32>,
}
impl LiveText{
    fn new(parent:&Node,value:&str,style:TextStyle,color:Option<u32>)->Result<Self,String>{
        let value=tr(value).to_owned();
        let node=node(Hook::Static,Component::Text(Text{value:value.clone(),style,color}))?;
        parent.insert(&node,None);
        Ok(Self{node,value,style,color})
    }
    fn set(&mut self,value:&str,color:Option<u32>)->Result<(),String>{
        let value=tr(value);
        if self.value==value&&self.color==color{return Ok(());}
        self.node.update(&Component::Text(Text{value:value.to_owned(),style:self.style,color}))
            .map_err(|e|e.name().to_owned())?;
        self.value=value.to_owned();self.color=color;Ok(())
    }
}
struct MetricLabels{
    balance:String,hits:String,inventory:String,collected:String,
    accuracy:String,accuracy_detail:String,times_hit:String,
}
impl MetricLabels{
    fn new(s:&Stats)->Self{
        Self{
            balance:grouped(u128::from(s.coins)),
            hits:grouped(u128::from(s.hits)),
            inventory:format!("{} / {}",s.balls,s.capacity),
            collected:lf!("Collected: {}","Собрано: {}",grouped(u128::from(s.collected))),
            accuracy:ui_state::accuracy(s.hits,s.misses).map_or("—".to_owned(),|p|decimal_ui(format!("{p:.1}%"))),
            accuracy_detail:lf!("Misses: {} · Listed chance: {}%","Промахи: {} · Заявленный шанс: {}%",grouped(u128::from(s.misses)),s.chance),
            times_hit:lf!("Times hit by others: {}","Попадания по вам: {}",grouped(u128::from(s.times_hit))),
        }
    }
}
pub(crate) struct OverviewMetrics{
    balance:LiveText,hits:LiveText,inventory:LiveText,collected:LiveText,
    accuracy:LiveText,accuracy_detail:LiveText,times_hit:LiveText,
    inventory_bar:Option<Node>,accuracy_bar:Option<Node>,
}
/// Keep the accepted two-column layout and retain only the dynamic handles.
pub(crate) fn overview_metrics(root:&Node,s:&Stats)->Result<OverviewMetrics,String>{
    let labels=MetricLabels::new(s);
    let totals=grid_node(2)?;
    let balance_col=metric_column()?;
    text(&balance_col,"BALANCE",TextStyle::Label,None)?;
    let balance=LiveText::new(&balance_col,&labels.balance,TextStyle::Heading,Some(GOLD))?;
    totals.insert(&balance_col,None);
    let hits_col=metric_column()?;
    text(&hits_col,"TOTAL HITS",TextStyle::Label,None)?;
    let hits=LiveText::new(&hits_col,&labels.hits,TextStyle::Heading,Some(GREEN))?;
    totals.insert(&hits_col,None);
    root.insert(&totals,None);
    let indicators=grid_node(2)?;
    let inv=compact_column()?;
    text(&inv,"INVENTORY",TextStyle::Label,None)?;
    let inventory=LiveText::new(&inv,&labels.inventory,TextStyle::Heading,Some(ICE))?;
    let inventory_bar=inventory_bar_handle(&inv,"INVENTORY",s.balls,s.capacity)?;
    let collected=LiveText::new(&inv,&labels.collected,TextStyle::Muted,None)?;
    indicators.insert(&inv,None);
    let acc=compact_column()?;
    text(&acc,"ACCURACY",TextStyle::Label,None)?;
    let accuracy=LiveText::new(&acc,&labels.accuracy,TextStyle::Heading,Some(VIOLET))?;
    let accuracy_bar=if let Some(fill)=ui_state::accuracy_fill(s.hits,s.misses){
        inventory_bar_handle(&acc,"ACCURACY",fill,1000)?
    }else{text(&acc,"No recorded throws",TextStyle::Muted,None)?;None};
    let accuracy_detail=LiveText::new(&acc,&labels.accuracy_detail,TextStyle::Muted,None)?;
    indicators.insert(&acc,None);root.insert(&indicators,None);
    let times_hit=LiveText::new(root,&labels.times_hit,TextStyle::Muted,None)?;
    Ok(OverviewMetrics{balance,hits,inventory,collected,accuracy,accuracy_detail,times_hit,inventory_bar,accuracy_bar})
}
fn set_bar(node:&Node,label:&str,previous:u32,current:u32,max:u32)->Result<(),String>{
    let old=ui_state::progress_fraction(previous,max);
    let value=ui_state::progress_fraction(current,max).ok_or_else(||"Missing progress denominator".to_owned())?;
    if old!=Some(value){
        node.update_progress(&Progress{value,label:tr(label).to_owned()}).map_err(|e|e.name().to_owned())?;
    }
    Ok(())
}
impl OverviewMetrics{
    fn refresh(&mut self,old:&Stats,s:&Stats)->Result<bool,String>{
        let (Some(inv),Some(acc))=(&self.inventory_bar,&self.accuracy_bar) else{return Ok(false);};
        let (Some(old_fill),Some(fill))=(ui_state::accuracy_fill(old.hits,old.misses),ui_state::accuracy_fill(s.hits,s.misses)) else{return Ok(false);};
        let labels=MetricLabels::new(s);
        self.balance.set(&labels.balance,Some(GOLD))?;
        self.hits.set(&labels.hits,Some(GREEN))?;
        self.inventory.set(&labels.inventory,Some(ICE))?;
        self.collected.set(&labels.collected,None)?;
        self.accuracy.set(&labels.accuracy,Some(VIOLET))?;
        self.accuracy_detail.set(&labels.accuracy_detail,None)?;
        self.times_hit.set(&labels.times_hit,None)?;
        set_bar(inv,"INVENTORY",old.balls,s.balls,s.capacity)?;
        set_bar(acc,"ACCURACY",old_fill,fill,1000)?;
        Ok(true)
    }
}
pub(super) fn freshness_details(root:&Node)->Result<(),String>{
    let freshness=account_state(|owned|owned.data.freshness.get());let clock=now();
    let stamp=|t:Option<u64>|t.map_or(tr("Not observed this account session").to_owned(),|ms|receipt_label(ms,clock));
    text(root,&lf!("Last accepted state: {}","Последнее принятое состояние: {}",stamp(freshness.accepted)),TextStyle::Body,None)?;
    text(root,&lf!("Last verified /stats: {}","Последний подтверждённый /stats: {}",stamp(freshness.stats)),TextStyle::Body,None)?;
    text(root,"Receipt age is not a freshness guarantee. Refresh redraws local data only.",TextStyle::Muted,None)?;
    Ok(())
}
fn overview_receipt_value()->(String,u32){
    match ui_state::receipt_age(account_state(|owned|owned.data.freshness.get()).accepted,now()){
        ui_state::ReceiptAge::Elapsed(age)=>(lf!("Accepted snapshot · age at redraw: {}","Данные получены · возраст при обновлении: {}",display_span(age)),GREEN),
        ui_state::ReceiptAge::Unknown=>(tr("Accepted snapshot · receipt time unavailable").to_owned(),GOLD),
        ui_state::ReceiptAge::ClockReversed=>(tr("Accepted snapshot · clock moved backwards").to_owned(),GOLD),
    }
}
pub(crate) fn overview_receipt(root:&Node)->Result<LiveText,String>{
    let (label,color)=overview_receipt_value();
    LiveText::new(root,&label,TextStyle::Label,Some(color))
}
fn upgrade_effects(t:&TrackerView,s:&Stats)->[String;4]{
    let shovel=if t.stale.is_some(){None}else{
        account_state(|owned|read_field(&owned.data.shop,|q|match q.as_ref(){
            Some(q)=>q.input(s).map(|i|display_effect(1,i.current[1])),
            None=>account_state(|owned|read_field(&owned.data.history,|h|{
                let account=account_state(|owned|owned.data.user);
                let quotes=h.as_ref().filter(|h|Some(h.account)==account).map(|h|h.quotes.as_slice()).unwrap_or(&[]);
                catalog::reference_shovel(s,quotes,account_state(|owned|owned.data.shop_evidence.get()))
                    .map(|n|lf!("{} · reference","{} · справочник",display_effect(1,n)))
            })),
        }))
    };
    [
        display_effect(0,s.capacity),
        shovel.unwrap_or_else(||tr("Current effect unknown · /upgrade").to_owned()),
        display_effect(2,s.chance),
        display_effect(3,s.cooldown),
    ]
}
pub(crate) fn stats_upgrades(root:&Node,t:&TrackerView,s:&Stats)->Result<(),String>{
    render_upgrades(root,t,s,&upgrade_effects(t,s))
}
fn render_upgrades(root:&Node,t:&TrackerView,s:&Stats,effects:&[String;4])->Result<(),String>{
    text(root,"Upgrades",TextStyle::Heading,Some(ICE))?;
    let ups=grid_node(2)?;
    for (i,path) in [POCKET_ICON,SHOVEL_ICON,AIM_ICON,MITTEN_ICON].into_iter().enumerate(){
        let card=upgrade_card(NAMES[i],s.upgrades[i].0,s.upgrades[i].1,path,t.stale.is_none())?;
        text(&card,&effects[i],TextStyle::Muted,None)?;
        ups.insert(&card,None);
    }
    root.insert(&ups,None);Ok(())
}
fn segment_summary(t:&TrackerView)->String{
    if t.stale.is_some(){tr("Review paused until a fresh /stats.").to_owned()}
    else if let Some(p)=ui_state::accuracy(t.review.hits,t.review.misses){
        decimal_ui(lf!("Accuracy: {p:.1}% · {} throws","Точность: {p:.1}% · бросков {}",grouped(u128::from(t.review.throws()))))
    }else{tr("No recorded throws").to_owned()}
}
/// Owned by the attached page, never the account or persistent storage.
pub(crate) struct OverviewLive{
    receipt:LiveText,metrics:OverviewMetrics,segment:LiveText,
    previous:Stats,effects:[String;4],language:crate::locale::Language,
}
impl OverviewLive{
    /// Keep native IDs for ordinary observations. Changes in provenance,
    /// language, structure or fallback renderer rebuild normally.
    pub(crate) fn refresh(&mut self,t:&TrackerView)->Result<bool,String>{
        let Some(s)=t.state.as_ref().filter(|_|t.stale.is_none()) else{return Ok(false);};
        if self.language!=preferences().language
            ||!ui_state::same_overview_shape(&self.previous,s)
            ||self.effects!=upgrade_effects(t,s){return Ok(false);}
        if !self.metrics.refresh(&self.previous,s)?{return Ok(false);}
        let (label,color)=overview_receipt_value();
        self.receipt.set(&label,Some(color))?;
        self.segment.set(&segment_summary(t),None)?;
        self.previous=s.clone();
        Ok(true)
    }
}
pub(crate) fn overview_view(root:&Node,t:&TrackerView,s:&Stats,receipt:Option<LiveText>)->Result<Option<OverviewLive>,String>{
    let metrics=overview_metrics(root,s)?;
    let effects=upgrade_effects(t,s);
    divider(root)?;render_upgrades(root,t,s,&effects)?;divider(root)?;
    let summary=segment_summary(t);
    let segment=row()?;
    text(&segment,"Current segment",TextStyle::Label,None)?;
    let segment_value=LiveText::new(&segment,&summary,TextStyle::Body,if t.stale.is_some(){Some(GOLD)}else{None})?;
    root.insert(&segment,None);
    Ok(receipt.map(|receipt|OverviewLive{receipt,metrics,segment:segment_value,
        previous:s.clone(),effects,language:preferences().language}))
}
