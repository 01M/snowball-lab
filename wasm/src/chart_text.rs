//! Bounded monochrome chart raster and finite local SVG palette.
use crate::board::{PlotSize,tile_segments};
use std::fmt::Write as _;
const MAX_COLUMNS:usize=72;
const MAX_ROWS:usize=12;
struct Raster{columns:usize,rows:usize,cells:Vec<u8>}
impl Raster{
    fn new(columns:usize,rows:usize)->Self{
        let columns=columns.clamp(1,MAX_COLUMNS);let rows=rows.clamp(1,MAX_ROWS);
        Self{columns,rows,cells:vec![0;columns*rows]}
    }
    fn dot(&mut self,x:i32,y:i32){
        if x<0||y<0||x as usize>=self.columns*2||y as usize>=self.rows*4{return;}
        let (x,y)=(x as usize,y as usize);
        const BITS:[[u8;2];4]=[[1,8],[2,16],[4,32],[64,128]];
        self.cells[(y/4)*self.columns+x/2]|=BITS[y%4][x%2];
    }
    fn line(&mut self,(mut x,mut y):(i32,i32),(x1,y1):(i32,i32)){
        let dx=(x1-x).abs();let dy=-(y1-y).abs();
        let sx=if x<x1{1}else{-1};let sy=if y<y1{1}else{-1};
        let mut err=dx+dy;
        loop{
            self.dot(x,y);
            if x==x1&&y==y1{break;}
            let e=2*err;
            if e>=dy{err+=dy;x+=sx;}
            if e<=dx{err+=dx;y+=sy;}
        }
    }
    fn finish(self)->String{
        let mut out=String::with_capacity(self.columns*self.rows*3+self.rows-1);
        for (i,row) in self.cells.chunks(self.columns).enumerate(){
            if i>0{out.push('\n');}
            for &bits in row{out.push(char::from_u32(0x2800+u32::from(bits)).expect("Braille range"));}
        }
        out
    }
}
fn rasterize<'a>(runs:impl IntoIterator<Item=&'a [(u32,u32)]>,source:(u32,u32),columns:usize,rows:usize)->Raster{
    let mut raster=Raster::new(columns,rows);
    let xmax=(raster.columns*2-1) as u64;let ymax=(raster.rows*4-1) as u64;
    let scale=|v:u32,max:u32,dst:u64|->i32{
        if max==0{0}else{((u64::from(v.min(max))*dst+u64::from(max)/2)/u64::from(max)) as i32}
    };
    let point=|(x,y):(u32,u32)|(scale(x,source.0,xmax),scale(y,source.1,ymax));
    for run in runs{
        if let Some(&first)=run.first(){let (x,y)=point(first);raster.dot(x,y);}
        for pair in run.windows(2){raster.line(point(pair[0]),point(pair[1]));}
    }
    raster
}
/// Source coordinates are inclusive at both ends. Draw runs separately:
/// no line over unobserved segments, although sub-cell gaps may quantize away.
pub fn render(runs:&[Vec<(u32,u32)>],source:(u32,u32),columns:usize,rows:usize)->String{
    rasterize(runs.iter().map(Vec::as_slice),source,columns,rows).finish()
}
// A simple clipped segment is quantized to one of 25 local endpoints.
// 25*26/2 = 325 unordered endpoint pairs (including a dot). Complex tiles
// use one of 256 2x4 occupancy masks, not a new path for every observation.
// The same tile always has identical bytes, regardless of rank/time/position.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Tile{Line(u8,u8),Mask(u8)}
impl Tile{
    fn line(a:(f64,f64),b:(f64,f64))->Self{
        let q=|(x,y):(f64,f64)|((y/6.0).round().clamp(0.0,4.0) as u8)*5+
            ((x/6.0).round().clamp(0.0,4.0) as u8);
        let (a,b)=(q(a),q(b));Self::Line(a.min(b),a.max(b))
    }
    // Merge touching or overlapping collinear segments. A dense flat
    // series must not become a fat raster simply because it has more samples.
    fn merge(self,other:Self)->Option<Self>{
        let (Self::Line(a,b),Self::Line(c,d))=(self,other)else{return None;};
        if a==b&&c==d{return (a==c).then_some(self);}
        if a>d||c>b{return None;}
        let (s,t)=if a==b{(c,d)}else{(a,b)};
        let xy=|p:u8|(i32::from(p%5),i32::from(p/5));
        let (x,y)=xy(s);let (u,v)=xy(t);
        let collinear=|p:u8|{let (px,py)=xy(p);(u-x)*(py-y)==(v-y)*(px-x)};
        [a,b,c,d].into_iter().all(collinear).then_some(Self::Line(a.min(c),b.max(d)))
    }
    fn svg(self)->String{
        match self{
            Self::Line(a,b)=>{
                let (x,y)=(a%5*6,a/5*6);let (u,v)=(b%5*6,b/5*6);
                if a==b{format!(r#"<circle cx="{x}" cy="{y}" r="1" fill="currentColor"/>"#)}
                else{format!(r#"<path d="M{x} {y} L{u} {v}" stroke="currentColor" stroke-width="2" stroke-linecap="round" fill="none"/>"#)}
            },
            Self::Mask(bits)=>{
                let mut out=String::new();
                // Occupied cells are small sample marks, not solid blocks.
                // Keep the 256 masks and never invent connections between cells.
                const BITS:[[u8;2];4]=[[1,8],[2,16],[4,32],[64,128]];
                for (y,row) in BITS.iter().enumerate(){for (x,bit) in row.iter().enumerate(){
                    if bits&*bit!=0{let _=write!(out,r#"<circle cx="{}" cy="{}" r="1" fill="currentColor"/>"#,x*12+6,y*6+3);}
                }}
                out
            },
        }
    }
}
type Point=(f64,f64);
type ClippedSegment=(Point,Point);
/// A connected, nearly straight fragment can use the existing line palette.
/// Only simplify within half of the 6-unit endpoint quantization step.
/// Never bridge a gap or erase a larger bend/reversal to avoid raster marks.
fn near_straight(segments:&[ClippedSegment])->Option<Tile>{
    let &(first,_)=segments.first()?;
    let &(_,last)=segments.last()?;
    let (dx,dy)=(last.0-first.0,last.1-first.1);
    let len2=dx*dx+dy*dy;
    if len2<=1e-12{return None;}
    let mut previous=first;
    let mut progress=0.0_f64;
    for &(a,b) in segments{
        if (a.0-previous.0).abs()>1e-7||(a.1-previous.1).abs()>1e-7{return None;}
        for p in [a,b]{
            let (x,y)=(p.0-first.0,p.1-first.1);
            let t=(x*dx+y*dy)/len2;
            if t<progress-1e-7||t>1.0+1e-7{return None;}
            // Squared perpendicular distance to the chord.
            let cross=x*dy-y*dx;
            if cross*cross>9.0*len2{return None;}
            progress=t;
        }
        previous=b;
    }
    Some(Tile::line(first,last))
}
fn bounded_tiles(points:&[(u32,u32)],size:PlotSize)->Vec<Tile>{
    let raster=rasterize(std::iter::once(points),(size.width(),size.height()),size.columns() as usize,size.rows() as usize);
    let mut tiles=Vec::with_capacity(raster.cells.len());
    for y in 0..size.rows(){for x in 0..size.columns(){
        let mask=raster.cells[(y*size.columns()+x) as usize];
        let mut line=None;
        let mut complex=false;
        tile_segments(points,size,x,y,|a,b|{
            let next=Tile::line(a,b);
            match line{
                None=>line=Some(next),
                Some(prior)=>match prior.merge(next){
                    Some(merged)=>line=Some(merged),
                    None=>complex=true,
                },
            }
        });
        let tile=if complex{
            // The common case still uses the original exact collinear merge.
            // Inspect clipped geometry only for a tile that would be a mask.
            let mut segments=Vec::new();
            tile_segments(points,size,x,y,|a,b|segments.push((a,b)));
            near_straight(&segments).unwrap_or(Tile::Mask(mask))
        }else{line.unwrap_or(Tile::Mask(mask))};
        tiles.push(tile);
    }}
    tiles
}
/// At most 581 different SVG bodies over any number of trend redraws.
/// This bounds our asset identities, not the host's shared registry usage.
pub fn bounded_svg_tiles(points:&[(u32,u32)],size:PlotSize)->Vec<String>{
    bounded_tiles(points,size).into_iter().map(Tile::svg).collect()
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn finite_svg_palette_is_canonical_and_bounded(){
        use std::collections::HashSet;
        let mut all=HashSet::new();
        for a in 0u8..25{for b in a..25{assert!(all.insert(Tile::Line(a,b).svg()));}}
        for bits in 0u8..=255{assert!(all.insert(Tile::Mask(bits).svg()));}
        assert_eq!(all.len(),581);
        assert_eq!(Tile::line((0.0,6.1),(24.0,12.1)),Tile::line((24.0,12.1),(0.0,6.1)));
        assert_eq!(Tile::line((0.0,6.1),(24.0,12.1)),Tile::line((0.0,6.2),(24.0,12.2)));
    }
    #[test]fn bounded_tiles_preserve_simple_lines_and_fall_back_for_complex_paths(){
        let size=PlotSize::Compact;
        let tiles=bounded_tiles(&[(0,12),(48,12)],size);
        assert_eq!(tiles.len(),12);assert_eq!(tiles[0],Tile::Line(10,14));assert_eq!(tiles[1],tiles[0]);
        assert_eq!(tiles[11],Tile::Mask(0));
        let complex=bounded_tiles(&[(0,0),(12,24),(24,0)],size);
        assert!(matches!(complex[0],Tile::Mask(n) if n!=0));
        assert!(bounded_tiles(&[],size).iter().all(|t|*t==Tile::Mask(0)));
        assert_eq!(bounded_svg_tiles(&[(0,0),(432,48)],PlotSize::Wide).len(),36);
    }
    #[test]fn small_connected_bends_remain_thin_without_bridging_or_erasing_large_bends(){
        let size=PlotSize::Compact;
        let points=[(0,8),(12,11),(24,8)];
        let tiles=bounded_tiles(&points,size);
        assert_eq!(tiles[0],Tile::line((0.0,8.0),(24.0,8.0)));
        assert_eq!(near_straight(&[((0.0,8.0),(10.0,8.0)),((14.0,8.0),(24.0,8.0))]),None);
        assert_eq!(near_straight(&[((0.0,0.0),(12.0,24.0)),((12.0,24.0),(24.0,0.0))]),None);
        assert_eq!(near_straight(&[((0.0,0.0),(0.0,12.0)),((0.0,12.0),(0.0,6.0))]),None);
        assert_eq!(near_straight(&[((0.0,0.0),(0.0,12.0)),((0.0,12.0),(0.0,24.0))]),Some(Tile::Line(0,20)));
    }
    #[test]fn complex_masks_use_only_thin_occupied_marks(){
        for bits in 0u8..=255{
            let svg=Tile::Mask(bits).svg();
            assert!(!svg.contains("<rect"));
            assert_eq!(svg.matches("<circle ").count(),bits.count_ones() as usize);
            assert_eq!(svg.matches("r=\"1\"").count(),bits.count_ones() as usize);
        }
        assert_eq!(Tile::Mask(0).svg(),"");
        assert_eq!(Tile::Mask(1).svg(),r#"<circle cx="6" cy="3" r="1" fill="currentColor"/>"#);
        assert_eq!(Tile::Mask(128).svg(),r#"<circle cx="18" cy="21" r="1" fill="currentColor"/>"#);
    }
    #[test]fn dense_flat_tiles_stay_thin_and_distinct_segments_do_not_merge(){
        let points=(0..=288).map(|x|(x,12)).collect::<Vec<_>>();
        let tiles=bounded_tiles(&points,PlotSize::Compact);
        assert!(tiles.iter().all(|t|*t==Tile::Line(10,14)));
        assert_eq!(Tile::Line(0,2).merge(Tile::Line(2,4)),Some(Tile::Line(0,4)));
        assert_eq!(Tile::Line(0,1).merge(Tile::Line(3,4)),None);
        assert_eq!(Tile::Line(0,2).merge(Tile::Line(2,7)),None);
    }
    #[test]fn braille_mapping_and_dimensions(){
        let mut r=Raster::new(1,1);
        for y in 0..4{for x in 0..2{r.dot(x,y);}}
        assert_eq!(r.finish(),"⣿");
        let s=render(&[],(100,100),usize::MAX,usize::MAX);
        assert_eq!(s.lines().count(),MAX_ROWS);
        assert!(s.lines().all(|l|l.chars().count()==MAX_COLUMNS));
    }
    #[test]fn separate_runs_and_singletons_do_not_bridge(){
        let runs=vec![vec![(0,0),(3,0)],vec![(8,0),(11,0)],vec![(15,0)]];
        let s=render(&runs,(15,3),8,1);
        assert_eq!(s,"⠉⠉⠀⠀⠉⠉⠀⠈");
    }
    #[test]fn vertical_equal_x_and_inclusive_edges(){
        let s=render(&[vec![(0,0),(0,3)],vec![(3,3)]],(3,3),2,1);
        assert_eq!(s,"⡇⢀");
        let s=render(&[vec![(0,0),(u32::MAX,u32::MAX)]],(u32::MAX,u32::MAX),3,2);
        assert_eq!(s.lines().count(),2);
        assert_ne!((s.chars().next().unwrap() as u32-0x2800)&1,0);
        assert_ne!((s.chars().last().unwrap() as u32-0x2800)&128,0);
    }
}
