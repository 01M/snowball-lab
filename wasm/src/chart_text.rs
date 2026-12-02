//! Bounded monochrome text charts; no images, SVG assets or external data.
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
/// Source coordinates are inclusive at both ends. Draw runs separately:
/// no line over unobserved segments, although sub-cell gaps may quantize away.
pub fn render(runs:&[Vec<(u32,u32)>],source:(u32,u32),columns:usize,rows:usize)->String{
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
    raster.finish()
}
#[cfg(test)]
mod tests{
    use super::*;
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
