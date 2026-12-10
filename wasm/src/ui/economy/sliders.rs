//! Page-owned, local scenario drafts. Slider input never runs a model.
use crate::{
    Hook, EconomySection, ECONOMY_SECTION, ENDGAME_SETTINGS, PLANNER_SETTINGS,
    PAGE, ICE, notify, russian, tr, ui_state, update,
};
use crate::sunbird::plugin::ui::{Component, Node, Slider, SliderMark, Text, TextStyle, UiError};
use crate::ui::components::{node, text};
use super::{economy_section_active, planner_button};

struct DraftSlider {
    tag: Hook,
    min: u32,
    max: u32,
    applied: u32,
    selected: u32,
    label: Node,
}
fn label(tag:Hook,selected:u32,applied:u32,max:u32)->Component{
    let format_value=|n|if tag==Hook::EndgameBallsSlider{format!("{n} / {max}")}else{lf!("{n}s","{n} с")};
    let value=if selected==applied{format_value(applied)}else{
        lf!("Selected: {} · Applied: {}","Выбрано: {} · Применено: {}",format_value(selected),format_value(applied))
    };
    Component::Text(Text{value,style:TextStyle::Body,color:Some(ICE)})
}
#[derive(Default)]
pub(crate) struct ScenarioDraft {
    sliders: Vec<DraftSlider>,
}
impl ScenarioDraft {
    /// Build the native control before inserting anything. A refused control
    /// leaves the original stepper available with unchanged semantics.
    pub(super) fn slider(&mut self,parent:&Node,tag:Hook,title:&str,min:u32,max:u32,value:u32)->Result<bool,String>{
        let marks=[min,max].into_iter().map(|n|SliderMark{value:n as f32,label:Some(n.to_string())}).collect();
        let slider=match Node::create_slider(tag.into(),&Slider{min:min as f32,max:max as f32,step:1.0,value:value as f32,marks}){
            Ok(n)=>n,
            Err(UiError::NotFoundInThisBuild|UiError::NotOnThisPlatform)=>return Ok(false),
            Err(e)=>return Err(e.name().to_owned()),
        };
        let label=node(Hook::Static,label(tag,value,value,max))?;
        text(parent,title,TextStyle::Label,None)?;
        parent.insert(&label,None);
        parent.insert(&slider,None);
        self.sliders.push(DraftSlider{tag,min,max,applied:value,selected:value,label});
        Ok(true)
    }
    pub(super) fn finish(&self,root:&Node)->Result<(),String>{
        if self.sliders.is_empty(){return Ok(());}
        planner_button(root,Hook::ScenarioApply,"Apply slider values",false,false)?;
        text(root,"Apply slider values to update the scenario. Other actions discard unapplied edits.",TextStyle::Muted,None)
    }
    pub(crate) fn dirty(&self)->bool{self.sliders.iter().any(|s|s.selected!=s.applied)}
    fn selected(&self,tag:Hook)->Option<u32>{
        self.sliders.iter().find(|s|s.tag==tag).map(|s|s.selected)
    }
    fn input(&mut self,tag:Hook,raw:&str)->Result<(),String>{
        let Some(s)=self.sliders.iter_mut().find(|s|s.tag==tag) else{return Ok(());};
        let Some(value)=ui_state::slider_integer(raw,s.min,s.max) else{return Ok(());};
        if value==s.selected{return Ok(());}
        // Only the adjacent text node changes. Do not write applied settings,
        // call update_slider, rebuild the body, or calculate here.
        s.label.update(&label(tag,value,s.applied,s.max)).map_err(|e|e.name().to_owned())?;
        s.selected=value;
        Ok(())
    }
}
pub(crate) fn scenario_input(tag:Hook,raw:&str)->Result<(),String>{
    let section=match tag{
        Hook::PlannerIntervalSlider=>EconomySection::Planner,
        Hook::EndgameIntervalSlider|Hook::EndgameBallsSlider=>EconomySection::Endgame,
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
            p.scenario.selected(Hook::EndgameIntervalSlider),
            p.scenario.selected(Hook::EndgameBallsSlider),
        ))
    });
    let Some((planner_interval,endgame_interval,balls))=values else{return Ok(());};
    match section{
        EconomySection::Planner=>{
            let mut s=PLANNER_SETTINGS.get();
            if let Some(value)=planner_interval{s.adjust_interval(value as i32-s.interval() as i32);}
            PLANNER_SETTINGS.set(s);
        },
        EconomySection::Endgame=>{
            let mut s=ENDGAME_SETTINGS.get();
            if let Some(value)=endgame_interval{s.adjust_interval(value as i32-s.interval() as i32);}
            if let Some(value)=balls{s.copy_inventory(value);}
            ENDGAME_SETTINGS.set(s);
        },
        _=>return Ok(()),
    }
    update(Hook::Economy)
}
/// An explicit calculation must not silently use older applied values.
pub(super) fn require_applied()->bool{
    let dirty=PAGE.with_borrow(|p|p.as_ref().is_some_and(|p|p.scenario.dirty()));
    if dirty{notify("Apply slider values before calculating.");}
    !dirty
}
