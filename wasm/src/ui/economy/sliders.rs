//! Page-owned, local scenario drafts. Control input never runs a model.
use crate::{
    Hook, EconomySection, ECONOMY_SECTION, ENDGAME_SETTINGS, PLANNER_SETTINGS,
    PAGE, ICE, PREFERENCES, locale, notify, russian, tr, ui_state, update,
};
use crate::sunbird::plugin::ui::{Component, Node, Select, SelectEntry, Slider, SliderMark, Text, TextStyle, UiError};
use crate::ui::components::{node, text};
use super::{economy_section_active, planner_button};

enum DraftOptions {
    Slider { min:u32,max:u32 },
    Horizon(&'static [u32]),
}
struct DraftControl {
    tag: Hook,
    options: DraftOptions,
    title: &'static str,
    applied: u32,
    selected: u32,
    label: Node,
}
fn label(tag:Hook,title:&str,options:&DraftOptions,selected:u32,applied:u32)->Component{
    let format_value=|n|match options{
        DraftOptions::Horizon(_)=>locale::horizon_label(PREFERENCES.get().language,n),
        DraftOptions::Slider{max,..} if tag==Hook::EndgameBallsSlider=>format!("{n} / {max}"),
        DraftOptions::Slider{..}=>lf!("{n}s","{n} с"),
    };
    // A select already displays its selected entry. Show applied value only
    // while dirty. Sliders still need a numeric value next to their title.
    let value=match options{
        DraftOptions::Horizon(_) if selected==applied=>tr(title).to_owned(),
        DraftOptions::Horizon(_)=>lf!("{} · Applied: {}","{} · Применено: {}",tr(title),format_value(applied)),
        _ if selected==applied=>format!("{} · {}",tr(title),format_value(applied)),
        _=>lf!("{} · Selected: {} · Applied: {}","{} · Выбрано: {} · Применено: {}",tr(title),format_value(selected),format_value(applied)),
    };
    Component::Text(Text{value,style:TextStyle::Label,color:if selected==applied{None}else{Some(ICE)}})
}
#[derive(Default)]
pub(crate) struct ScenarioDraft {
    controls: Vec<DraftControl>,
}
impl ScenarioDraft {
    /// Build the native control before inserting anything. A refused control
    /// leaves the original stepper available with unchanged semantics.
    pub(super) fn slider(&mut self,parent:&Node,tag:Hook,title:&'static str,min:u32,max:u32,value:u32)->Result<bool,String>{
        let marks=[min,max].into_iter().map(|n|SliderMark{value:n as f32,label:Some(n.to_string())}).collect();
        let slider=match Node::create_slider(tag.into(),&Slider{min:min as f32,max:max as f32,step:1.0,value:value as f32,marks}){
            Ok(n)=>n,
            Err(UiError::NotFoundInThisBuild|UiError::NotOnThisPlatform)=>return Ok(false),
            Err(e)=>return Err(e.name().to_owned()),
        };
        self.add_control(parent,tag,title,DraftOptions::Slider{min,max},value,slider)
    }
    pub(super) fn horizon(&mut self,parent:&Node,tag:Hook,options:&'static [u32],value:u32)->Result<bool,String>{
        let entries=options.iter().map(|&seconds|SelectEntry{
            value:seconds.to_string(),label:locale::horizon_label(PREFERENCES.get().language,seconds),
        }).collect();
        let select=match Node::create_select(tag.into(),&Select{entries,selected:Some(value.to_string())}){
            Ok(n)=>n,
            Err(UiError::NotFoundInThisBuild|UiError::NotOnThisPlatform)=>return Ok(false),
            Err(e)=>return Err(e.name().to_owned()),
        };
        self.add_control(parent,tag,"Planning horizon",DraftOptions::Horizon(options),value,select)
    }
    fn add_control(&mut self,parent:&Node,tag:Hook,title:&'static str,options:DraftOptions,value:u32,control:Node)->Result<bool,String>{
        let label=node(Hook::Static,label(tag,title,&options,value,value))?;
        parent.insert(&label,None);
        parent.insert(&control,None);
        self.controls.push(DraftControl{tag,options,title,applied:value,selected:value,label});
        Ok(true)
    }
    pub(super) fn finish(&self,root:&Node)->Result<(),String>{
        if self.controls.is_empty(){return Ok(());}
        planner_button(root,Hook::ScenarioApply,"Apply scenario values",false,false)?;
        text(root,"Apply scenario values to update the scenario. Other actions discard unapplied edits.",TextStyle::Muted,None)
    }
    pub(crate) fn dirty(&self)->bool{self.controls.iter().any(|s|s.selected!=s.applied)}
    fn selected(&self,tag:Hook)->Option<u32>{
        self.controls.iter().find(|s|s.tag==tag).map(|s|s.selected)
    }
    fn input(&mut self,tag:Hook,raw:&str)->Result<(),String>{
        let Some(s)=self.controls.iter_mut().find(|s|s.tag==tag) else{return Ok(());};
        let value=match &s.options{
            DraftOptions::Slider{min,max}=>ui_state::slider_integer(raw,*min,*max),
            DraftOptions::Horizon(options)=>ui_state::horizon_option(raw,options),
        };
        let Some(value)=value else{return Ok(());};
        if value==s.selected{return Ok(());}
        // Only the adjacent text node changes. Do not write applied settings,
        // rebuild the body, or calculate here.
        s.label.update(&label(tag,s.title,&s.options,value,s.applied)).map_err(|e|e.name().to_owned())?;
        s.selected=value;
        Ok(())
    }
}
pub(crate) fn scenario_input(tag:Hook,raw:&str)->Result<(),String>{
    let section=match tag{
        Hook::PlannerIntervalSlider|Hook::PlannerHorizonSelect=>EconomySection::Planner,
        Hook::EndgameIntervalSlider|Hook::EndgameBallsSlider|Hook::EndgameHorizonSelect=>EconomySection::Endgame,
        _=>return Ok(()),
    };
    if !economy_section_active(section){return Ok(());}
    PAGE.with_borrow_mut(|p|match p.as_mut(){Some(p)=>p.scenario.input(tag,raw),None=>Ok(())})
}
pub(crate) fn scenario_apply()->Result<(),String>{
    let section=ECONOMY_SECTION.with_borrow(|s|*s);
    if !matches!(section,EconomySection::Planner|EconomySection::Endgame)||!economy_section_active(section){return Ok(());}
    let values=PAGE.with_borrow(|p|{
        let p=p.as_ref()?;
        p.scenario.dirty().then(||(
            p.scenario.selected(Hook::PlannerIntervalSlider),
            p.scenario.selected(Hook::PlannerHorizonSelect),
            p.scenario.selected(Hook::EndgameIntervalSlider),
            p.scenario.selected(Hook::EndgameHorizonSelect),
            p.scenario.selected(Hook::EndgameBallsSlider),
        ))
    });
    let Some((planner_interval,planner_horizon,endgame_interval,endgame_horizon,balls))=values else{return Ok(());};
    match section{
        EconomySection::Planner=>{
            let mut s=PLANNER_SETTINGS.get();
            if let Some(value)=planner_interval{s.adjust_interval(value as i32-s.interval() as i32);}
            if let Some(value)=planner_horizon{s.select_horizon(value);}
            PLANNER_SETTINGS.set(s);
        },
        EconomySection::Endgame=>{
            let mut s=ENDGAME_SETTINGS.get();
            if let Some(value)=endgame_interval{s.adjust_interval(value as i32-s.interval() as i32);}
            if let Some(value)=balls{s.copy_inventory(value);}
            if let Some(value)=endgame_horizon{s.select_horizon(value);}
            ENDGAME_SETTINGS.set(s);
        },
        _=>return Ok(()),
    }
    update(Hook::Economy)
}
/// An explicit calculation must not silently use older applied values.
pub(super) fn require_applied()->bool{
    let dirty=PAGE.with_borrow(|p|p.as_ref().is_some_and(|p|p.scenario.dirty()));
    if dirty{notify("Apply scenario values before calculating.");}
    !dirty
}
