//! Session presentation, retained history and explicit journal export.
use crate::{account_state, read_field, preferences};
use crate::{
    Hook, HistoryKind, SessionSection, PAGE, JOURNAL_FILTERS, ICE, GREEN, GOLD, VIOLET, archive_count, chart_text, decimal_ui,
    display_span, grouped, history_controls, journal, journal_count, locale,
    notify, russian, sync_account, tr, ui_state,
};
use crate::archive::Archive;
use crate::board::{PlotSize, utc, utc_cell, local_receipt};
use crate::core::{Stats, TrackerView};
use crate::journal::{BalanceAxis, BalanceCoverage, BalanceWindow};
use crate::sunbird::plugin::{host::local_offset,ui::{Align, Component, Node, Space, TextStyle, copy}};
use super::components::{
    button, cell, chart_size_button, choice_group, compact_column, dense_cell, divider,
    grid_metrics, grid_node, inventory_bar, node, plot_grid, row, stack, text,
};

/// Display only; export, storage, elapsed time and ordering stay UTC/raw.
pub(crate) fn session_time(ms:u64,in_table:bool)->String{
    if account_state(|owned|owned.session_local_time.get()){local_receipt(ms,local_offset(ms))}
    else if in_table{utc_cell(ms)}else{utc(ms)}
}
pub(crate) fn session_time_controls(root:&Node)->Result<(),String>{
    let section=node(Hook::Static,Component::Column(stack(Space::Sm,Align::Stretch,false)))?;
    let controls=row()?;
    text(&controls,"Time zone",TextStyle::Label,None)?;
    let local=account_state(|owned|owned.session_local_time.get());
    choice_group(&controls,Hook::SessionClockTabs,&[(Hook::SessionUtc,"UTC",!local),(Hook::SessionLocal,"Local time",local)])?;
    section.insert(&controls,None);
    if local{text(&section,"Local timestamps include their UTC offset; unavailable offsets use UTC.",TextStyle::Muted,None)?;}
    let review=account_state(|owned|read_field(&owned.session_section,|section|*section==SessionSection::Review));
    if review{crate::live_control(&section,Hook::Session)?;}
    root.insert(&section,None);
    if review{divider(root)?;}
    Ok(())
}
fn flow(value:i128)->String{locale::signed_wide(preferences().language,value)}
const BALANCE_SCOPES:[(Hook,&str);4]=[(Hook::Balance15m,"15m"),(Hook::Balance1h,"1h"),(Hook::BalanceAll,"All"),(Hook::BalanceCurrent,"Current segment")];
fn balance_scope()->BalanceWindow{
    match account_state(|owned|owned.balance_scope.get()){
        Hook::Balance15m=>BalanceWindow::Minutes15,
        Hook::Balance1h=>BalanceWindow::Hour1,
        Hook::BalanceCurrent=>BalanceWindow::Current(account_state(|owned|read_field(&owned.data.tracker,|t|t.segment))),
        _=>BalanceWindow::All,
    }
}
fn journal_methodology(root:&Node,details:bool)->Result<(),String>{
    if details{
        text(root,"Totals cover recorded events only. The journal keeps the latest 1,024 entries. Missing activity cannot be recovered.",TextStyle::Muted,None)?;
    }
    Ok(())
}
pub(crate) fn journal_summary_view(root:&Node)->Result<(),String>{
    let (size,is_text)=account_state(|owned|owned.balance_chart.get());let window=balance_scope();let details=account_state(|owned|owned.session_details.get());
    let axis=account_state(|owned|owned.balance_axis.get());
    let data=account_state(|owned|read_field(&owned.data.journal,|j|j.as_ref().map(|j|(j.cumulative(),j.summary(),
        match (axis,window){
            (BalanceAxis::Time,BalanceWindow::All)=>j.balance_plot(size),
            (BalanceAxis::Time,_)=>j.balance_plot_window(size,window),
            _=>j.balance_plot_axis(size,window,axis),
        },j.balance_coverage(window)))));
    let Some((total,s,plot,coverage))=data else{
        text(root,account_state(|owned|read_field(&owned.data.journal_status,|s|s.label())),TextStyle::Muted,None)?;
        text(root,"Journal unavailable; no historical totals inferred.",TextStyle::Muted,None)?;
        return journal_methodology(root,details);
    };
    let status=account_state(|owned|read_field(&owned.data.journal_status,|s|*s));
    if s.observations==0{
        text(root,status.label(),TextStyle::Muted,None)?;
        text(root,if ui_state::storage_count_known(status){"No retained observations yet."}else{"Journal unavailable; no historical totals inferred."},TextStyle::Muted,None)?;
        return journal_methodology(root,details);
    }
    if ui_state::storage_display(status).1{text(root,status.label(),TextStyle::Muted,Some(GOLD))?;}
    let all_retained=ui_state::all_events_retained(total.observations,s.observations);
    // Cumulative scope is independent of the chart filter. Show financial
    // totals once, before the graph, and keep the remaining KPIs below it.
    text(root,&lf!("Recorded journal · {} observations","Журнал · {} наблюдений",grouped(u128::from(total.observations))),TextStyle::Heading,Some(ICE))?;
    grid_metrics(root,4,&[
        ("EARNED",&flow(total.earned() as i128),GREEN),
        ("SPENT",&flow(-i128::from(total.spent)),GOLD),
        ("NET OBSERVED FLOW",&flow(total.net()),ICE),
        ("PURCHASES",&grouped(u128::from(total.purchases)),VIOLET),
    ])?;
    text(root,"Balance history",TextStyle::Heading,Some(ICE))?;
    let controls=node(Hook::Static,Component::Row(stack(Space::Lg,Align::Center,true)))?;
    let scopes=row()?;
    let scope=account_state(|owned|owned.balance_scope.get());
    text(&scopes,"Chart scope",TextStyle::Label,None)?;
    choice_group(&scopes,Hook::BalanceScopeTabs,&BALANCE_SCOPES.map(|(tag,label)|(tag,label,scope==tag)))?;
    controls.insert(&scopes,None);
    let axis_group=row()?;
    text(&axis_group,"X axis",TextStyle::Label,None)?;
    choice_group(&axis_group,Hook::BalanceAxisTabs,&[(Hook::BalanceTimeAxis,"Time",axis==BalanceAxis::Time),
        (Hook::BalanceObservationAxis,"Observations",axis==BalanceAxis::Observations)])?;
    controls.insert(&axis_group,None);
    root.insert(&controls,None);
    text(root,"Chart periods end at last receipt; totals unchanged.",TextStyle::Muted,None)?;
    if matches!(window,BalanceWindow::Current(_))&&account_state(|owned|read_field(&owned.data.tracker,|t|t.stale.is_some())){
        text(root,"Current segment paused; saved observations only.",TextStyle::Muted,Some(GOLD))?;
    }
    if let Some(p)=plot{
        // Compact chart metadata; the wrapping row preserves both labels on narrower hosts.
        let metadata=row()?;
        text(&metadata,&lf!("{} observations · {} plotted segments","Наблюдений: {} · сегментов на графике: {}",grouped(p.count as u128),grouped(p.segment_count() as u128)),TextStyle::Body,None)?;
        text(&metadata,&format!("{} → {}",session_time(p.first,false),session_time(p.last,false)),TextStyle::Muted,None)?;
        root.insert(&metadata,None);
        text(root,if axis==BalanceAxis::Time{"X = elapsed receipt time."}else{"X = observation order, not elapsed time. Pauses are compressed."},TextStyle::Muted,None)?;
        chart_size_button(root,size,is_text,false)?;
        text(root,&lf!("Upper bound: {} coins","Верхняя граница: {} монет",grouped(u128::from(p.max))),TextStyle::Label,Some(ICE))?;
        if is_text{
            let (cols,lines)=match size{PlotSize::Compact=>(42,4),PlotSize::Wide=>(72,8)};
            let graph=chart_text::render(&p.runs,(size.width(),size.height()),cols,lines);
            text(root,&graph,TextStyle::Code,None)?;
        }else{plot_grid(root,size,|x,y|p.tile(x,y))?;}
        text(root,&lf!("Lower bound: {} coins · elapsed {}","Нижняя граница: {} монет · интервал {}",grouped(u128::from(p.min)),display_span(p.last-p.first)),TextStyle::Label,Some(ICE))?;
        text(root,if is_text{"Segment gaps · small gaps may merge at text resolution."}else{"Segment gaps · large dots mark boundaries."},TextStyle::Muted,None)?;
        if details{
            text(root,if is_text{"Separate observation segments; small gaps may merge at text resolution. Latest nondecreasing receipt-time range only."}else{"Large dots mark segment boundaries; gaps are not connected. Only the latest nondecreasing receipt-time range is plotted."},TextStyle::Muted,None)?;
            text(root,"Time filters end at the last saved receipt, not now; no synthetic baseline.",TextStyle::Muted,None)?;
        }
    }else{
        text(root,match (coverage,axis){
            (BalanceCoverage::Empty,_)=>"No retained observations in this scope.",
            (_,BalanceAxis::Observations)=>"Balance graph needs at least two observations.",
            _=>"Balance graph needs two distinct receipt times.",
        },TextStyle::Muted,None)?;
    }
    divider(root)?;
    text(root,if all_retained{"Journal analytics"}else{"Cumulative journal analytics"},TextStyle::Heading,Some(ICE))?;
    let throws=u128::from(total.hits)+u128::from(total.misses);
    let accuracy=if throws==0{"—".to_owned()}else{decimal_ui(format!("{:.1}%",100.0*total.hits as f64/throws as f64))};
    let throw_count=grouped(throws);let hits=grouped(u128::from(total.hits));let collected=grouped(u128::from(total.collected));
    grid_metrics(root,4,&[("THROWS",&throw_count,ICE),("HITS",&hits,GREEN),("ACCURACY",&accuracy,VIOLET),("COLLECTED",&collected,GREEN)])?;
    text(root,"Accepted journal events only · not lifetime history.",TextStyle::Muted,None)?;
    journal_methodology(root,details)?;
    if !all_retained{
        divider(root)?;
        text(root,"Retained journal analytics",TextStyle::Heading,Some(ICE))?;
        let earned=flow(i128::from(s.earned));let spent=flow(-i128::from(s.spent));let net=flow(s.net());
        let purchases=grouped(u128::from(s.purchases));
        grid_metrics(root,4,&[("EARNED",&earned,GREEN),("SPENT",&spent,GOLD),("NET OBSERVED FLOW",&net,ICE),("PURCHASES",&purchases,VIOLET)])?;
        let throws=grouped(u128::from(s.hits)+u128::from(s.misses));
        let hits=grouped(u128::from(s.hits));let accuracy=ui_state::accuracy(s.hits,s.misses).map_or("—".to_owned(),|v|decimal_ui(format!("{v:.1}%")));let collected=grouped(u128::from(s.collected));
        grid_metrics(root,4,&[("THROWS",&throws,ICE),("HITS",&hits,GREEN),("ACCURACY",&accuracy,VIOLET),("COLLECTED",&collected,GREEN)])?;
        text(root,&lf!("{} retained events · {} evicted","Сохранено событий: {} · вытеснено: {}",grouped(s.observations as u128),grouped(u128::from(total.observations.saturating_sub(s.observations as u64)))),TextStyle::Body,None)?;
    }
    text(root,&lf!("{} retained segments · net flow excludes unobserved changes","Сохранено сегментов: {} · поток не учитывает ненаблюдаемые изменения",grouped(s.segments as u128)),TextStyle::Muted,None)?;
    if details{text(root,"Retained totals exclude evicted entries. Cumulative totals include recorded evictions, not unobserved activity. Net flow is not the difference between arbitrary balance snapshots.",TextStyle::Muted,None)?;}
    divider(root)?;
    text(root,"Retained accuracy by listed chance",TextStyle::Heading,Some(ICE))?;
    if !s.chance_groups.is_empty(){
        let table=grid_node(4)?;
        for label in ["LISTED","HITS / THROWS","OBSERVED","95% WILSON"]{cell(&table,label,TextStyle::Label,None)?;}
        for (chance,hits,misses) in s.chance_groups{
            let n=u64::from(hits)+u64::from(misses);
            let observed=ui_state::accuracy(hits,misses).map_or("—".to_owned(),|p|decimal_ui(format!("{p:.1}%")));
            let interval=ui_state::wilson95(hits,misses).map_or("—".to_owned(),|(lo,hi)|decimal_ui(format!("{lo:.1}–{hi:.1}%")));
            for value in [format!("{chance}%"),format!("{} / {}",grouped(u128::from(hits)),grouped(u128::from(n))),observed,interval]{
                cell(&table,&value,TextStyle::Body,None)?;
            }
        }
        root.insert(&table,None);
        text(root,"95% Wilson · assumes independent throws; not a fairness test.",TextStyle::Muted,None)?;
        if details{
            text(root,"Each interval assumes independent throws with a common underlying probability within that listed-chance group. These are separate marginal intervals, not a simultaneous test. Small samples have wide uncertainty; retained observations may be incomplete or selected.",TextStyle::Muted,None)?;
            text(root,"Grouped by reported chance, not inferred upgrade level. These intervals do not establish the true game probability or test fairness.",TextStyle::Muted,None)?;
        }
    }else{text(root,"No retained throws to estimate accuracy.",TextStyle::Muted,None)?;}
    Ok(())
}
pub(crate) fn export_journal(tag:Hook)->Result<(),String>{
    // Only an explicit press on the journal screen may copy this account's data.
    if !PAGE.with_borrow(|p|p.as_ref().is_some_and(|p|p.screen==Hook::Session))
        ||account_state(|owned|read_field(&owned.session_section,|v|*v!=SessionSection::Journal)){return Ok(());}
    let previous=account_state(|owned|owned.data.user);
    let account=sync_account();
    if account.is_none()||account!=previous{
        notify("Account changed; reopen the journal");
        return Ok(());
    }
    let data=account_state(|owned|read_field(&owned.data.journal,|j|j.as_ref().filter(|j|Some(j.account)==account&&!j.entries.is_empty()).map(|j|{
        if tag==Hook::ExportJournalJson{j.export_json()}else{j.export_csv()}
    })));
    if let Some(data)=data{
        copy(&data);
        notify(if tag==Hook::ExportJournalJson{"Journal JSON copy requested"}else{"Journal CSV copy requested"});
    }else{notify("No retained journal entries to export");}
    Ok(())
}
pub(crate) fn journal_view(root:&Node)->Result<(),String>{
    let kind=HistoryKind::Journal;
    let filter=account_state(|owned|owned.journal_filter.get());
    let (p,rows,total)=account_state(|owned|read_field(&owned.data.journal,|j|{
        let p=kind.slice(j.as_ref().map_or(0,journal_count));
        let rows=j.as_ref().map(|j|p.newest_matching(&j.entries,|r|filter.matches(r.event)).cloned().collect::<Vec<_>>()).unwrap_or_default();
        (p,rows,j.as_ref().map_or(0,|j|j.entries.len()))
    }));
    let heading=row()?;
    text(&heading,"Retained observations",TextStyle::Heading,Some(ICE))?;
    if total>0{
        for (tag,label) in [(Hook::ExportJournalJson,"Copy JSON"),(Hook::ExportJournalCsv,"Copy CSV")]{
            heading.insert(&node(tag,button(label,false))?,None);
        }
    }
    root.insert(&heading,None);
    if total>0{text(root,"Export includes all retained entries · no account/message IDs.",TextStyle::Muted,None)?;}
    else{text(root,"No retained entries to export.",TextStyle::Muted,None)?;}
    let filters=node(Hook::Static,Component::Row(stack(Space::Xs,Align::Center,true)))?;
    choice_group(&filters,Hook::JournalFilterTabs,&JOURNAL_FILTERS.map(|(tag,f,label)|(tag,label,filter==f)))?;
    if total>0{text(&filters,&lf!("{} of {} retained","{} из {} сохранённых",grouped(p.total as u128),grouped(total as u128)),TextStyle::Label,None)?;}
    root.insert(&filters,None);
    if filter==journal::EventFilter::Throws{text(root,"Includes cooldown and empty-inventory responses.",TextStyle::Muted,None)?;}
    history_controls(root,kind,p)?;
    if rows.is_empty(){
        let status=account_state(|owned|read_field(&owned.data.journal_status,|s|*s));
        text(root,if total>0{"No observations match this filter."}else if ui_state::storage_count_known(status){"No saved observations yet."}else{"Journal history unavailable."},TextStyle::Muted,None)?;
    }
    else{
        let table=grid_node(4)?;
        for label in [if account_state(|owned|owned.session_local_time.get()){"RECEIVED LOCAL"}else{"RECEIVED UTC"},"EVENT","SNOWBALLS","COINS"]{
            dense_cell(&table,label,TextStyle::Label,None)?;
        }
        let mut previous=None;
        for e in rows{
            let boundary=previous.is_some_and(|s|s!=e.segment);
            previous=Some(e.segment);
            dense_cell(&table,&session_time(e.time,true),TextStyle::Body,if boundary{Some(ICE)}else{None})?;
            let event=locale::event(preferences().language,e.event);
            let event=if boundary{format!("┃ {event}")}else{event};
            let color=match e.event{journal::Event::Hit=>GREEN,journal::Event::Collect(_)=>ICE,journal::Event::Miss=>VIOLET,journal::Event::Purchase{..}|journal::Event::CollectCooldown|journal::Event::ThrowCooldown|journal::Event::Empty=>GOLD,_=>ICE};
            dense_cell(&table,&event,TextStyle::Body,Some(color))?;
            dense_cell(&table,&format!("{}/{}",e.balls,e.capacity),TextStyle::Body,None)?;
            dense_cell(&table,&grouped(u128::from(e.coins)),TextStyle::Body,Some(GOLD))?;
        }
        root.insert(&table,None);
    }
    text(root,"Newest first · receipt times · ┃ segment change within page.",TextStyle::Muted,None)?;
    text(root,"Unobserved events are not reconstructed; older recorded events may be evicted.",TextStyle::Muted,None)?;
    let status=account_state(|owned|read_field(&owned.data.journal_status,|s|*s));
    if ui_state::storage_display(status).1{text(root,status.label(),TextStyle::Muted,Some(GOLD))?;}
    Ok(())
}
fn archive_methodology(root:&Node)->Result<(),String>{
    if account_state(|owned|owned.session_details.get()){
        text(root,"Archive rows record gross throw earnings only, not net flow or full purchase history.",TextStyle::Muted,None)?;
    }
    Ok(())
}
pub(crate) fn archive_view(root:&Node,archive:Option<&Archive>,save_status:ui_state::StorageStatus)->Result<(),String>{
    divider(root)?;
    text(root,"Saved segments",TextStyle::Heading,Some(ICE))?;
    let kind=HistoryKind::Archive;
    let only=account_state(|owned|owned.archive_throws.get());
    let p=kind.slice(archive.map_or(0,archive_count));
    let Some(a)=archive else{
        text(root,save_status.label(),TextStyle::Body,Some(GOLD))?;
        text(root,"Saved observation segments unavailable.",TextStyle::Muted,None)?;
        return archive_methodology(root);
    };
    if ui_state::storage_display(save_status).1{text(root,save_status.label(),TextStyle::Body,Some(GOLD))?;}
    if a.records.is_empty(){
        text(root,if ui_state::storage_count_known(save_status){"No saved observation segments yet."}else{"Saved observation segments unavailable."},TextStyle::Muted,None)?;
        return archive_methodology(root);
    }
    let filter_section=node(Hook::Static,Component::Column(stack(Space::Sm,Align::Start,false)))?;
    let filters=row()?;
    choice_group(&filters,Hook::ArchiveFilterTabs,&[(Hook::ArchiveFilterAll,"All",!only),(Hook::ArchiveFilterThrows,"With throws",only)])?;
    text(&filters,&lf!("{} of {} saved segments","{} из {} сохранённых сегментов",grouped(p.total as u128),grouped(a.records.len() as u128)),TextStyle::Label,None)?;
    filter_section.insert(&filters,None);
    text(&filter_section,"Newest first · includes current if saved.",TextStyle::Muted,None)?;
    root.insert(&filter_section,None);
    if p.total==0{text(root,"No saved segments with throws.",TextStyle::Muted,None)?;}
    else{
        history_controls(root,kind,p)?;
        let history=grid_node(4)?;
        for label in [if account_state(|owned|owned.session_local_time.get()){"SAVED LOCAL"}else{"SAVED UTC"},"HITS / THROWS","ACCURACY","COINS EARNED"]{
            dense_cell(&history,label,TextStyle::Label,None)?;
        }
        for r in p.newest_matching(&a.records,|r|!only||r.has_throws()){
            let accuracy=ui_state::accuracy(r.hits,r.misses).map_or("—".to_owned(),|v|decimal_ui(format!("{v:.1}%")));
            dense_cell(&history,&session_time(r.time,true),TextStyle::Body,None)?;
            dense_cell(&history,&format!("{} / {}",grouped(u128::from(r.hits)),grouped(u128::from(r.hits)+u128::from(r.misses))),TextStyle::Body,None)?;
            dense_cell(&history,&accuracy,TextStyle::Body,None)?;
            dense_cell(&history,&grouped(u128::from(r.earned)),TextStyle::Body,Some(GOLD))?;
        }
        root.insert(&history,None);
        text(root,"Gross throw earnings · not net flow.",TextStyle::Muted,None)?;
    }
    // A zero-throw row can still contain accepted collections/purchases.
    text(root,"Zero throws does not establish zero activity.",TextStyle::Muted,None)?;
    archive_methodology(root)
}
pub(crate) fn session_review(root:&Node,t:&TrackerView,s:&Stats,archive:Option<&Archive>,save_status:ui_state::StorageStatus)->Result<(),String>{
    let details=account_state(|owned|owned.session_details.get());
    (||->Result<(),String>{
    if details{text(root,t.reconciliation,TextStyle::Body,Some(ICE))?;}
    text(root,"Current observation segment",TextStyle::Heading,Some(ICE))?;
    let span=account_state(|owned|owned.data.observation_span.get());
    if span.bounds().is_some(){
        let elapsed=span.elapsed().map_or(tr("Unavailable (clock moved backwards)").to_owned(),display_span);
        text(root,&lf!("Observation span: {elapsed}{} · includes idle time","Интервал наблюдений: {elapsed}{} · включая простой",tr(if t.stale.is_some(){" · paused"}else{""})),TextStyle::Body,Some(ICE))?;
    }else{text(root,"Observation span unavailable.",TextStyle::Muted,None)?;}
    if details{if let Some((first,last))=span.bounds(){
        text(root,&lf!("Accepted receipts: {} → {}","Принятые наблюдения: {} → {}",session_time(first,false),session_time(last,false)),TextStyle::Body,None)?;
    }}
    if details{text(root,"First to last accepted state receipt; includes idle time, not active play time. Refresh and cooldowns do not extend it.",TextStyle::Muted,None)?;}
    if t.stale.is_some(){text(root,"Review paused until a fresh /stats.",TextStyle::Body,None)?;return Ok(());}
    let n=t.review.throws();
    if n==0&&t.review.collections==0&&t.review.purchases==0&&t.review.coins==0&&t.review.spent==0&&t.review.collected==0{
        let empty=row()?;
        text(&empty,&lf!("Balance: {} coins","Баланс: {} монет",grouped(u128::from(s.coins))),TextStyle::Body,Some(GOLD))?;
        text(&empty,"No recorded gameplay in this segment yet.",TextStyle::Body,None)?;
        root.insert(&empty,None);
        return Ok(());
    }
    text(root,&lf!("Opening balance {} · last accepted balance {}","Начальный баланс {} · последний принятый баланс {}",grouped(u128::from(t.review.opening_balance)),grouped(u128::from(s.coins))),TextStyle::Body,None)?;
    let earned=flow(i128::from(t.review.coins));let spent=flow(-i128::from(t.review.spent));let net=flow(t.review.net());
    let purchases=grouped(u128::from(t.review.purchases));
    grid_metrics(root,4,&[("EARNED",&earned,GREEN),("SPENT",&spent,GOLD),("NET OBSERVED FLOW",&net,ICE),("PURCHASES",&purchases,VIOLET)])?;
    let count=grouped(u128::from(n));let h=grouped(u128::from(t.review.hits));let m=grouped(u128::from(t.review.misses));
    let collected=grouped(u128::from(t.review.collected));
    grid_metrics(root,4,&[("THROWS",&count,ICE),("HITS",&h,GREEN),("MISSES",&m,VIOLET),("COLLECTED",&collected,GREEN)])?;
    text(root,&lf!("{} successful collect actions · observed segment only.","Успешных сборов: {} · только наблюдаемый сегмент.",grouped(u128::from(t.review.collections))),TextStyle::Muted,None)?;
    if details{text(root,"Segment counters exclude earlier history and unobserved activity.",TextStyle::Muted,None)?;}
    if n==0{text(root,"No verified throws in this segment.",TextStyle::Body,None)?;return Ok(());}
    divider(root)?;
    let p=ui_state::accuracy(t.review.hits,t.review.misses).expect("nonempty throws");
    let probs=grid_node(2)?;
    let mean=t.review.mean_listed_chance().expect("nonempty throws");
    let mean_units=(mean*100.0).round() as u32;
    for (label,fill,value,color) in [("OBSERVED",ui_state::accuracy_fill(t.review.hits,t.review.misses).expect("nonempty throws"),decimal_ui(format!("{p:.1}%")),VIOLET),("MEAN LISTED DURING THROWS",(mean_units+5)/10,decimal_ui(format!("{mean:.1}%")),ICE)]{
        let c=compact_column()?;text(&c,label,TextStyle::Label,None)?;text(&c,&value,TextStyle::Heading,Some(color))?;inventory_bar(&c,label,fill,1000)?;probs.insert(&c,None);
    }
    root.insert(&probs,None);
    text(root,&lf!("Current listed chance: {}% · may differ from earlier throws","Текущий заявленный шанс: {}% · может отличаться от прежних бросков",s.chance),TextStyle::Muted,None)?;
    if t.review.mixed_chance{
        text(root,"Throws span different listed chances; observed accuracy and the throw-weighted mean are descriptive only. No common-probability interval is shown.",TextStyle::Muted,None)?;
    }else{
        if let Some((lo,hi))=ui_state::wilson95(t.review.hits,t.review.misses){
            text(root,&decimal_ui(lf!("95% Wilson interval: {lo:.1}–{hi:.1}% · listed during throws: {}%","95% интервал Уилсона: {lo:.1}–{hi:.1}% · заявлено при бросках: {}%",t.review.throw_chance.unwrap_or(s.chance))),TextStyle::Body,None)?;
        }
        text(root,"95% Wilson · assumes independent throws; not a fairness test.",TextStyle::Muted,None)?;
        if details{text(root,"Assumes independent outcomes at a common underlying probability. Small or incomplete samples limit interpretation; this is not a fairness test.",TextStyle::Muted,None)?;}
    }
    Ok(())
    })()?;
    archive_view(root,archive,save_status)?;
    Ok(())
}
