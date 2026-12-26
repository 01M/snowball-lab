//! Page-owned typed scenario draft. Only Apply changes model inputs.
use crate::{account_state, read_field, preferences};
use crate::{
    Hook, EconomySection, PAGE, ICE, GOLD, locale, next_ui_generation, notify, russian, scoped_tag, tr, ui_state, update,
    endgame, planner, optimizer::Objective, progression::CollectPolicy,
    scenario::{Values,Field,Edit,EditorState},
};
use crate::sunbird::plugin::ui::{Align, Component, Node, Select, SelectEntry, Slider, SliderMark, Space, Text, TextStyle, UiError};
use crate::ui::components::{node, text, row, button, stack, choice_spec};
use super::economy_section_active;
use super::planner_ui::planner_goal_description;

enum Options{
    Slider{min:u32,max:u32},
    Horizon(&'static [u32]),
}
impl Options{
    fn select(&self,value:u32)->Select{
        let Self::Horizon(options)=self else{unreachable!()};
        Select{entries:options.iter().map(|&seconds|SelectEntry{
            value:seconds.to_string(),label:locale::horizon_label(preferences().language,seconds),
        }).collect(),selected:Some(value.to_string())}
    }
    fn slider(&self,value:u32)->Slider{
        let Self::Slider{min,max}=*self else{unreachable!()};
        Slider{min:min as f32,max:max as f32,step:1.0,value:value as f32,
            marks:[min,max].into_iter().map(|n|SliderMark{value:n as f32,label:Some(n.to_string())}).collect()}
    }
    fn parse(&self,raw:&str)->Option<u32>{
        match self{Self::Slider{min,max}=>ui_state::slider_integer(raw,*min,*max),
            Self::Horizon(options)=>ui_state::horizon_option(raw,options)}
    }
    fn limits(&self)->(u32,u32){
        match self{Self::Slider{min,max}=>(*min,*max),
            Self::Horizon(options)=>(*options.first().expect("horizon presets"),*options.last().expect("horizon presets"))}
    }
}
enum Renderer{Slider{holder:Node,node:Node,generation:u32},Select(Node),Stepper{down:Node,up:Node}}
struct Control{
    tag:Hook,field:Field,title:&'static str,options:Options,label:Node,renderer:Renderer,
}
struct ChoiceControl{tag:Hook,label:&'static str,node:Node}
struct NativeChoices{items:Vec<(Hook,&'static str)>,node:Node}
fn button_state(label:&str,active:bool,disabled:bool)->Component{
    let mut b=button(label,active&&!disabled);
    if let Component::Button(b)=&mut b{b.disabled=disabled;}b
}
fn caption(field:Field,title:&str,options:&Options,native:bool,selected:u32,applied:u32)->Component{
    let format_value=|n|match options{
        Options::Horizon(_)=>locale::horizon_label(preferences().language,n),
        Options::Slider{max,..} if field==Field::Balls=>format!("{n} / {max}"),
        Options::Slider{..}=>lf!("{n}s","{n} с"),
    };
    let select=native&&matches!(options,Options::Horizon(_));
    let value=if select{
        if selected==applied{tr(title).to_owned()}else{
            lf!("{} · Applied: {}","{} · Применено: {}",tr(title),format_value(applied))
        }
    }else if selected==applied{format!("{} · {}",tr(title),format_value(selected))}
    else{lf!("{} · Selected: {} · Applied: {}","{} · Выбрано: {} · Применено: {}",tr(title),format_value(selected),format_value(applied))};
    Component::Text(Text{value,style:if select{TextStyle::Label}else{TextStyle::Body},
        color:if select&&selected==applied{None}else{Some(ICE)}})
}
fn selected_choice(v:Values,tag:Hook)->bool{
    match (v,tag){
        (Values::Planner(_,Objective::Hits),Hook::PlannerHits)|
        (Values::Planner(_,Objective::Coins),Hook::PlannerCoins)|
        (Values::Planner(_,Objective::FastestMax),Hook::PlannerMax)=>true,
        (Values::Planner(..),Hook::PlannerCollectAny)|(Values::Endgame(_),Hook::EndgameCollectAny)=>v.policy()==CollectPolicy::AnySpace,
        (Values::Planner(..),Hook::PlannerCollectFull)|(Values::Endgame(_),Hook::EndgameCollectFull)=>v.policy()==CollectPolicy::FullYield,
        _=>false,
    }
}
fn policy_description(p:CollectPolicy)->&'static str{match p{
    CollectPolicy::AnySpace=>"Collect whenever any space is available (legacy).",
    CollectPolicy::FullYield=>"Collect when the full available shovel yield fits.",
}}
fn muted(value:&str)->Component{Component::Text(Text{value:tr(value).to_owned(),style:TextStyle::Muted,color:None})}

#[derive(Default)]
pub(crate) struct ScenarioDraft{
    baseline:Option<Values>,selected:Option<Values>,generation:u32,editor_valid:bool,
    primary_generation:Option<u32>,
    controls:Vec<Control>,choices:Vec<ChoiceControl>,native_choices:Vec<NativeChoices>,calculations:Vec<(Node,&'static str)>,
    goal_description:Option<Node>,policy_description:Option<Node>,status:Option<Node>,
}
impl ScenarioDraft{
    pub(crate) fn new(applied:Values,selected:Values,generation:u32)->Self{
        Self{baseline:Some(applied),selected:Some(selected),generation,editor_valid:true,..Self::default()}
    }
    pub(crate) fn selected(&self)->Option<Values>{self.selected}
    pub(crate) fn accepts_event(&self,tag:Hook,generation:u32)->bool{
        if tag==Hook::ScenarioApply{return self.primary_generation==Some(generation);}
        for c in &self.controls{
            if c.tag==tag{
                if let Renderer::Slider{generation:current,..}=&c.renderer{return *current==generation;}
            }
        }
        self.generation==generation
    }
    pub(crate) fn dirty(&self)->bool{self.selected!=self.baseline}
    fn editor_state(&self)->EditorState{EditorState::from_state(self.editor_valid,self.dirty())}
    fn action_node(&self,tag:Hook,c:Component)->Result<Node,String>{
        Node::create(scoped_tag(self.generation,tag)?,&c).map_err(|e|e.name().to_owned())
    }
    pub(super) fn action_button(&self,parent:&Node,tag:Hook,label:&str,active:bool,disabled:bool)->Result<(),String>{
        parent.insert(&self.action_node(tag,button_state(label,active,disabled))?,None);Ok(())
    }
    // Sunbird 0.8.8 invokes a lone primary button on Enter. Keep calculations secondary.
    pub(super) fn calculation_button(&mut self,parent:&Node,tag:Hook,label:&'static str,eligible:bool)->Result<(),String>{
        if !eligible{return Ok(());}
        let n=self.action_node(tag,button_state(label,false,self.editor_state()!=EditorState::Ready))?;
        parent.insert(&n,None);self.calculations.push((n,label));Ok(())
    }
    pub(crate) fn primary(&mut self)->Result<Option<Node>,String>{
        self.primary_generation=None;
        if self.editor_state()!=EditorState::Dirty{return Ok(None);}
        // Only a dirty draft has a primary footer. Desktop promotes this
        // direct child and invokes it on Enter. Never put Calculate there.
        let generation=next_ui_generation()?;
        let n=Node::create(scoped_tag(generation,Hook::ScenarioApply)?,&button("Apply scenario values",true))
            .map_err(|e|e.name().to_owned())?;
        self.primary_generation=Some(generation);
        Ok(Some(n))
    }
    fn sync_footer(&mut self,root:&Node,mounted:&mut Option<Node>)->Result<(),String>{
        let wanted=self.editor_state()==EditorState::Dirty;
        if wanted==mounted.is_some(){return Ok(());}
        if let Some(old)=mounted.take(){
            self.primary_generation=None;
            root.remove(&old);
        }
        match self.primary(){
            Ok(Some(n))=>{root.insert(&n,None);*mounted=Some(n);Ok(())},
            Ok(None)=>Ok(()),
            Err(e)=>{self.editor_valid=false;Err(e)},
        }
    }
    fn numeric(&mut self,parent:&Node,field:Field,tag:Hook,title:&'static str,options:Options,down:Hook,up:Hook)->Result<(),String>{
        let selected=self.selected.and_then(|v|v.value(field)).ok_or_else(||"Missing scenario field".to_owned())?;
        let applied=self.baseline.and_then(|v|v.value(field)).ok_or_else(||"Missing applied field".to_owned())?;
        let id=scoped_tag(self.generation,tag)?;
        let native=match &options{
            Options::Slider{..}=>Node::create_slider(id,&options.slider(selected)),
            Options::Horizon(_)=>Node::create_select(id,&options.select(selected)),
        };
        let (label,renderer)=match native{
            Ok(n)=>{
                let label=node(Hook::Static,caption(field,title,&options,true,selected,applied))?;
                parent.insert(&label,None);
                let renderer=if matches!(&options,Options::Slider{..}){
                    let holder=node(Hook::Static,Component::Column(stack(Space::None,Align::Stretch,false)))?;
                    holder.insert(&n,None);parent.insert(&holder,None);
                    Renderer::Slider{holder,node:n,generation:self.generation}
                }else{parent.insert(&n,None);Renderer::Select(n)};
                (label,renderer)
            },
            Err(UiError::NotFoundInThisBuild|UiError::NotOnThisPlatform)=>{
                let controls=row()?;let (min,max)=options.limits();
                let label=node(Hook::Static,caption(field,title,&options,false,selected,applied))?;
                let down=self.action_node(down,button_state("−",false,selected==min))?;
                let up=self.action_node(up,button_state("+",false,selected==max))?;
                controls.insert(&down,None);controls.insert(&label,None);controls.insert(&up,None);
                parent.insert(&controls,None);(label,Renderer::Stepper{down,up})
            },
            Err(e)=>return Err(e.name().to_owned()),
        };
        self.controls.push(Control{tag,field,title,options,label,renderer});Ok(())
    }
    fn choices(&mut self,root:&Node,group:Hook,choices:&[(Hook,&'static str)])->Result<(),String>{
        let value=self.selected.ok_or_else(||"Missing scenario values".to_owned())?;
        let items:Vec<_>=choices.iter().map(|&(tag,label)|(tag,label,selected_choice(value,tag))).collect();
        match Node::create_segmented(scoped_tag(self.generation,group)?,&choice_spec(&items)){
            Ok(control)=>{
                root.insert(&control,None);
                self.native_choices.push(NativeChoices{items:choices.to_vec(),node:control});
                return Ok(());
            },
            Err(UiError::NotFoundInThisBuild|UiError::NotOnThisPlatform)=>{},
            Err(e)=>return Err(e.name().to_owned()),
        }
        let controls=row()?;
        for &(tag,label) in choices{
            let n=self.action_node(tag,button(label,selected_choice(value,tag)))?;
            controls.insert(&n,None);self.choices.push(ChoiceControl{tag,label,node:n});
        }
        root.insert(&controls,None);Ok(())
    }
    fn policy(&mut self,root:&Node,planner:bool)->Result<(),String>{
        let v=self.selected.ok_or_else(||"Missing scenario values".to_owned())?;
        text(root,"Collect policy",TextStyle::Label,None)?;
        let choices=if planner{[(Hook::PlannerCollectAny,"Any space"),(Hook::PlannerCollectFull,"Full yield")]}
            else{[(Hook::EndgameCollectAny,"Any space"),(Hook::EndgameCollectFull,"Full yield")]};
        self.choices(root,if planner{Hook::PlannerPolicySegment}else{Hook::EndgamePolicySegment},&choices)?;
        let description=node(Hook::Static,muted(policy_description(v.policy())))?;
        root.insert(&description,None);self.policy_description=Some(description);Ok(())
    }
    pub(super) fn planner_form(&mut self,root:&Node,show_goal:bool)->Result<(),String>{
        let Some(Values::Planner(_,objective))=self.selected else{return Err("Missing planner draft".to_owned());};
        if show_goal{
            text(root,"Goal",TextStyle::Label,None)?;
            self.choices(root,Hook::PlannerGoalSegment,&[(Hook::PlannerHits,"Maximum hits"),(Hook::PlannerCoins,"Maximum coins"),(Hook::PlannerMax,"Fastest MAX")])?;
            let n=node(Hook::Static,muted(planner_goal_description(objective)))?;
            root.insert(&n,None);self.goal_description=Some(n);
        }
        self.numeric(root,Field::Interval,Hook::PlannerIntervalSlider,"Throw interval",
            Options::Slider{min:crate::economy::OBSERVED_THROW_COOLDOWN,max:crate::economy::MAX_INTERVAL},Hook::PlannerIntervalDown,Hook::PlannerIntervalUp)?;
        self.numeric(root,Field::Horizon,Hook::PlannerHorizonSelect,"Planning horizon",Options::Horizon(&planner::Settings::HORIZONS),Hook::PlannerHorizonDown,Hook::PlannerHorizonUp)?;
        self.policy(root,true)?;
        self.finish(root,Hook::PlannerReset,"Reset planner")
    }
    pub(super) fn endgame_form(&mut self,root:&Node,capacity:u32,current_inventory:Option<u32>)->Result<(),String>{
        self.numeric(root,Field::Interval,Hook::EndgameIntervalSlider,"Throw interval",
            Options::Slider{min:crate::economy::OBSERVED_THROW_COOLDOWN,max:crate::economy::MAX_INTERVAL},Hook::EndgameIntervalDown,Hook::EndgameIntervalUp)?;
        self.numeric(root,Field::Horizon,Hook::EndgameHorizonSelect,"Planning horizon",Options::Horizon(&endgame::Settings::HORIZONS),Hook::EndgameHorizonDown,Hook::EndgameHorizonUp)?;
        self.policy(root,false)?;
        self.numeric(root,Field::Balls,Hook::EndgameBallsSlider,"Starting snowballs",Options::Slider{min:0,max:capacity},Hook::EndgameBallsDown,Hook::EndgameBallsUp)?;
        let presets=row()?;
        self.action_button(&presets,Hook::EndgameEmpty,"Empty inventory",false,false)?;
        self.action_button(&presets,Hook::EndgameFull,"Full inventory",false,false)?;
        if current_inventory.is_some_and(|n|n>0&&n<capacity){
            self.action_button(&presets,Hook::EndgameCopyInventory,"Copy MAX inventory",false,false)?;
        }
        root.insert(&presets,None);
        self.finish(root,Hook::EndgameReset,"Reset endgame")
    }
    fn status_component(&self)->Component{
        let value=tr(if self.dirty(){
            "Unapplied changes · results use applied values. Leaving this section discards edits."
        }else{"Scenario values applied."}).to_owned();
        Component::Text(Text{value,style:if self.dirty(){TextStyle::Body}else{TextStyle::Muted},color:if self.dirty(){Some(GOLD)}else{None}})
    }
    fn finish(&mut self,root:&Node,reset:Hook,label:&str)->Result<(),String>{
        let controls=row()?;
        self.action_button(&controls,reset,label,false,false)?;
        let status=node(Hook::Static,self.status_component())?;
        controls.insert(&status,None);self.status=Some(status);
        root.insert(&controls,None);Ok(())
    }
    fn edit(&mut self,edit:Edit,source:Option<Hook>)->Result<(),String>{
        let (Some(previous),Some(applied))=(self.selected,self.baseline)else{return Ok(());};
        if !self.editor_valid{return Err("Scenario editor needs Refresh".to_owned());}
        let mut next=previous;next.edit(edit);
        if next==previous{return Ok(());}
        // Values are authoritative even if a host update fails. Refresh can
        // redraw the same selected values. Never run a model here.
        self.selected=Some(next);
        self.editor_valid=false;
        for c in &mut self.controls{
            let (Some(value),Some(old),Some(base))=(next.value(c.field),previous.value(c.field),applied.value(c.field))else{continue;};
            if value==old{continue;}
            let native=matches!(&c.renderer,Renderer::Slider{..}|Renderer::Select(_));
            c.label.update(&caption(c.field,c.title,&c.options,native,value,base)).map_err(|e|e.name().to_owned())?;
            match &mut c.renderer{
                // The inspected desktop slider retains a drag while its last
                // programmatic range/value tuple is unchanged. Resetting to
                // that tuple through update_slider can leave the old thumb.
                // Replace only this control, with a fresh event generation.
                Renderer::Slider{holder,node,generation} if source!=Some(c.tag)=>{
                    let fresh=next_ui_generation()?;
                    let replacement=Node::create_slider(scoped_tag(fresh,c.tag)?,&c.options.slider(value))
                        .map_err(|e|e.name().to_owned())?;
                    holder.insert(&replacement,Some(node));holder.remove(node);
                    *node=replacement;*generation=fresh;
                },
                Renderer::Select(n) if source!=Some(c.tag)=>n.update_select(&c.options.select(value)).map_err(|e|e.name().to_owned())?,
                Renderer::Stepper{down,up}=>{
                    let (min,max)=c.options.limits();
                    down.update(&button_state("−",false,value==min)).map_err(|e|e.name().to_owned())?;
                    up.update(&button_state("+",false,value==max)).map_err(|e|e.name().to_owned())?;
                },
                _=>{},
            }
        }
        for c in &self.native_choices{
            if c.items.iter().any(|(tag,_)|selected_choice(previous,*tag)!=selected_choice(next,*tag)){
                let items:Vec<_>=c.items.iter().map(|&(tag,label)|(tag,label,selected_choice(next,tag))).collect();
                c.node.update_segmented(&choice_spec(&items)).map_err(|e|e.name().to_owned())?;
            }
        }
        for c in &self.choices{
            let active=selected_choice(next,c.tag);
            if active!=selected_choice(previous,c.tag){
                c.node.update(&button(c.label,active)).map_err(|e|e.name().to_owned())?;
            }
        }
        if let (Some(n),Values::Planner(_,goal),Values::Planner(_,old))=(&self.goal_description,next,previous){
            if goal!=old{n.update(&muted(planner_goal_description(goal))).map_err(|e|e.name().to_owned())?;}
        }
        if next.policy()!=previous.policy(){
            if let Some(n)=&self.policy_description{n.update(&muted(policy_description(next.policy()))).map_err(|e|e.name().to_owned())?;}
        }
        if let Some(n)=&self.status{n.update(&self.status_component()).map_err(|e|e.name().to_owned())?;}
        if (previous!=applied)!=(next!=applied){
            for (n,label) in &self.calculations{
                n.update(&button_state(label,false,next!=applied)).map_err(|e|e.name().to_owned())?;
            }
        }
        self.editor_valid=true;
        Ok(())
    }
    fn input(&mut self,tag:Hook,raw:&str)->Result<(),String>{
        let edit=self.controls.iter().find(|c|c.tag==tag&&matches!(&c.renderer,Renderer::Slider{..}|Renderer::Select(_)))
            .and_then(|c|c.options.parse(raw).map(|v|Edit::Set(c.field,v)));
        match edit{Some(edit)=>self.edit(edit,Some(tag)),None=>Ok(())}
    }
}
pub(super) fn scenario_edit(edit:Edit)->Result<(),String>{
    PAGE.with_borrow_mut(|p|match p.as_mut(){
        Some(p)=>{p.scenario.edit(edit,None)?;p.scenario.sync_footer(&p._root,&mut p.scenario_action)},
        None=>Ok(()),
    })
}
pub(crate) fn scenario_input(tag:Hook,raw:&str)->Result<(),String>{
    let section=match tag{
        Hook::PlannerIntervalSlider|Hook::PlannerHorizonSelect=>EconomySection::Planner,
        Hook::EndgameIntervalSlider|Hook::EndgameBallsSlider|Hook::EndgameHorizonSelect=>EconomySection::Endgame,
        _=>return Ok(()),
    };
    if !economy_section_active(section){return Ok(());}
    PAGE.with_borrow_mut(|p|match p.as_mut(){
        Some(p)=>{p.scenario.input(tag,raw)?;p.scenario.sync_footer(&p._root,&mut p.scenario_action)},
        None=>Ok(()),
    })
}
pub(crate) fn scenario_apply()->Result<(),String>{
    let section=account_state(|owned|read_field(&owned.economy_section,|s|*s));
    if !matches!(section,EconomySection::Planner|EconomySection::Endgame)||!economy_section_active(section){return Ok(());}
    if !PAGE.with_borrow(|p|p.as_ref().is_some_and(|p|p.scenario.editor_valid)){
        notify("Refresh the scenario editor before applying.");return Ok(());
    }
    let values=PAGE.with_borrow(|p|{
        let p=p.as_ref()?;
        if p.scenario.dirty(){p.scenario.selected()}else{None}
    });
    match (section,values){
        (EconomySection::Planner,Some(Values::Planner(s,o)))=>{account_state(|owned|owned.planner_settings.set(s));account_state(|owned|owned.planner_objective.set(o));},
        (EconomySection::Endgame,Some(Values::Endgame(s)))=>account_state(|owned|owned.endgame_settings.set(s)),
        _=>return Ok(()),
    }
    update(Hook::Economy)
}
/// Explicit calculations use the applied inputs only.
pub(super) fn require_applied()->bool{
    match PAGE.with_borrow(|p|p.as_ref().map_or(EditorState::Invalid,|p|p.scenario.editor_state())){
        EditorState::Ready=>true,
        EditorState::Invalid=>{notify("Refresh the scenario editor before applying.");false},
        EditorState::Dirty=>{notify("Apply scenario values before calculating.");false},
    }
}
