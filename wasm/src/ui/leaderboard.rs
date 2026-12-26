//! Leaderboard presentation: scores, trend charts and saved personal ranks.
use crate::{account_state, public_boards, read_field, preferences};
use crate::{
    board, history, locale, ui_state, BoardSection, HistoryKind,
    ICE, GREEN, GOLD, display_span, grouped, history_controls,
    receipt_label, russian, signed_ui, tr,
};
use crate::board::{Coverage, Metric, trend_range, utc, utc_cell, window_rows};
use crate::history::display_rank;
use crate::sunbird::plugin::{host::now, ui::{Node, TextStyle}};
use std::rc::Rc;
use super::components::{
    chart_size_button, compact_column, dense_cell, divider, fractional_bar, grid,
    grid_metrics, grid_node, metric_column, row, text, trend,
};

fn rank_history_view(root:&Node,metric:Metric)->Result<(),String>{
    let kind=HistoryKind::Rank;
    text(root,"My rank history",TextStyle::Heading,Some(ICE))?;
    let rows=if metric==Metric::Hits{
        account_state(|owned|read_field(&owned.data.history,|h|h.as_ref().map(|h|h.ranks.clone()).unwrap_or_default()))
    }else{
        account_state(|owned|read_field(&owned.data.extra_rank,|h|h[metric.index()-1].as_ref().map(|h|h.ranks.clone()).unwrap_or_default()))
    };
    let p=kind.slice(rows.len());
    if rows.is_empty(){
        let status=if metric==Metric::Hits{account_state(|owned|read_field(&owned.data.history_status,|s|*s))}else{account_state(|owned|read_field(&owned.data.extra_rank_status,|s|s[metric.index()-1]))};
        text(root,status.label(),TextStyle::Muted,None)?;
        text(root,if ui_state::storage_count_known(status){"No saved personal rank in this category yet. Run /leaderboard for yourself."}else{"Saved personal rank history unavailable."},TextStyle::Muted,None)?;return Ok(());
    }
    if let Some(s)=history::rank_summary(&rows){
        let last=format!("#{}",s.last);let best=format!("#{}",s.best);let worst=format!("#{}",s.worst);
        let change=s.change.map_or("—".to_owned(),signed_ui);
        grid_metrics(root,4,&[("LAST OBSERVED",&last,ICE),("BEST OBSERVED",&best,GREEN),("WORST OBSERVED",&worst,GOLD),("LAST RANK CHANGE",&change,match s.change{Some(v) if v>0=>GREEN,Some(v) if v<0=>GOLD,_=>ICE})])?;
        text(root,&lf!("{} retained observations · + means improved rank","Сохранено наблюдений: {} · плюс означает улучшение места",grouped(rows.len() as u128)),TextStyle::Muted,None)?;
    }
    let table=grid_node(4)?;
    for label in ["OBSERVED UTC","RANK",metric.label(),"RANK CHANGE"]{dense_cell(&table,label,TextStyle::Label,None)?;}
    for (offset,r) in p.newest_first(&rows).enumerate(){
        let index=rows.len()-1-p.start-offset;
        let change=index.checked_sub(1).map(|k|i64::from(rows[k].rank)-i64::from(r.rank));
        dense_cell(&table,&utc_cell(r.time),TextStyle::Body,None)?;
        dense_cell(&table,&format!("#{}",r.rank),TextStyle::Body,Some(ICE))?;
        dense_cell(&table,&grouped(u128::from(r.hits)),TextStyle::Body,None)?;
        dense_cell(&table,&change.map_or("—".to_owned(),signed_ui),TextStyle::Body,match change{Some(v) if v>0=>Some(GREEN),Some(v) if v<0=>Some(GOLD),_=>None})?;
    }
    history_controls(root,kind,p)?;
    root.insert(&table,None);text(root,"Historical personal responses · newest first. Refresh may shift rows as new observations arrive.",TextStyle::Muted,None)?;Ok(())
}
fn personal_rank_view(root:&Node,metric:Metric,latest:Option<u64>)->Result<(),String>{
    let live=account_state(|owned|read_field(&owned.data.personal,|p|p[metric.index()].clone()));
    let saved=if metric==Metric::Hits{
        account_state(|owned|read_field(&owned.data.history,|h|h.as_ref().and_then(|h|h.ranks.last()).cloned()))
    }else{
        account_state(|owned|read_field(&owned.data.extra_rank,|h|h[metric.index()-1].as_ref().and_then(|h|h.ranks.last()).cloned()))
    };
    if let Some((r,current))=display_rank(live.as_ref(),saved.as_ref(),latest){
        let rank=format!("#{}",r.rank);let score=grouped(u128::from(r.hits));
        grid(root,&[(if current{"YOUR RANK"}else{"YOUR RANK · HISTORICAL"},&rank,if current{ICE}else{GOLD}),(metric.label(),&score,if current{GREEN}else{GOLD})])?;
        let receipt=if account_state(|owned|owned.board_details.get()){receipt_label(r.time,now())}else{now().checked_sub(r.time).map_or_else(||tr("Receipt time is ahead of local clock").to_owned(),|ms|lf!("{} ago","{} назад",display_span(ms)))};
        text(root,&format!("{} · {}",tr(if current{"From latest observed own response"}else{"Last known own rank; not verified for current table"}),receipt),
            TextStyle::Muted,if current{None}else{Some(GOLD)})?;
    }else{text(root,"Your rank unavailable until an own leaderboard response in this category is observed.",TextStyle::Muted,None)?;}
    Ok(())
}
fn board_methodology(root:&Node)->Result<(),String>{
    if account_state(|owned|owned.board_details.get()){
        text(root,"Position totals, not individual player trajectories. Coins are balance, not lifetime earnings. Dense history is thinned at the retention limit.",TextStyle::Muted,None)?;
    }
    Ok(())
}
pub(crate) fn board_view(root:&Node)->Result<(),String>{
    let metric=account_state(|owned|read_field(&owned.board_metric,|m|*m));
    let window=account_state(|owned|read_field(&owned.board_window,|w|*w));
    let section=account_state(|owned|read_field(&owned.board_section,|v|*v));
    if section==BoardSection::History{return rank_history_view(root,metric);}
    let heading=row()?;
    text(&heading,metric.title(),TextStyle::Heading,Some(ICE))?;
    root.insert(&heading,None);
    // Cheap immutable render snapshot; no RefCell borrow across host UI calls.
    let b=public_boards(|owned|read_field(&owned.board,|b|b[metric.index()].as_ref().map(Rc::clone)));
    let status=public_boards(|owned|read_field(&owned.board_status,|s|s[metric.index()]));
    let Some(b)=b else{
        text(root,status.label(),TextStyle::Body,Some(GOLD))?;
        if section==BoardSection::Scores{personal_rank_view(root,metric,None)?;}
        return board_methodology(root);
    };
    let Some(last)=b.rows.last() else{
        text(root,status.label(),TextStyle::Muted,None)?;
        text(root,"Waiting for a public leaderboard response in this category. Refresh redraws local data only.",TextStyle::Body,None)?;
        if section==BoardSection::Scores{personal_rank_view(root,metric,None)?;}
        return board_methodology(root);
    };
    let age=now().checked_sub(last.time).map_or_else(||tr("Receipt time is ahead of local clock").to_owned(),|ms|lf!("Received {} ago","Получено {} назад",display_span(ms)));
    text(&heading,&age,TextStyle::Muted,None)?;
    if account_state(|owned|owned.board_details.get()){text(root,&lf!("{} · {} / {} snapshots","{} · {} / {} снимков",utc(last.time),b.rows.len(),board::LIMIT),TextStyle::Muted,None)?;}
    let rows=window_rows(&b.rows,window);
    let clock_notice=locale::board_clock_notice(preferences().language,window,rows.len(),b.rows.len());
    if let Some(notice)=&clock_notice{text(root,notice,TextStyle::Body,Some(GOLD))?;}
    let first=rows.first().filter(|s|s.time<last.time);
    if let Some(first)=first{
        let span=last.time-first.time;
        let details=account_state(|owned|owned.board_details.get());
        let coverage=board::coverage(window,span);
        let warning=matches!(coverage,Coverage::Partial|Coverage::OlderBaseline);
        let mut duration=if details||warning{locale::precise_duration(preferences().language,span)}else{display_span(span)};
        // Do not display two identical rounded durations with a mismatch
        // warning when the actual difference is below one second.
        if warning&&window.millis().is_some_and(|ms|span.abs_diff(ms)<1000)&&span%1000!=0{
            duration=lf!("{duration} + {}ms","{duration} + {} мс",span%1000);
        }
        let range=if clock_notice.is_some(){
            lf!("Observed span: {}","Интервал наблюдений: {}",duration)
        }else if coverage==Coverage::All{
            lf!("All retained · actual {}","Все сохранённые · фактически {}",duration)
        }else{lf!("Requested: {} · Actual: {}","Запрошено: {} · Фактически: {}",tr(window.label()),duration)};
        text(root,&range,TextStyle::Body,if warning{Some(GOLD)}else{None})?;
        match coverage{
            Coverage::Partial=>text(root,"Partial coverage. Change uses only available observations.",TextStyle::Muted,None)?,
            Coverage::OlderBaseline=>text(root,"Baseline older than requested. Change covers the longer observed span.",TextStyle::Muted,None)?,
            _=>{},
        }
        if details{text(root,&lf!("Baseline: {}","База: {}",utc(first.time)),TextStyle::Muted,None)?;}
    }else{text(root,"Not enough distinct timestamps for changes in this window.",TextStyle::Body,Some(GOLD))?;}
    if metric==Metric::Coins{text(root,"Coins are current balances, not lifetime earnings.",TextStyle::Muted,None)?;}
    text(root,"Position scores, not individual player trajectories. Window ends at last receipt.",TextStyle::Muted,None)?;
    if section==BoardSection::Trends{
    if let Some(first)=first{
        divider(root)?;text(root,"Score trends",TextStyle::Heading,Some(ICE))?;
        let (size,is_text)=account_state(|owned|owned.trend_chart.get());chart_size_button(root,size,is_text,true)?;
        let ranks=[0,1,2,4,9];let (lo,hi)=trend_range(rows,&ranks);
        text(root,&lf!("Shared scale: {} to {} {} · {} observations","Общая шкала: {}…{} {} · наблюдений: {}",signed_ui(lo),signed_ui(hi),tr(metric.unit()),grouped(rows.len() as u128)),TextStyle::Body,Some(ICE))?;
        text(root,&format!("{} → {}",utc(first.time),utc(last.time)),TextStyle::Muted,None)?;
        text(root,"X = elapsed time. Lines connect retained observations; intermediate values are not measured.",TextStyle::Muted,None)?;
        // Both SVG sizes are fixed-width tiles, not responsive plots.
        // Compact now uses the same two-column composition as Wide.
        let plots=grid_node(if is_text{1}else{2})?;
        for i in ranks{
            let panel=compact_column()?;
            let d=i64::from(last.scores[i])-i64::from(first.scores[i]);
            text(&panel,&format!("#{} · {} {}",i+1,signed_ui(d),tr(metric.unit())),TextStyle::Body,Some(if d>0{GREEN}else if d<0{GOLD}else{ICE}))?;
            trend(&panel,rows,i,lo,hi,size,is_text)?;
            plots.insert(&panel,None);
        }
        root.insert(&plots,None);
        if account_state(|owned|owned.board_details.get())&&!is_text{
            text(root,"Quantized SVG · fixed palette. Use Text if blank or too coarse.",TextStyle::Muted,None)?;
        }
    }
        board_methodology(root)?;
        return Ok(());
    }
    personal_rank_view(root,metric,Some(last.id))?;
    divider(root)?;
    let table=grid_node(3)?;
    for label in ["POSITION / SCORE","RELATIVE SCORE","Δ SCORE"]{dense_cell(&table,label,TextStyle::Label,None)?;}
    for (i,n) in last.scores.iter().enumerate(){
        // One text child in the same outer Column as the headers and
        // delta cells. A bare Row is not a column track in the host grid.
        dense_cell(&table,&format!("#{} · {}",i+1,grouped(u128::from(*n))),TextStyle::Body,if i==0{Some(GOLD)}else{None})?;
        let c=metric_column()?;fractional_bar(&c,"RELATIVE SCORE",*n,last.scores[0],5)?;table.insert(&c,None);
        let d=first.map(|p|i64::from(*n)-i64::from(p.scores[i]));
        dense_cell(&table,&d.map_or("—".to_owned(),signed_ui),
            if matches!(d,None|Some(0)){TextStyle::Muted}else{TextStyle::Body},
            match d{Some(v) if v>0=>Some(GREEN),Some(v) if v<0=>Some(GOLD),_=>None})?;
    }
    root.insert(&table,None);
    board_methodology(root)?;
    if account_state(|owned|owned.board_details.get()){text(root,status.label(),TextStyle::Muted,None)?;}Ok(())
}
