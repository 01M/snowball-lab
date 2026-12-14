//! Shared UI construction and chart rendering. No runtime state ownership.
use crate::{Hook, ICE, GOLD, tr, ui_state, chart_text};
use crate::board::{Snapshot, PlotSize, inventory_fill, trend_coords};
use crate::sunbird::plugin::{
    types::Icon,
    ui::{Align, Badge, Button, ButtonStyle, Component, Node, Progress, Scroll, Select, SelectEntry, Space, Stack, Text, TextStyle, UiError},
};

pub(crate) fn node(tag: Hook, component: Component) -> Result<Node, String> {
    Node::create(crate::body_tag(tag)?, &component).map_err(|e| e.name().to_owned())
}
pub(crate) fn stack(gap: Space, align: Align, wrap: bool) -> Stack { Stack { gap, align, wrap } }
pub(crate) fn column() -> Result<Node, String> {
    node(Hook::Static, Component::Column(stack(Space::Sm, Align::Start, false)))
}
pub(crate) fn compact_column() -> Result<Node,String>{
    node(Hook::Static,Component::Column(stack(Space::Xs,Align::Start,false)))
}
pub(crate) fn metric_column()->Result<Node,String>{
    node(Hook::Static,Component::Column(stack(Space::None,Align::Start,false)))
}
pub(crate) fn row() -> Result<Node, String> {
    node(Hook::Static, Component::Row(stack(Space::Sm, Align::Center, true)))
}
pub(crate) fn text(parent: &Node, value: &str, style: TextStyle, color: Option<u32>) -> Result<(), String> {
    parent.insert(&node(Hook::Static, Component::Text(Text { value: tr(value).to_owned(), style, color }))?, None);
    Ok(())
}
/// Positive, read-only status. The host default badge is red on the
/// dev.18 reference build; use a dark green background, not pale text GREEN.
/// White on #166534 has approximately 7.13:1 contrast; verify actual host text.
pub(crate) fn success_badge(parent:&Node,label:&str,fallback_style:TextStyle)->Result<(),String>{
    match Node::create_badge(Hook::Static.into(),&Badge{text:tr(label).to_owned(),color:Some(0x166534)}){
        Ok(badge)=>{parent.insert(&badge,None);Ok(())},
        Err(UiError::NotFoundInThisBuild|UiError::NotOnThisPlatform)=>text(parent,label,fallback_style,Some(crate::GREEN)),
        Err(e)=>Err(e.name().to_owned()),
    }
}
pub(crate) fn divider(parent: &Node) -> Result<(), String> {
    parent.insert(&node(Hook::Static, Component::Divider)?, None);
    Ok(())
}
pub(crate) fn button(label: &str, active: bool) -> Component {
    Component::Button(Button {
        label: tr(label).to_owned(), icon: None,
        style: if active { ButtonStyle::Primary } else { ButtonStyle::Secondary },
        active, disabled: false,
    })
}
/// A selection is not a primary action. Prefer native segmented controls;
/// unsupported hosts keep the existing, unambiguous active-button fallback.
pub(crate) fn choice_spec(items:&[(Hook,&str,bool)])->Select{
    Select{
        entries:items.iter().map(|(tag,label,_)|SelectEntry{
            value:u32::from(*tag).to_string(),label:crate::locale::segment_label(crate::preferences().language,label).to_owned(),
        }).collect(),
        selected:items.iter().find(|(_,_,active)|*active).map(|(tag,_,_)|u32::from(*tag).to_string()),
    }
}
pub(crate) fn choice_group(parent:&Node,group:Hook,items:&[(Hook,&str,bool)])->Result<(),String>{
    match Node::create_segmented(crate::body_tag(group)?,&choice_spec(items)){
        Ok(control)=>{parent.insert(&control,None);Ok(())},
        Err(UiError::NotFoundInThisBuild|UiError::NotOnThisPlatform)=>{
            let controls=row()?;
            for &(tag,label,active) in items{controls.insert(&node(tag,button(label,active))?,None);}
            parent.insert(&controls,None);Ok(())
        },
        Err(e)=>Err(e.name().to_owned()),
    }
}
pub(crate) fn grid(parent: &Node, values: &[(&str, &str, u32)]) -> Result<(), String> {
    grid_metrics(parent,2,values)
}
pub(crate) fn grid_metrics(parent:&Node,columns:u8,values:&[(&str,&str,u32)])->Result<(),String>{
    let grid=grid_node(columns)?;
    for (label, value, color) in values {
        let c = metric_column()?;
        text(&c, label, TextStyle::Label, None)?;
        text(&c, value, TextStyle::Heading, Some(*color))?;
        grid.insert(&c, None);
    }
    parent.insert(&grid, None);
    Ok(())
}
// Identical outer bounds for all progress states, using a fixed palette
// rather than one unique SVG asset per thousandth of a cell.
const SEGMENT_FULL: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><rect x="3" y="8" width="18" height="8" rx="1" fill="currentColor" stroke="currentColor" stroke-width="1.5"/></svg>"#;
const SEGMENT_EMPTY: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><rect x="3" y="8" width="18" height="8" rx="1" fill="none" stroke="currentColor" stroke-width="1.5"/></svg>"#;
fn segment_svg(fill:u32)->String{
    match ui_state::segment_palette(fill){
        0=>SEGMENT_EMPTY.to_owned(),
        20=>SEGMENT_FULL.to_owned(),
        n=>format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><rect x="3" y="8" width="18" height="8" rx="1" fill="none" stroke="currentColor" stroke-width="1.5"/><rect x="3.75" y="8.75" width="{:.3}" height="6.5" rx="0.5" fill="currentColor"/></svg>"#,16.5*f64::from(n)/20.0)
    }
}
fn segment_count(value: u32, max: u32, slots: u32) -> u32 {
    if max == 0 { return 0; }
    ((u64::from(value.min(max)) * u64::from(slots) + u64::from(max)/2) / u64::from(max)) as u32
}
// A native bar is a single host node. Unsupported host builds retain the
// previous renderer; unexpected errors follow normal UI error handling.
fn native_progress(parent:&Node,label:&str,value:u32,max:u32)->Result<Option<Node>,String>{
    let Some(value)=ui_state::progress_fraction(value,max) else{return Ok(None);};
    match Node::create_progress(Hook::Static.into(),&Progress{value,label:tr(label).to_owned()}){
        Ok(bar)=>{parent.insert(&bar,None);Ok(Some(bar))}
        Err(UiError::NotFoundInThisBuild|UiError::NotOnThisPlatform)=>Ok(None),
        Err(e)=>Err(e.name().to_owned()),
    }
}
pub(crate) fn segments(parent: &Node, label:&str, value: u32, max: u32, slots: u32) -> Result<(), String> {
    let slots = slots.min(10);
    if slots>0&&native_progress(parent,label,value,max)?.is_some(){return Ok(());}
    let filled = segment_count(value, max, slots);
    let r = node(Hook::Static, Component::Row(stack(Space::None, Align::Center, false)))?;
    for i in 0..slots {
        let svg = if i < filled { SEGMENT_FULL } else { SEGMENT_EMPTY };
        if let Ok(n) = node(Hook::Static, Component::Icon(Icon::Svg(svg.to_owned()))) {
            r.insert(&n, None);
        }
    }
    parent.insert(&r, None);
    Ok(())
}
pub(crate) fn icon(parent: &Node, path: &str) {
    let svg = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 24 24\"><path fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\" d=\"{path}\"/></svg>");
    if let Ok(n) = node(Hook::Static, Component::Icon(Icon::Svg(svg))) { parent.insert(&n, None); }
}
pub(crate) fn grid_node(columns: u8) -> Result<Node, String> {
    node(Hook::Static, Component::Scroll(Scroll { max_height: None, columns }))
}
/// Shared upgrade presentation for Overview and Shop. The level remains
/// visible even when the progress bar is omitted at completion. A stale
/// snapshot must not acquire a new positive status badge.
pub(crate) fn upgrade_card(name:&str,level:u32,max:u32,path:&str,fresh:bool)->Result<Node,String>{
    let c=compact_column()?;
    let heading=node(Hook::Static,Component::Row(stack(Space::Xs,Align::Center,true)))?;
    icon(&heading,path);
    text(&heading,name,TextStyle::Body,None)?;
    let completed=max>0&&level==max;
    text(&heading,&format!("{level} / {max}"),TextStyle::Label,Some(ICE))?;
    if completed&&fresh{success_badge(&heading,"MAX",TextStyle::Label)?;}
    c.insert(&heading,None);
    if max>0&&!completed{segments(&c,name,level,max,max)?;}
    Ok(c)
}
pub(crate) const POCKET_ICON: &str = "M6 8h12l2 13H4L6 8z M9 8V5a3 3 0 0 1 6 0v3 M8 14h8";
pub(crate) const SHOVEL_ICON: &str = "M14 4l6 6 M17 7L8 16 M4 13l7 7-5 1-3-3 1-5z";
pub(crate) const AIM_ICON: &str = "M12 3v4 M12 17v4 M3 12h4 M17 12h4 M12 7a5 5 0 1 0 0 10 5 5 0 0 0 0-10z";
pub(crate) const MITTEN_ICON: &str = "M6 15V8a2 2 0 0 1 4 0V5a2 2 0 0 1 4 0v3a2 2 0 0 1 4 0v8l-3 5H8l-2-6z";
pub(crate) fn cell(parent:&Node,value:&str,style:TextStyle,color:Option<u32>)->Result<(),String>{
    let c=column()?;text(&c,value,style,color)?;parent.insert(&c,None);Ok(())
}
/// Uniform outer Column for dense table headers and rows. The desktop
/// grid sizes each row independently, so mixing bare Row/Text with Column
/// as cells breaks alignment even when the parent has fixed column count.
pub(crate) fn dense_cell(parent:&Node,value:&str,style:TextStyle,color:Option<u32>)->Result<(),String>{
    let c=metric_column()?;text(&c,value,style,color)?;parent.insert(&c,None);Ok(())
}
pub(crate) fn inventory_bar(parent:&Node,label:&str,value:u32,max:u32)->Result<(),String>{
    fractional_bar(parent,label,value,max,max.min(10))
}
pub(crate) fn fractional_bar(parent:&Node,label:&str,value:u32,max:u32,slots:u32)->Result<(),String>{
    fractional_bar_handle(parent,label,value,max,slots).map(|_|())
}
/// Only Overview retains these handles. The SVG fallback remains static.
pub(crate) fn inventory_bar_handle(parent:&Node,label:&str,value:u32,max:u32)->Result<Option<Node>,String>{
    fractional_bar_handle(parent,label,value,max,max.min(10))
}
fn fractional_bar_handle(parent:&Node,label:&str,value:u32,max:u32,slots:u32)->Result<Option<Node>,String>{
    if slots>0{
        if let Some(bar)=native_progress(parent,label,value,max)?{return Ok(Some(bar));}
    }
    let r=node(Hook::Static,Component::Row(stack(Space::None,Align::Center,false)))?;
    for i in 0..slots{
        let fill=inventory_fill(value,max,slots,i);
        let svg=segment_svg(fill);
        r.insert(&node(Hook::Static,Component::Icon(Icon::Svg(svg)))?,None);
    }
    parent.insert(&r,None);Ok(None)
}
pub(crate) fn chart_size_button(root:&Node,size:PlotSize,is_text:bool,bounded:bool)->Result<(),String>{
    choice_group(root,Hook::ChartModeTabs,&[(Hook::ChartSizeToggle,"Wide",!is_text&&size==PlotSize::Wide),(Hook::ChartCompact,"Compact",!is_text&&size==PlotSize::Compact),(Hook::ChartTextToggle,"Text",is_text)])?;
    if is_text{text(root,"Text charts · approximate resolution",TextStyle::Muted,None)?;}
    else if bounded{
        text(root,"Approximate chart · use Text if blank.",TextStyle::Muted,None)?;
    }else{text(root,"SVG may disappear during long sessions. Switch to Text if blank.",TextStyle::Muted,Some(GOLD))?;}
    Ok(())
}
/// The renderer fixes each SVG icon at 20px, so compose a bounded tile grid.
/// Zero gap in both axes; host layout/seams still require live verification.
pub(crate) fn plot_grid(parent:&Node,size:PlotSize,mut tile:impl FnMut(u32,u32)->String)->Result<(),String>{
    let chart=node(Hook::Static,Component::Column(stack(Space::None,Align::Start,false)))?;
    for y in 0..size.rows(){
        let row=node(Hook::Static,Component::Row(stack(Space::None,Align::Center,false)))?;
        for x in 0..size.columns(){
            let svg=format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">{}</svg>"#,tile(x,y));
            row.insert(&node(Hook::Static,Component::Icon(Icon::Svg(svg)))?,None);
        }
        chart.insert(&row,None);
    }
    parent.insert(&chart,None);Ok(())
}
pub(crate) fn trend(parent:&Node,rows:&[Snapshot],rank:usize,lo:i64,hi:i64,size:PlotSize,is_text:bool)->Result<(),String>{
    let points=trend_coords(rows,rank,lo,hi,size);
    if is_text{
        let (cols,lines)=match size{PlotSize::Compact=>(42,3),PlotSize::Wide=>(42,4)};
        let graph=chart_text::render(std::slice::from_ref(&points),(size.width(),size.height()),cols,lines);
        text(parent,&graph,TextStyle::Code,None)
    }else{
        let mut tiles=chart_text::bounded_svg_tiles(&points,size).into_iter();
        plot_grid(parent,size,|_,_|tiles.next().expect("fixed plot tile count"))
    }
}
