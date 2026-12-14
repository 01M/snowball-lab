//! Session presentation, retained history and explicit journal export.
use crate::{
    Hook, HistoryKind, SessionSection, ACCOUNT, PAGE, SESSION_SECTION,
    ARCHIVE_THROWS, BALANCE_CHART, BALANCE_SCOPE, JOURNAL, JOURNAL_FILTER,
    JOURNAL_FILTERS, JOURNAL_STATUS, OBSERVATION_SPAN, PREFERENCES, SESSION_DETAILS,
    TRACKER, ICE, GREEN, GOLD, VIOLET, archive_count, chart_text, decimal_ui,
    display_span, grouped, history_controls, journal, journal_count, locale,
    notify, russian, sync_account, tr, ui_state,
};
use crate::archive::Archive;
use crate::board::{PlotSize, utc};
use crate::core::{Stats, TrackerView};
use crate::journal::{BalanceCoverage, BalanceWindow};
use crate::sunbird::plugin::ui::{Align, Component, Node, Space, TextStyle, copy};
use super::components::{
    button, cell, chart_size_button, column, compact_column, divider,
    grid_metrics, grid_node, inventory_bar, node, plot_grid, row, stack, text,
};

const BALANCE_SCOPES:[(Hook,&str);4]=[(Hook::Balance15m,"15m"),(Hook::Balance1h,"1h"),(Hook::BalanceAll,"All"),(Hook::BalanceCurrent,"Current segment")];
fn balance_scope()->BalanceWindow{
    match BALANCE_SCOPE.get(){
        Hook::Balance15m=>BalanceWindow::Minutes15,
        Hook::Balance1h=>BalanceWindow::Hour1,
        Hook::BalanceCurrent=>BalanceWindow::Current(TRACKER.with_borrow(|t|t.segment)),
        _=>BalanceWindow::All,
    }
}
pub(crate) fn journal_summary_view(root:&Node)->Result<(),String>{
    let (size,is_text)=BALANCE_CHART.get();let window=balance_scope();let details=SESSION_DETAILS.get();
    let data=JOURNAL.with_borrow(|j|j.as_ref().map(|j|(j.cumulative(),j.summary(),
        if window==BalanceWindow::All{j.balance_plot(size)}else{j.balance_plot_window(size,window)},j.balance_coverage(window))));
    let Some((total,s,plot,coverage))=data else{
        text(root,JOURNAL_STATUS.with_borrow(|s|*s),TextStyle::Muted,None)?;text(root,"Journal unavailable; no historical totals inferred.",TextStyle::Muted,None)?;return Ok(());
    };
    let status=JOURNAL_STATUS.with_borrow(|s|*s);
    if s.observations==0{
        text(root,status,TextStyle::Muted,None)?;
        text(root,if ui_state::storage_count_known(status){"No retained observations yet."}else{"Journal unavailable; no historical totals inferred."},TextStyle::Muted,None)?;
        return Ok(());
    }
    if ui_state::storage_display(status).1{text(root,status,TextStyle::Muted,Some(GOLD))?;}
    let all_retained=ui_state::all_events_retained(total.observations,s.observations);
    text(root,if all_retained{"Journal analytics"}else{"Cumulative journal analytics"},TextStyle::Heading,Some(ICE))?;
    let earned=format!("+{}",total.earned());let spent=format!("−{}",total.spent);let net=format!("{:+}",total.net());
    let purchases=total.purchases.to_string();
    grid_metrics(root,4,&[("EARNED",&earned,GREEN),("SPENT",&spent,GOLD),("NET OBSERVED FLOW",&net,ICE),("PURCHASES",&purchases,VIOLET)])?;
    let throws=u128::from(total.hits)+u128::from(total.misses);
    let accuracy=if throws==0{"—".to_owned()}else{decimal_ui(format!("{:.1}%",100.0*total.hits as f64/throws as f64))};
    let throw_count=grouped(throws);let hits=grouped(u128::from(total.hits));let collected=grouped(u128::from(total.collected));
    grid_metrics(root,4,&[("THROWS",&throw_count,ICE),("HITS",&hits,GREEN),("ACCURACY",&accuracy,VIOLET),("COLLECTED",&collected,GREEN)])?;
    text(root,&lf!("{} recorded observations","Записано наблюдений: {}",grouped(u128::from(total.observations))),TextStyle::Muted,None)?;
    text(root,"Accepted journal events only · not lifetime history.",TextStyle::Muted,None)?;
    if details{text(root,"Cumulative from accepted events in the new journal generation. Older journals are not imported. Missing observations and gaps cannot be reconstructed. This is not lifetime account history.",TextStyle::Muted,None)?;}
    if !all_retained{
        divider(root)?;
        text(root,"Retained journal analytics",TextStyle::Heading,Some(ICE))?;
        let earned=format!("+{}",s.earned);let spent=format!("−{}",s.spent);let net=format!("{:+}",s.net());
        let purchases=s.purchases.to_string();
        grid_metrics(root,4,&[("EARNED",&earned,GREEN),("SPENT",&spent,GOLD),("NET OBSERVED FLOW",&net,ICE),("PURCHASES",&purchases,VIOLET)])?;
        let throws=(u64::from(s.hits)+u64::from(s.misses)).to_string();
        let hits=s.hits.to_string();let accuracy=ui_state::accuracy(s.hits,s.misses).map_or("—".to_owned(),|v|decimal_ui(format!("{v:.1}%")));let collected=s.collected.to_string();
        grid_metrics(root,4,&[("THROWS",&throws,ICE),("HITS",&hits,GREEN),("ACCURACY",&accuracy,VIOLET),("COLLECTED",&collected,GREEN)])?;
        text(root,&lf!("{} retained events · {} evicted","Сохранено событий: {} · вытеснено: {}",s.observations,total.observations.saturating_sub(s.observations as u64)),TextStyle::Body,None)?;
    }
    text(root,&lf!("{} retained segments · net flow excludes unobserved changes","Сохранено сегментов: {} · поток не учитывает ненаблюдаемые изменения",s.segments),TextStyle::Muted,None)?;
    if details{text(root,"Retained totals exclude evicted entries. Cumulative totals include recorded evictions, not unobserved activity. Net flow is not the difference between arbitrary balance snapshots.",TextStyle::Muted,None)?;}
    divider(root)?;
    text(root,"Balance history",TextStyle::Heading,Some(ICE))?;
    let scopes=row()?;
    for (tag,label) in BALANCE_SCOPES{scopes.insert(&node(tag,button(label,BALANCE_SCOPE.get()==tag))?,None);}
    root.insert(&scopes,None);
    text(root,"Chart periods end at last receipt; totals unchanged.",TextStyle::Muted,None)?;
    if matches!(window,BalanceWindow::Current(_))&&TRACKER.with_borrow(|t|t.stale.is_some()){
        text(root,"Current segment paused; saved observations only.",TextStyle::Muted,Some(GOLD))?;
    }
    if let Some(p)=plot{
        text(root,&lf!("{} observations · {} plotted segments","Наблюдений: {} · сегментов на графике: {}",p.count,p.segment_count()),TextStyle::Body,None)?;
        chart_size_button(root,size,is_text,false)?;
        text(root,&lf!("Upper bound: {} coins","Верхняя граница: {} монет",p.max),TextStyle::Label,Some(ICE))?;
        if is_text{
            let (cols,lines)=match size{PlotSize::Compact=>(42,4),PlotSize::Wide=>(72,8)};
            let graph=chart_text::render(&p.runs,(size.width(),size.height()),cols,lines);
            text(root,&graph,TextStyle::Code,None)?;
        }else{plot_grid(root,size,|x,y|p.tile(x,y))?;}
        text(root,&lf!("Lower bound: {} coins · elapsed {}","Нижняя граница: {} монет · интервал {}",p.min,display_span(p.last-p.first)),TextStyle::Label,Some(ICE))?;
        text(root,if is_text{"Segment gaps · small gaps may merge at text resolution."}else{"Segment gaps · large dots mark boundaries."},TextStyle::Muted,None)?;
        if details{
            text(root,&format!("{} → {}",utc(p.first),utc(p.last)),TextStyle::Muted,None)?;
            text(root,if is_text{"Separate observation segments; small gaps may merge at text resolution. Latest nondecreasing receipt-time range only."}else{"Large dots mark segment boundaries; gaps are not connected. Only the latest nondecreasing receipt-time range is plotted."},TextStyle::Muted,None)?;
            text(root,"Time filters end at the last saved receipt, not now; no synthetic baseline.",TextStyle::Muted,None)?;
        }
    }else{
        text(root,match coverage{BalanceCoverage::Empty=>"No retained observations in this scope.",_=>"Balance graph needs two distinct receipt times."},TextStyle::Muted,None)?;
    }
    divider(root)?;
    text(root,"Retained accuracy by listed chance",TextStyle::Heading,Some(ICE))?;
    if !s.chance_groups.is_empty(){
        let table=grid_node(4)?;
        for label in ["LISTED","HITS / THROWS","OBSERVED","95% WILSON"]{cell(&table,label,TextStyle::Label,None)?;}
        for (chance,hits,misses) in s.chance_groups{
            let n=u64::from(hits)+u64::from(misses);
            let observed=ui_state::accuracy(hits,misses).map_or("—".to_owned(),|p|decimal_ui(format!("{p:.1}%")));
            let interval=ui_state::wilson95(hits,misses).map_or("—".to_owned(),|(lo,hi)|decimal_ui(format!("{lo:.1}–{hi:.1}%")));
            for value in [format!("{chance}%"),format!("{hits}/{n}"),observed,interval]{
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
        ||SESSION_SECTION.with_borrow(|v|*v!=SessionSection::Journal){return Ok(());}
    let previous=ACCOUNT.with_borrow(|a|*a);
    let account=sync_account();
    if account.is_none()||account!=previous{
        notify("Account changed; reopen the journal");
        return Ok(());
    }
    let data=JOURNAL.with_borrow(|j|j.as_ref().filter(|j|Some(j.account)==account&&!j.entries.is_empty()).map(|j|{
        if tag==Hook::ExportJournalJson{j.export_json()}else{j.export_csv()}
    }));
    if let Some(data)=data{
        copy(&data);
        notify(if tag==Hook::ExportJournalJson{"Journal JSON copy requested"}else{"Journal CSV copy requested"});
    }else{notify("No retained journal entries to export");}
    Ok(())
}
pub(crate) fn journal_view(root:&Node)->Result<(),String>{
    let kind=HistoryKind::Journal;
    let filter=JOURNAL_FILTER.get();
    let (p,rows,total)=JOURNAL.with_borrow(|j|{
        let p=kind.slice(j.as_ref().map_or(0,journal_count));
        let rows=j.as_ref().map(|j|p.newest_matching(&j.entries,|r|filter.matches(r.event)).cloned().collect::<Vec<_>>()).unwrap_or_default();
        (p,rows,j.as_ref().map_or(0,|j|j.entries.len()))
    });
    let heading=row()?;
    text(&heading,"Retained observations",TextStyle::Heading,Some(ICE))?;
    for (tag,label) in [(Hook::ExportJournalJson,"Copy JSON"),(Hook::ExportJournalCsv,"Copy CSV")]{
        let mut component=button(label,false);
        if let Component::Button(b)=&mut component{b.disabled=total==0;}
        heading.insert(&node(tag,component)?,None);
    }
    root.insert(&heading,None);
    text(root,"Export includes all retained entries · no account/message IDs.",TextStyle::Muted,None)?;
    let filters=node(Hook::Static,Component::Row(stack(Space::Xs,Align::Center,true)))?;
    for (tag,f,label) in JOURNAL_FILTERS{filters.insert(&node(tag,button(label,filter==f))?,None);}
    root.insert(&filters,None);
    if total>0{text(root,&lf!("{} of {} retained","{} из {} сохранённых",p.total,total),TextStyle::Muted,None)?;}
    if filter==journal::EventFilter::Throws{text(root,"Includes cooldown and empty-inventory responses.",TextStyle::Muted,None)?;}
    history_controls(root,kind,p)?;
    if rows.is_empty(){
        let status=JOURNAL_STATUS.with_borrow(|s|*s);
        text(root,if total>0{"No observations match this filter."}else if ui_state::storage_count_known(status){"No saved observations yet."}else{"Journal history unavailable."},TextStyle::Muted,None)?;
    }
    else{
        let table=grid_node(4)?;
        for label in ["RECEIVED UTC","EVENT","SNOWBALLS","COINS"]{cell(&table,label,TextStyle::Label,None)?;}
        let mut previous=None;
        for e in rows{
            let boundary=previous.is_some_and(|s|s!=e.segment);
            previous=Some(e.segment);
            cell(&table,&utc(e.time),TextStyle::Body,if boundary{Some(ICE)}else{None})?;
            let event=locale::event(PREFERENCES.get().language,e.event);
            let event=if boundary{format!("│ {event}")}else{event};
            let color=match e.event{journal::Event::Hit=>GREEN,journal::Event::Collect(_)=>ICE,journal::Event::Miss=>VIOLET,journal::Event::Purchase{..}|journal::Event::CollectCooldown|journal::Event::ThrowCooldown|journal::Event::Empty=>GOLD,_=>ICE};
            cell(&table,&event,TextStyle::Body,Some(color))?;
            cell(&table,&format!("{}/{}",e.balls,e.capacity),TextStyle::Body,None)?;
            cell(&table,&e.coins.to_string(),TextStyle::Body,Some(GOLD))?;
        }
        root.insert(&table,None);
    }
    text(root,"Newest first · receipt times · │ segment change within page.",TextStyle::Muted,None)?;
    text(root,"Unobserved events are not reconstructed; older recorded events may be evicted.",TextStyle::Muted,None)?;
    let status=JOURNAL_STATUS.with_borrow(|s|*s);
    if ui_state::storage_display(status).1{text(root,status,TextStyle::Muted,Some(GOLD))?;}
    Ok(())
}
pub(crate) fn archive_view(root:&Node,archive:Option<&Archive>,save_status:&str)->Result<(),String>{
        divider(root)?;
        let kind=HistoryKind::Archive;
        let only=ARCHIVE_THROWS.get();
        let p=kind.slice(archive.map_or(0,archive_count));
        if let Some(a)=archive{
            let history=grid_node(5)?;
            for label in ["SAVED UTC","THROWS","HITS","ACCURACY","COINS EARNED"]{
                let c=column()?;text(&c,label,TextStyle::Label,None)?;history.insert(&c,None);
            }
            for r in p.newest_matching(&a.records,|r|!only||r.has_throws()){
                let accuracy=ui_state::accuracy(r.hits,r.misses).map_or("—".to_owned(),|v|decimal_ui(format!("{v:.1}%")));
                for value in [utc(r.time),grouped(u128::from(r.hits)+u128::from(r.misses)),grouped(u128::from(r.hits)),accuracy,grouped(u128::from(r.earned))]{
                    let c=column()?;text(&c,&value,TextStyle::Body,None)?;history.insert(&c,None);
                }
            }
            if !a.records.is_empty(){
                text(root,"Saved segments",TextStyle::Heading,Some(ICE))?;
                let filters=row()?;
                for (tag,label,active) in [(Hook::ArchiveFilterAll,"All",!only),(Hook::ArchiveFilterThrows,"With throws",only)]{
                    filters.insert(&node(tag,button(label,active))?,None);
                }
                root.insert(&filters,None);
                text(root,&lf!("{} of {} saved segments","{} из {} сохранённых сегментов",p.total,a.records.len()),TextStyle::Muted,None)?;
                text(root,"Newest first · includes current if saved.",TextStyle::Muted,None)?;
                if p.total==0{text(root,"No saved segments with throws.",TextStyle::Muted,None)?;}
                else{
                    history_controls(root,kind,p)?;
                    text(root,"Gross throw earnings · not net flow.",TextStyle::Muted,None)?;
                    root.insert(&history,None);
                }
                if SESSION_DETAILS.get(){text(root,"Archive rows record gross throw earnings only, not net flow or full purchase history.",TextStyle::Muted,None)?;text(root,"Zero throws does not establish zero activity.",TextStyle::Muted,None)?;}
            }else{
                text(root,if ui_state::storage_count_known(save_status){"No saved observation segments yet."}else{"Saved observation segments unavailable."},TextStyle::Muted,None)?;
                if ui_state::storage_display(save_status).1{text(root,save_status,TextStyle::Muted,Some(GOLD))?;}
            }
        }else{text(root,save_status,TextStyle::Muted,None)?;text(root,"Saved observation segments unavailable.",TextStyle::Muted,None)?;}
    Ok(())
}
pub(crate) fn session_review(root:&Node,t:&TrackerView,s:&Stats,archive:Option<&Archive>,save_status:&str)->Result<(),String>{
    let details=SESSION_DETAILS.get();
    (||->Result<(),String>{
    if details{text(root,t.reconciliation,TextStyle::Body,Some(ICE))?;}
    text(root,"Current observation segment",TextStyle::Heading,Some(ICE))?;
    let span=OBSERVATION_SPAN.get();
    if let Some((first,last))=span.bounds(){
        if details{text(root,&lf!("Accepted receipts: {} → {}","Принятые наблюдения: {} → {}",utc(first),utc(last)),TextStyle::Body,None)?;}
        let elapsed=span.elapsed().map_or(tr("Unavailable (clock moved backwards)").to_owned(),display_span);
        text(root,&lf!("Observation span: {elapsed}{}","Интервал наблюдений: {elapsed}{}",tr(if t.stale.is_some(){" · paused"}else{""})),TextStyle::Body,Some(ICE))?;
    }else{text(root,"Observation span unavailable.",TextStyle::Muted,None)?;}
    text(root,"Receipt span · includes idle time",TextStyle::Muted,None)?;
    if details{text(root,"First to last accepted state receipt; includes idle time, not active play time. Refresh and cooldowns do not extend it.",TextStyle::Muted,None)?;}
    if t.stale.is_some(){text(root,"Review paused until a fresh /stats.",TextStyle::Body,None)?;return Ok(());}
    let n=t.review.throws();
    if n==0&&t.review.collections==0&&t.review.purchases==0&&t.review.coins==0&&t.review.spent==0&&t.review.collected==0{
        text(root,&lf!("Balance: {} coins","Баланс: {} монет",grouped(u128::from(s.coins))),TextStyle::Body,Some(GOLD))?;
        text(root,"No recorded gameplay in this segment yet.",TextStyle::Muted,None)?;
        return Ok(());
    }
    text(root,&lf!("Opening balance {} · last accepted balance {}","Начальный баланс {} · последний принятый баланс {}",grouped(u128::from(t.review.opening_balance)),grouped(u128::from(s.coins))),TextStyle::Body,None)?;
    let earned=t.review.coins.to_string();let spent=t.review.spent.to_string();let net=format!("{:+}",t.review.net());
    let purchases=t.review.purchases.to_string();
    grid_metrics(root,4,&[("EARNED",&earned,GREEN),("SPENT",&spent,GOLD),("NET OBSERVED FLOW",&net,ICE),("PURCHASES",&purchases,VIOLET)])?;
    let count=n.to_string();let h=t.review.hits.to_string();let m=t.review.misses.to_string();
    let collected=t.review.collected.to_string();
    grid_metrics(root,4,&[("THROWS",&count,ICE),("HITS",&h,GREEN),("MISSES",&m,VIOLET),("COLLECTED",&collected,GREEN)])?;
    text(root,&lf!("{} successful collect actions · observed segment only.","Успешных сборов: {} · только наблюдаемый сегмент.",t.review.collections),TextStyle::Muted,None)?;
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
