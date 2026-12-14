//! Diagnostics, redacted reports, settings presentation and synthetic probes.
use crate::{
    Hook, VERSION, ICE, GOLD, GREEN, ACTION_EPOCH, PAGE, PREFERENCES, PREF_STATUS, QUICK_ENTRY, QUICK_STATUS, SHORTCUT_HANDLE, SHORTCUT_PRESSES, SHORTCUT_STATUS,
    UI_ERRORS, archive, board, history, journal, performance, ui_state, decimal_ui,
    custom_shortcut, diagnostics_active, grouped, notify, rank_count, russian, sync_account, tr, update,
};
use crate::board::Metric;
use crate::core::TrackerView;
use crate::locale::Language;
use crate::sunbird::plugin::{host::{now, sunbird_version}, ui::{Component, Node, Select, SelectEntry, TextStyle, Toggle, UiError, copy}};
use super::components::{button, cell, divider, grid_metrics, grid_node, metric_column, node, row, text};
use super::economy::planner_button;
use super::overview::freshness_details;

pub(crate) fn copy_diagnostics()->Result<(),String>{
    let account=sync_account();
    if crate::account_state(|owned|owned.diagnostic_section.get())==Hook::DiagnosticSettings||!PAGE.with_borrow(|p|p.as_ref().is_some_and(|p|p.screen==Hook::Diagnostics&&p.view.body_valid()&&p.account==account&&p.account_epoch==ACTION_EPOCH.get().account)){return Ok(());}
    if crate::account_state(|owned|owned.diagnostic_section.get())==Hook::DiagnosticPerformance{
        let data=crate::account_state(|owned|crate::read_field(&owned.data.perf,|r|r.render(VERSION,&sunbird_version(),crate::account_state(|owned|owned.data.perf_enabled.get()))));
        copy(&data);notify("Redacted diagnostics copy requested");return Ok(());
    }
    let t=crate::account_state(|owned|crate::read_field(&owned.data.tracker,|t|t.view()));
    let board_counts=crate::public_boards(|owned|crate::read_field(&owned.board,|b|std::array::from_fn(|i|b[i].as_ref().map_or(0,|b|b.rows.len()))));
    let rank_counts=Metric::ALL.map(rank_count);
    let (journal_count,journal_total)=crate::account_state(|owned|crate::read_field(&owned.data.journal,|j|j.as_ref().map_or((0,0),|j|(j.entries.len(),j.cumulative().observations))));
    let report=ui_state::DiagnosticReport{
        account_available:account.is_some(),live_state:t.state.is_some(),stale:t.stale.is_some(),rejection_present:t.last_rejection.is_some(),
        parser:[u64::from(t.accepted),u64::from(t.duplicates),u64::from(t.rejected),t.seen_len() as u64,u64::from(t.cooldowns)],
        updates:[crate::account_state(|owned|owned.data.update_routed.get()),crate::account_state(|owned|owned.data.update_ignored.get()),crate::account_state(|owned|owned.data.update_uncertain.get())],
        owners:[crate::account_state(|owned|owned.data.owner_verified.get()),crate::account_state(|owned|owned.data.owner_foreign.get()),crate::account_state(|owned|owned.data.owner_unverified.get())],
        restored_skipped:crate::account_state(|owned|owned.data.restored_skipped.get()),board_rejected:crate::public_boards(|owned|crate::read_field(&owned.board_rejected,|n|*n)),
        board_counts,rank_counts,archive_count:crate::account_state(|owned|crate::read_field(&owned.data.archive,|a|a.as_ref().map_or(0,|a|a.records.len()))),
        journal_count,journal_total,quote_count:crate::account_state(|owned|crate::read_field(&owned.data.history,|h|h.as_ref().map_or(0,|h|h.quotes.len()))),
        ui_errors:UI_ERRORS.get(),composer_registered:QUICK_ENTRY.with_borrow(|q|q.is_some()),
        shortcut_registered:SHORTCUT_HANDLE.with_borrow(|h|h.is_some()),shortcut_callbacks:SHORTCUT_PRESSES.get(),
    };
    let statuses=diagnostic_storage_statuses();
    let data=report.render(VERSION,&sunbird_version(),statuses);
    copy(&data);notify("Redacted diagnostics copy requested");
    Ok(())
}
pub(crate) const DIAGNOSTIC_SECTIONS:[(Hook,&str);4]=[(Hook::DiagnosticStatus,"Status"),(Hook::DiagnosticStorage,"Storage"),(Hook::DiagnosticPerformance,"Performance"),(Hook::DiagnosticSettings,"Settings")];
fn diagnostic_storage_statuses()->[ui_state::StorageStatus;8]{
    let boards=crate::public_boards(|owned|crate::read_field(&owned.board_status,|s|*s));let ranks=crate::account_state(|owned|crate::read_field(&owned.data.extra_rank_status,|s|*s));
    [crate::account_state(|owned|crate::read_field(&owned.data.save_status,|s|*s)),crate::account_state(|owned|crate::read_field(&owned.data.journal_status,|s|*s)),crate::account_state(|owned|crate::read_field(&owned.data.history_status,|s|*s)),
        boards[0],boards[1],boards[2],ranks[0],ranks[1]]
}
fn diagnostics_status_view(root:&Node,t:&TrackerView)->Result<(),String>{
    text(root,"Runtime and observation state",TextStyle::Heading,Some(ICE))?;
    text(root,&lf!("Sunbird host: {} · WASM","Хост Sunbird: {} · WASM",sunbird_version()),TextStyle::Body,None)?;
    let account=crate::account_state(|owned|owned.data.user.is_some());
    let state=if !account{"Waiting for account"}else if t.stale.is_some(){"STALE · Last accepted snapshot; run /stats again"}else if t.state.is_none(){"Waiting for a fresh self /stats"}else{"Accepted snapshot available"};
    text(root,state,TextStyle::Body,Some(if account&&t.state.is_some()&&t.stale.is_none(){GREEN}else{GOLD}))?;
    let errors=UI_ERRORS.get();
    let attention=diagnostic_storage_statuses().into_iter().filter(|s|ui_state::storage_display(*s).1).count();
    grid_metrics(root,2,&[
        ("UI ERRORS SINCE LOAD",&grouped(u128::from(errors)),if errors>0{GOLD}else{GREEN}),
        ("STORAGE RECORDS TO INSPECT",&format!("{attention} / 8"),if attention>0{GOLD}else{GREEN}),
    ])?;
    text(root,"Incoming gateway only",TextStyle::Muted,None)?;
    freshness_details(root)?;
    divider(root)?;text(root,"Parser",TextStyle::Heading,Some(ICE))?;
    let entries=grouped(t.seen_len() as u128);let accepted=grouped(u128::from(t.accepted));let duplicates=grouped(u128::from(t.duplicates));let rejected=grouped(u128::from(t.rejected));let cooldowns=grouped(u128::from(t.cooldowns));
    grid_metrics(root,4,&[("ACCEPTED",&accepted,GREEN),("REJECTED",&rejected,if t.rejected>0{GOLD}else{ICE}),("DUPLICATES",&duplicates,ICE),("COOLDOWNS",&cooldowns,ICE)])?;
    text(root,&lf!("Deduplication: {entries} tracked responses","Дедупликация: отслеживается ответов — {entries}"),TextStyle::Muted,None)?;
    text(root,t.stale.unwrap_or("No parser warning"),TextStyle::Body,Some(if t.stale.is_some(){GOLD}else{ICE}))?;
    text(root,&lf!("Reconciliation: {}","Сверка: {}",tr(t.reconciliation)),TextStyle::Muted,None)?;
    if let Some(reason)=t.last_rejection{let reason=tr(reason);text(root,&lf!("Last rejection (this account session): {reason}","Последнее отклонение (сеанс аккаунта): {reason}"),TextStyle::Body,Some(GOLD))?;}
    divider(root)?;text(root,"Message updates",TextStyle::Heading,Some(ICE))?;
    let updates=grid_node(3)?;
    for (label,n) in [("ROUTED",crate::account_state(|owned|owned.data.update_routed.get())),("IGNORED",crate::account_state(|owned|owned.data.update_ignored.get())),("UNCERTAIN",crate::account_state(|owned|owned.data.update_uncertain.get()))]{
        let col=metric_column()?;text(&col,label,TextStyle::Label,None)?;text(&col,&grouped(u128::from(n)),TextStyle::Heading,Some(if label=="UNCERTAIN"&&n>0{GOLD}else{ICE}))?;updates.insert(&col,None);
    }
    root.insert(&updates,None);
    if crate::account_state(|owned|owned.diagnostic_details.get()){text(root,"Routed is not accepted. Partial patches are not merged; uncertain known edits require fresh stats.",TextStyle::Muted,None)?;}
    divider(root)?;text(root,"Stats owner checks",TextStyle::Heading,Some(ICE))?;
    let owners=grid_node(3)?;
    for (label,n) in [("VERIFIED",crate::account_state(|owned|owned.data.owner_verified.get())),("FOREIGN",crate::account_state(|owned|owned.data.owner_foreign.get())),("UNVERIFIED",crate::account_state(|owned|owned.data.owner_unverified.get()))]{
        let col=metric_column()?;text(&col,label,TextStyle::Label,None)?;text(&col,&grouped(u128::from(n)),TextStyle::Heading,Some(if label=="UNVERIFIED"&&n>0{GOLD}else{ICE}))?;owners.insert(&col,None);
    }
    root.insert(&owners,None);
    if crate::account_state(|owned|owned.diagnostic_details.get()){text(root,"Verified means subject identity matched, not that numeric fields were accepted. No subject IDs are logged.",TextStyle::Muted,None)?;}
    text(root,&lf!("Saved-history boundary · {} old personal responses skipped","Граница истории · пропущено старых личных ответов: {}",crate::account_state(|owned|owned.data.restored_skipped.get())),TextStyle::Body,None)?;
    if crate::account_state(|owned|owned.diagnostic_details.get()){text(root,"On account load, the newer valid archive or journal message sets the boundary. History is not live state; fresh stats are required.",TextStyle::Muted,None)?;}
    if crate::account_state(|owned|owned.diagnostic_details.get()){text(root,"See Storage for counts and write status; queued writes are not disk confirmation.",TextStyle::Muted,None)?;}
    Ok(())
}
fn diagnostics_storage_view(root:&Node)->Result<(),String>{
    text(root,"Local storage",TextStyle::Heading,Some(ICE))?;
    let statuses=diagnostic_storage_statuses();
    let archive=crate::account_state(|owned|crate::read_field(&owned.data.archive,|a|a.as_ref().map(|a|a.records.len())));
    let journal=crate::account_state(|owned|crate::read_field(&owned.data.journal,|j|j.as_ref().map(|j|(j.entries.len(),j.cumulative().observations))));
    let catalog=crate::account_state(|owned|crate::read_field(&owned.data.history,|h|h.as_ref().map(|h|(h.quotes.len(),h.ranks.len()))));
    let boards:[Option<usize>;3]=crate::public_boards(|owned|crate::read_field(&owned.board,|b|std::array::from_fn(|i|b[i].as_ref().map(|b|b.rows.len()))));
    let ranks:[Option<usize>;2]=crate::account_state(|owned|crate::read_field(&owned.data.extra_rank,|r|std::array::from_fn(|i|r[i].as_ref().map(|r|r.ranks.len()))));
    let count=|v:Option<usize>,limit:usize|v.map_or(("—".to_owned(),false),|n|(
        format!("{} / {}",grouped(n as u128),grouped(limit as u128)),n.saturating_mul(5)>=limit.saturating_mul(4)));
    let labels=["Segment archive","Event journal","Catalog","Hits rank history","Hits snapshots","Coins snapshots","Pelted snapshots","Coins rank history","Pelted rank history"];
    let row_statuses=[statuses[0],statuses[1],statuses[2],statuses[2],statuses[3],statuses[4],statuses[5],statuses[6],statuses[7]];
    let counts=[
        count(archive,archive::LIMIT),
        count(journal.map(|(n,_)|n),journal::LIMIT),
        count(catalog.map(|(q,_)|q),history::QUOTE_LIMIT),
        count(catalog.map(|(_,r)|r),history::RANK_LIMIT),
        count(boards[0],board::LIMIT),count(boards[1],board::LIMIT),count(boards[2],board::LIMIT),
        count(ranks[0],history::RANK_LIMIT),count(ranks[1],history::RANK_LIMIT),
    ];
    let table=grid_node(3)?;
    for label in ["DATA","IN MEMORY","STATUS"]{cell(&table,label,TextStyle::Label,None)?;}
    for ((label,(n,near_full)),status) in labels.into_iter().zip(counts).zip(row_statuses){
        let (short,attention)=ui_state::storage_display(status);
        cell(&table,label,TextStyle::Body,None)?;
        let known=ui_state::storage_count_known(status);
        cell(&table,if known{&n}else{"—"},TextStyle::Body,if known&&near_full{Some(GOLD)}else{None})?;
        cell(&table,short,TextStyle::Body,Some(if attention{GOLD}else{ICE}))?;
    }
    root.insert(&table,None);
    text(root,"Catalog and Hits rank share one storage record. — means unavailable.",TextStyle::Muted,None)?;
    if let Some((retained,total))=journal.filter(|_|ui_state::storage_count_known(statuses[1])){
        let evicted=total.saturating_sub(retained as u64);
        text(root,&lf!("Journal · cumulative {} · retained {} · evicted {}","Журнал · накоплено {} · сохранено {} · вытеснено {}",grouped(u128::from(total)),grouped(retained as u128),grouped(u128::from(evicted))),TextStyle::Body,None)?;
    }
    if journal.is_some_and(|(retained,_)|retained>=journal::LIMIT)&&ui_state::storage_count_known(statuses[1]){
        text(root,"Journal at retention limit · new entries evict the oldest.",TextStyle::Muted,None)?;
    }
    text(root,"Segment archive · prior eviction count unknown.",TextStyle::Muted,None)?;
    for (label,status) in labels.into_iter().zip(row_statuses){
        if crate::account_state(|owned|owned.diagnostic_details.get())&&ui_state::storage_display(status).1{
            text(root,&format!("{}: {}",tr(label),tr(status.label())),TextStyle::Muted,Some(GOLD))?;
        }
    }
    text(root,"A missing storage result can mean absent data or a read error; queued writes are not disk confirmation.",TextStyle::Muted,None)?;
    divider(root)?;text(root,"Observation validation",TextStyle::Heading,Some(ICE))?;
    text(root,&lf!("Leaderboard: {} rejected","Рейтинг: отклонено {}",crate::public_boards(|owned|crate::read_field(&owned.board_rejected,|n|*n))),TextStyle::Body,None)?;
    text(root,crate::account_state(|owned|crate::read_field(&owned.data.shop_status,|s|*s)),TextStyle::Body,None)?;
    Ok(())
}
// The base Toggle component sends the requested Toggled state. Use the
// existing guarded handlers; do not invert state on duplicate callbacks.
fn switch(parent:&Node,tag:Hook,label:&str,checked:bool)->Result<bool,String>{
    match Node::create(tag.into(),&Component::Toggle(Toggle{label:tr(label).to_owned(),on:checked})){
        Ok(control)=>{parent.insert(&control,None);Ok(true)},
        Err(UiError::NotFoundInThisBuild|UiError::NotOnThisPlatform)=>Ok(false),
        Err(e)=>Err(e.name().to_owned()),
    }
}
fn language_radio(root:&Node,language:Language)->Result<(),String>{
    let entries=[("0","English"),("1","Русский")].into_iter().map(|(value,label)|SelectEntry{
        value:value.to_owned(),label:label.to_owned(),
    }).collect();
    let selected=Some(if language==Language::English{"0"}else{"1"}.to_owned());
    match Node::create_radio(Hook::LanguageRadio.into(),&Select{entries,selected}){
        Ok(control)=>{root.insert(&control,None);Ok(())},
        Err(UiError::NotFoundInThisBuild|UiError::NotOnThisPlatform)=>{
            let languages=row()?;
            languages.insert(&node(Hook::LanguageEnglish,button("English",language==Language::English))?,None);
            languages.insert(&node(Hook::LanguageRussian,button("Русский",language==Language::Russian))?,None);
            root.insert(&languages,None);
            Ok(())
        },
        Err(e)=>Err(e.name().to_owned()),
    }
}
fn settings_view(root:&Node)->Result<(),String>{
        let p=PREFERENCES.get();
        text(root,"Interface language",TextStyle::Heading,None)?;
        language_radio(root,p.language)?;
        text(root,"Language applies to the interface only; commands and exports stay English.",TextStyle::Muted,None)?;
        divider(root)?;
        let native=switch(root,Hook::ComposerCheckbox,"Enable Composer button",p.composer)?;
        let composer=row()?;
        text(&composer,QUICK_STATUS.with_borrow(|s|*s),TextStyle::Body,Some(if p.composer&&!QUICK_ENTRY.with_borrow(|q|q.is_some()){GOLD}else{ICE}))?;
        if !native{
            composer.insert(&node(Hook::ComposerToggle,button(if p.composer{"Disable Composer button"}else{"Enable Composer button"},p.composer))?,None);
        }
        if p.composer&&!QUICK_ENTRY.with_borrow(|q|q.is_some()){
            composer.insert(&node(Hook::ComposerRetry,button("Retry Composer",false))?,None);
        }
        root.insert(&composer,None);
        let enabled=SHORTCUT_HANDLE.with_borrow(|h|h.is_some());
        divider(root)?;text(root,"Keyboard shortcut",TextStyle::Heading,None)?;
        let custom=custom_shortcut();
        if matches!(&custom,Ok(None))&&!enabled{
            text(root,"Shortcut preset",TextStyle::Label,None)?;
            let options=row()?;
            for (preset,tag) in ui_state::ShortcutPreset::ALL.into_iter().zip([Hook::ShortcutSeven,Hook::ShortcutEight,Hook::ShortcutNine]){
                options.insert(&node(tag,button(preset.label(),p.shortcut==preset))?,None);
            }
            root.insert(&options,None);
        }
        let shortcut=row()?;
        match custom{
            Ok(binding)=>{
                let binding=binding.unwrap_or_else(||ui_state::ShortcutChoice::preset(p.shortcut));
                let label=format!("{} {}",tr(if enabled{"Disable"}else{"Enable"}),binding.label());
                shortcut.insert(&node(Hook::ShortcutToggle,button(&label,enabled))?,None);
            },
            Err(())=>{
                text(root,"Invalid custom shortcut. Edit it in Sunbird settings.",TextStyle::Body,Some(GOLD))?;
                if enabled{shortcut.insert(&node(Hook::ShortcutToggle,button("Disable",true))?,None);}
            },
        }
        text(&shortcut,&lf!("{} · callbacks: {}","{} · срабатываний: {}",tr(SHORTCUT_STATUS.with_borrow(|s|*s)),grouped(u128::from(SHORTCUT_PRESSES.get()))),TextStyle::Body,None)?;
        root.insert(&shortcut,None);
        text(root,"Custom shortcut: Sunbird plugin settings. Leave empty to use a preset.",TextStyle::Muted,None)?;
        text(root,"Desktop only · disable before changing preset. Shortcut off after reload.",TextStyle::Muted,None)?;
        text(root,"Focused client only; shortcut conflicts may go undetected.",TextStyle::Muted,None)?;
        divider(root)?;text(root,"Saved preferences",TextStyle::Heading,None)?;
        text(root,PREF_STATUS.get(),TextStyle::Body,None)?;
        root.insert(&node(Hook::PreferencesReset,button("Reset UI preferences",false))?,None);
        text(root,"Reset: English, Composer on, Ctrl+Alt+9 preset, shortcut off. Game history and native custom shortcut are untouched.",TextStyle::Muted,None)?;
    Ok(())
}
fn performance_view(root:&Node)->Result<(),String>{
    let enabled=crate::account_state(|owned|owned.data.perf_enabled.get());
    text(root,"Economy performance",TextStyle::Heading,Some(ICE))?;
    text(root,"Opt-in local measurements; cleared on account change or reload.",TextStyle::Muted,None)?;
    let native=switch(root,Hook::PerfCheckbox,"Enable measurements",enabled)?;
    let controls=row()?;
    if !native{
        planner_button(&controls,Hook::PerfToggle,if enabled{"Disable measurements"}else{"Enable measurements"},enabled,false)?;
    }
    let has_samples=crate::account_state(|owned|crate::read_field(&owned.data.perf,|r|performance::Metric::ALL.into_iter().any(|m|r.sample(m).present())));
    if has_samples{planner_button(&controls,Hook::PerfReset,"Reset measurements",false,false)?;}
    if !native||has_samples{root.insert(&controls,None);}
    text(root,"Guest timings only; host clock has millisecond resolution and may jump.",TextStyle::Muted,None)?;
    text(root,"Tree construction excludes host layout and visible frame latency.",TextStyle::Muted,None)?;
    divider(root)?;
    text(root,"Measurement results",TextStyle::Heading,Some(ICE))?;
    crate::account_state(|owned|crate::read_field(&owned.data.perf,|report|{
        if !performance::Metric::ALL.into_iter().any(|m|report.sample(m).present()){
            text(root,"No measurements yet.",TextStyle::Muted,None)?;
        }
        for m in performance::Metric::ALL{
            let v=report.sample(m);
            if !v.present(){continue;}
            text(root,m.label(),TextStyle::Body,Some(ICE))?;
            let mean=v.mean().map(|n|decimal_ui(format!("{n:.2}"))).unwrap_or_else(||"—".to_owned());
            let max=if v.count==0{"—".to_owned()}else{v.max_ms.to_string()};
            text(root,&lf!("Samples: {} · Mean: {} ms · Max: {} ms","Замеры: {} · Среднее: {} мс · Макс.: {} мс",v.count,mean,max),TextStyle::Muted,None)?;
            text(root,&lf!("Zero: {} · Clock reversed: {} · Unsuccessful: {}","Нулевые: {} · Часы назад: {} · Неуспешные: {}",v.zero,v.reversed,v.unsuccessful),TextStyle::Muted,None)?;
            if v.max_actions>0{text(root,&lf!("Max simulated actions: {}","Макс. действий модели: {}",grouped(u128::from(v.max_actions))),TextStyle::Muted,None)?;}
        }
        Ok::<(),String>(())
    }))?;
    if enabled{
        divider(root)?;
        text(root,"Isolated synthetic probes",TextStyle::Heading,Some(ICE))?;
        let controls=row()?;
        for (tag,label) in [(Hook::PerfHour,"Strategy 1h"),(Hook::PerfLong,"Strategy 12h"),(Hook::PerfForecast,"Fixed MAX 12h"),(Hook::PerfPayback,"Payback 12h")]{
            planner_button(&controls,tag,label,false,false)?;
        }
        root.insert(&controls,None);
        text(root,"One task per press; may briefly block UI. No live account or game actions.",TextStyle::Muted,None)?;
    }else{text(root,"Enable measurements to run synthetic probes.",TextStyle::Body,None)?;}
    if crate::account_state(|owned|owned.diagnostic_details.get()){
        text(root,"Zero means below clock resolution; backward samples and unsuccessful requests are counted separately.",TextStyle::Muted,None)?;
        text(root,"Unavailable Endgame comparisons also count as unsuccessful; this does not imply a calculation error.",TextStyle::Muted,None)?;
        text(root,"Fixed new-player fixture; strategy = Fastest MAX; 1h at 5s or 12h at 3s. MAX uses a fixed full plan, not a search.",TextStyle::Muted,None)?;
    }
    text(root,"Copy diagnostics exports timing aggregates, not account values.",TextStyle::Muted,None)?;
    Ok(())
}
pub(crate) fn performance_checked(checked:bool)->Result<(),String>{
    if !diagnostics_active()||crate::account_state(|owned|owned.diagnostic_section.get())!=Hook::DiagnosticPerformance{return Ok(());}
    if crate::account_state(|owned|owned.data.perf_enabled.get())==checked{return Ok(());}
    crate::account_state(|owned|owned.data.perf_enabled.set(checked));
    update(Hook::Diagnostics)
}
pub(crate) fn performance_press(tag:Hook)->Result<(),String>{
    if !diagnostics_active()||crate::account_state(|owned|owned.diagnostic_section.get())!=Hook::DiagnosticPerformance{return Ok(());}
    match tag{
        Hook::PerfToggle=>crate::account_state(|owned|owned.data.perf_enabled.set(!crate::account_state(|owned|owned.data.perf_enabled.get()))),
        Hook::PerfReset=>crate::account_state(|owned|*owned.data.perf.borrow_mut()=performance::Report::new()),
        _ if !crate::account_state(|owned|owned.data.perf_enabled.get())=>return Ok(()),
        _=>{
            let probe=match tag{
                Hook::PerfHour=>performance::Probe::Hour,
                Hook::PerfLong=>performance::Probe::Long,
                Hook::PerfForecast=>performance::Probe::Forecast,
                Hook::PerfPayback=>performance::Probe::Payback,
                _=>return Ok(()),
            };
            let ok=crate::account_state(|owned|crate::mutate_field(&owned.data.perf,|report|performance::run_probe(probe,now,report)));
            if !ok{notify("Synthetic probe unsuccessful.");}
        }
    }
    update(Hook::Diagnostics)
}
pub(crate) fn diagnostics_view(root:&Node,t:&TrackerView)->Result<(),String>{

    if crate::account_state(|owned|owned.diagnostic_section.get())!=Hook::DiagnosticSettings{
        // Keep diagnostic actions above long scrollable tables, without
        // making Copy the modal's primary/Enter action.
        let actions=row()?;
        actions.insert(&node(Hook::CopyDiagnostics,button("Copy diagnostics",false))?,None);
        actions.insert(&node(Hook::DiagnosticDetails,button(if crate::account_state(|owned|owned.diagnostic_details.get()){"Hide details"}else{"Show details"},false))?,None);
        root.insert(&actions,None);
        if crate::account_state(|owned|owned.diagnostic_details.get()){
            text(root,"Copy: aggregate counts only · no IDs, raw messages or paths.",TextStyle::Muted,None)?;
        }
        divider(root)?;
    }
    match crate::account_state(|owned|owned.diagnostic_section.get()){
        Hook::DiagnosticStorage=>diagnostics_storage_view(root),
        Hook::DiagnosticPerformance=>performance_view(root),
        Hook::DiagnosticSettings=>settings_view(root),
        _=>diagnostics_status_view(root,t),
    }
}
