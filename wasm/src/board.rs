//! Public position totals; no player identifiers persisted.
pub const LIMIT:usize=2048;
const WIDTH:usize=12;
const MAX_BYTES:usize=400_000;
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Snapshot{pub id:u64,pub time:u64,pub scores:[u32;10]}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Personal{pub rank:u32,pub hits:u32}
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct Board{pub rows:Vec<Snapshot>}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Change{Added,Replaced,Duplicate,Old,Invalid}
fn num(s:&str)->Option<u32>{let s=s.trim();if s.is_empty()||!s.bytes().all(|b|b.is_ascii_digit()){return None;}s.parse().ok()}
fn clean(s:&str)->String{s.replace("**","").replace(['\u{fe0e}','\u{fe0f}'],"")}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Metric{Hits,Coins,Pelted}
impl Metric{
    pub const ALL:[Self;3]=[Self::Hits,Self::Coins,Self::Pelted];
    pub fn index(self)->usize{match self{Self::Hits=>0,Self::Coins=>1,Self::Pelted=>2}}
    pub fn label(self)->&'static str{match self{Self::Hits=>"Hits",Self::Coins=>"Coins",Self::Pelted=>"Pelted"}}
    pub fn title(self)->&'static str{match self{Self::Hits=>"Top Snipers",Self::Coins=>"Richest Snowballers",Self::Pelted=>"Most Pelted"}}
    pub fn unit(self)->&'static str{match self{Self::Hits=>"hits",Self::Coins=>"coins",Self::Pelted=>"times hit"}}
    pub fn key(self)->&'static str{match self{Self::Hits=>"snowball-board-hits-v2",Self::Coins=>"snowball-board-coins-v2",Self::Pelted=>"snowball-board-pelted-v2"}}
    pub fn from_title(title:&str)->Option<Self>{
        let s=clean(title);let s=s.trim();
        Self::ALL.into_iter().find(|m|s==m.title()||match m{
            Self::Hits=>s.strip_prefix('🎯').is_some_and(|t|t.trim()==m.title()),
            Self::Coins=>s.strip_prefix('🪙').is_some_and(|t|t.trim()==m.title()),
            Self::Pelted=>s.strip_prefix('☃').is_some_and(|t|t.trim()==m.title()),
        })
    }
    fn value(self,s:&str)->Option<u32>{
        let suffix=match self{Self::Hits=>[" hits"," hit"],Self::Coins=>[" coins"," coin"],Self::Pelted=>[" times hit"," time hit"]};
        num(s.strip_suffix(suffix[0]).or_else(||s.strip_suffix(suffix[1]))?)
    }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Window{M15,H1,H6,H24,All}
impl Window{
    pub const ALL:[Self;5]=[Self::M15,Self::H1,Self::H6,Self::H24,Self::All];
    pub fn label(self)->&'static str{match self{Self::M15=>"15m",Self::H1=>"1h",Self::H6=>"6h",Self::H24=>"24h",Self::All=>"All"}}
    pub fn millis(self)->Option<u64>{match self{Self::M15=>Some(900_000),Self::H1=>Some(3_600_000),Self::H6=>Some(21_600_000),Self::H24=>Some(86_400_000),Self::All=>None}}
}
// Legacy Personal.hits is a numeric score; new categories use separate archives.
fn valid_scores(s:&[u32;10])->bool{s.windows(2).all(|w|w[0]>=w[1])}
#[cfg(test)]
fn parse_personal(s:&str,scores:&[u32;10])->Option<Personal>{parse_personal_for(Metric::Hits,s,scores)}
fn parse_personal_for(metric:Metric,s:&str,scores:&[u32;10])->Option<Personal>{
    let s=clean(s);let (rank,hits)=s.trim().strip_prefix("Your rank:")?.trim().strip_prefix('#')?.split_once('(')?;
    let rank=num(rank)?;let hits=hits.trim().strip_suffix(')')?;
    let hits=metric.value(hits)?;
    if rank==0||(rank<=10&&scores[(rank-1) as usize]!=hits)||(rank>10&&hits>scores[9]){return None;}
    Some(Personal{rank,hits})
}
/// Player identifiers are transient parser evidence, never persisted or logged.
pub struct ParsedBoard{pub scores:[u32;10],players:[u64;10]}
impl ParsedBoard{
    pub fn personal(&self,metric:Metric,footer:&str,me:u64)->Option<Personal>{
        if me==0{return None;}
        let p=parse_personal_for(metric,footer,&self.scores)?;
        let position=self.players.iter().position(|&id|id==me);
        if p.rank<=10{
            if position!=Some((p.rank-1) as usize){return None;}
        }else if position.is_some(){return None;}
        Some(p)
    }
}
#[cfg(test)]
fn parse_scores(desc:&str)->Option<[u32;10]>{parse_scores_for(Metric::Hits,desc)}
#[cfg(test)]
fn parse_scores_for(metric:Metric,desc:&str)->Option<[u32;10]>{Some(parse_board(metric,desc)?.scores)}
pub fn parse_board(metric:Metric,desc:&str)->Option<ParsedBoard>{
    if desc.len()>8192{return None;}
    let s=clean(desc);let mut scores=[0;10];let mut players=[0;10];let mut count=0;
    for line in s.lines().map(str::trim).filter(|l|!l.is_empty()){
        if count==10{return None;}
        let (rank,tail)=if let Some(t)=line.strip_prefix('🥇'){(1,t)}
        else if let Some(t)=line.strip_prefix('🥈'){(2,t)}
        else if let Some(t)=line.strip_prefix('🥉'){(3,t)}
        else {let (r,t)=line.split_once('.')?;(num(r)?,t)};
        if rank!=count as u32+1{return None;}
        let (_,v)=tail.rsplit_once('·')?;
        let v=v.trim();let n=metric.value(v)?;
        // Only accept the known mention-shaped row; do not retain its identifier.
        let who=tail.rsplit_once('·')?.0.trim().strip_prefix("<@")?.strip_suffix('>')?;
        let who=who.strip_prefix('!').unwrap_or(who);
        if !who.bytes().all(|b|b.is_ascii_digit()){return None;}
        let player=who.parse::<u64>().ok().filter(|n|*n>0)?;
        if players[..count].contains(&player){return None;}
        players[count]=player;scores[count]=n;count+=1;
    }
    (count==10&&valid_scores(&scores)).then_some(ParsedBoard{scores,players})
}
use crate::storage_codec::{checksum,encode_numbers,decode_numbers};
impl Board{
    pub fn push(&mut self,mut s:Snapshot)->Change{
        if s.id==0||s.time==0||!valid_scores(&s.scores){return Change::Invalid;}
        if let Some(last)=self.rows.last_mut(){
            if s.id<last.id{return Change::Old;}
            if s.id==last.id{
                if s.scores==last.scores{return Change::Duplicate;}
                s.time=last.time;*last=s;return Change::Replaced;
            }
        }
        if self.rows.len()==LIMIT{
            // Preserve the first and latest observations; thin the densest interior area.
            // No synthetic samples, and no loss due merely to a burst of recent requests.
            let i=(1..self.rows.len()-1).min_by_key(|&i|
                self.rows[i+1].time.saturating_sub(self.rows[i-1].time)).unwrap_or(1);
            self.rows.remove(i);
        }
        self.rows.push(s);Change::Added
    }
    pub fn encode(&self)->String{
        let mut v=Vec::with_capacity(2+self.rows.len()*WIDTH);
        v.extend([1,self.rows.len() as u64]);
        for s in &self.rows{v.extend([s.id,s.time]);v.extend(s.scores.map(u64::from));}
        encode_numbers(&v)
    }
    pub fn decode(raw:&str)->Option<Self>{
        if raw.len()>MAX_BYTES{return None;}
        let mut v=decode_numbers(raw,3+LIMIT*WIDTH)?;
        let h=v.pop()?;if v.len()<2||v[0]!=1||checksum(&v)!=h{return None;}
        let count=usize::try_from(v[1]).ok()?;
        if count>LIMIT||v.len()!=2+count*WIDTH{return None;}
        let mut b=Self::default();
        for row in v[2..].chunks_exact(WIDTH){
            let mut scores=[0;10];
            for (i,n) in row[2..].iter().enumerate(){scores[i]=u32::try_from(*n).ok()?;}
            if b.push(Snapshot{id:row[0],time:row[1],scores})!=Change::Added{return None;}
        }
        Some(b)
    }
}
/// UTC, without external timezone data. Bounded Gregorian conversion.
pub fn utc(ms:u64)->String{
    let seconds=ms/1000;let mut days=seconds/86400;
    if days>2_932_896{return format!("{ms} ms UTC");}
    fn leap(y:u64)->bool{y%4==0&&(y%100!=0||y%400==0)}
    let mut year=1970;
    loop{let n=if leap(year){366}else{365};if days<n{break;}days-=n;year+=1;}
    let months=[31,if leap(year){29}else{28},31,30,31,30,31,31,30,31,30,31];
    let mut month=1;for n in months{if days<n{break;}days-=n;month+=1;}
    format!("{year:04}-{month:02}-{:02} {:02}:{:02}:{:02} UTC",days+1,(seconds/3600)%24,(seconds/60)%60,seconds%60)
}
/// A UTC table heading already identifies the zone. Preserve the explicit
/// units on the out-of-range timestamp fallback.
pub fn utc_cell(ms:u64)->String{
    let value=utc(ms);
    if value.ends_with(" ms UTC"){value}else{value.trim_end_matches(" UTC").to_owned()}
}
/// Format only for presentation. The caller supplies the device offset at
/// this particular receipt, not today's offset. Invalid/unknown offsets
/// and unrepresentable dates fall back to explicitly labeled UTC.
pub fn local_receipt(ms:u64,offset:Option<i32>)->String{
    let Some(offset)=offset.filter(|s|s.unsigned_abs()<86400)else{return utc(ms);};
    let Some(local)=ms.checked_add_signed(i64::from(offset)*1000)else{return utc(ms);};
    let stamp=utc(local);
    if stamp.ends_with(" ms UTC"){return utc(ms);}
    let n=offset.unsigned_abs();
    let sign=if offset<0{'-'}else{'+'};
    let zone=if n%60==0{format!("{sign}{:02}:{:02}",n/3600,(n/60)%60)}
        else{format!("{sign}{:02}:{:02}:{:02}",n/3600,(n/60)%60,n%60)};
    format!("{} UTC{zone}",stamp.trim_end_matches(" UTC"))
}
/// Fraction in each cell, in thousandths; never full unless truly full.
pub fn inventory_fill(value:u32,max:u32,slots:u32,i:u32)->u32{
    if max==0||slots==0||i>=slots{return 0;}
    let total=u64::from(value.min(max))*u64::from(slots.min(10))*1000;
    let base=u64::from(i)*u64::from(max)*1000;
    (total.saturating_sub(base)/u64::from(max)).min(1000) as u32
}
/// Classify the actual distinct receipt span, not the requested filter.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Coverage{All,Exact,Partial,OlderBaseline}
pub fn coverage(window:Window,span:u64)->Coverage{
    match window.millis(){
        None=>Coverage::All,
        Some(ms) if span<ms=>Coverage::Partial,
        Some(ms) if span>ms=>Coverage::OlderBaseline,
        Some(_)=>Coverage::Exact,
    }
}
/// Use actual receipt times. Ignore earlier segments after a backward clock jump.
pub fn window_rows(rows:&[Snapshot],window:Window)->&[Snapshot]{
    let Some(last)=rows.last() else{return rows;};
    let start=rows.windows(2).rposition(|w|w[1].time<w[0].time).map_or(0,|i|i+1);
    let rows=&rows[start..];
    let Some(ms)=window.millis() else{return rows;};
    let cutoff=last.time.saturating_sub(ms);
    // Last observed baseline at or before cutoff, or earliest available observation.
    let first=rows.iter().rposition(|s|s.time<=cutoff).unwrap_or(0);
    &rows[first..]
}
pub fn span_text(ms:u64)->String{
    let sec=ms/1000;
    if sec>=3600{format!("{}h {}m",sec/3600,(sec%3600)/60)}
    else if sec>=60{format!("{}m {}s",sec/60,sec%60)}
    else{format!("{sec}s")}
}
pub fn trend_range(rows:&[Snapshot],ranks:&[usize])->(i64,i64){
    let (mut lo,mut hi)=(0,0);
    if let Some(first)=rows.first(){for r in rows{for &i in ranks{let d=i64::from(r.scores[i])-i64::from(first.scores[i]);lo=lo.min(d);hi=hi.max(d);}}}
    if lo==hi{hi=1;}
    (lo,hi)
}
/// Sunbird's desktop SVG icons are fixed at 20px. Each tile has a 24-unit
/// local viewbox; the wide layout uses two tile rows without changing scales.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum PlotSize{Compact,Wide}
impl PlotSize{
    pub fn columns(self)->u32{match self{Self::Compact=>12,Self::Wide=>18}}
    pub fn rows(self)->u32{match self{Self::Compact=>1,Self::Wide=>2}}
    pub fn width(self)->u32{self.columns()*24}
    pub fn height(self)->u32{self.rows()*24}
    #[cfg(test)]
    pub fn toggled(self)->Self{match self{Self::Compact=>Self::Wide,Self::Wide=>Self::Compact}}
    pub fn y(self,value:u64,span:u64)->u32{
        if span==0{return self.height()/2;}
        let usable=self.height()-6;
        self.height()-3-((u128::from(value.min(span))*u128::from(usable)+u128::from(span/2))/u128::from(span)) as u32
    }
}
/// Real elapsed time along X. Pixel-level thinning bounds SVG size.
pub fn trend_coords(rows:&[Snapshot],rank:usize,lo:i64,hi:i64,size:PlotSize)->Vec<(u32,u32)>{
    let (Some(first),Some(last))=(rows.first(),rows.last()) else{return vec![];};
    let duration=last.time.saturating_sub(first.time);
    if duration==0{return vec![];}
    let span=(hi-lo).max(1) as u64;
    let mut points:Vec<(u32,u32)>=Vec::new();
    for r in rows{
        let x=((u128::from(r.time.saturating_sub(first.time))*u128::from(size.width()))/u128::from(duration)).min(u128::from(size.width())) as u32;
        let d=(i64::from(r.scores[rank])-i64::from(first.scores[rank])).clamp(lo,hi);
        let y=size.y((d-lo) as u64,span);
        if points.last().is_some_and(|p|p.0==x) && x!=0{
            *points.last_mut().unwrap()=(x,y);
        }else if points.last().is_none_or(|p|p.0!=x){points.push((x,y));}
    }
    points
}
/// Clip each segment against both tile axes. Adjacent tiles share exactly
/// the same boundary intersection. Equal-X transitions (same receipt time
/// or quantization) remain vertical lines. No cross-run interpolation.
pub(crate) fn tile_segments(points:&[(u32,u32)],size:PlotSize,col:u32,row:u32,mut emit:impl FnMut((f64,f64),(f64,f64))){
    if col>=size.columns()||row>=size.rows(){return;}
    let left_i=col*24;let top_i=row*24;
    let left=f64::from(left_i);let top=f64::from(top_i);
    for w in points.windows(2){
        let ((x0,y0),(x1,y1))=(w[0],w[1]);
        if x1<x0||(x0==x1&&y0==y1){continue;}
        // Strict outside rejection: keep seam-touching and vertical segments
        // for the original floating-point clipper. Identical SVG geometry.
        if x1<left_i||x0>left_i+24||y0.max(y1)<top_i||y0.min(y1)>top_i+24{continue;}
        let x=f64::from(x0);let y=f64::from(y0);
        let dx=f64::from(x1)-x;let dy=f64::from(y1)-y;
        let (mut t0,mut t1)=(0.0_f64,1.0_f64);
        let mut inside=true;
        for (p,d,min) in [(x,dx,left),(y,dy,top)]{
            let max=min+24.0;
            if d==0.0{
                if p<min||p>max{inside=false;break;}
            }else{
                let a=(min-p)/d;let b=(max-p)/d;
                t0=t0.max(a.min(b));t1=t1.min(a.max(b));
                if t0>=t1{inside=false;break;}
            }
        }
        if !inside||t0>=t1{continue;}
        let local=|t:f64|((x+dx*t-left).clamp(0.0,24.0),(y+dy*t-top).clamp(0.0,24.0));
        emit(local(t0),local(t1));
    }
}
/// Exact historical renderer retained for regression tests and the paired
/// synthetic benchmark. The live leaderboard uses a finite SVG palette.
#[allow(dead_code)]
pub fn tile_path(points:&[(u32,u32)],size:PlotSize,col:u32,row:u32)->String{
    use std::fmt::Write as _;
    let mut path=String::new();
    tile_segments(points,size,col,row,|(ax,ay),(bx,by)|{
        let _=write!(path,"M{ax:.2} {ay:.2} L{bx:.2} {by:.2} ");
    });
    path
}
#[cfg(test)]
mod tests{
    use super::*;
    const RAW:&str="🥇 <@1> · **4395** hits\n🥈 <@2> · **2829** hits\n🥉 <@3> · **2670** hits\n**4.** <@4> · **2635** hits\n**5.** <@5> · **2055** hits\n**6.** <@6> · **1618** hits\n**7.** <@7> · **1611** hits\n**8.** <@8> · **1436** hits\n**9.** <@9> · **799** hits\n**10.** <@10> · **770** hits";
    fn snap(id:u64)->Snapshot{Snapshot{id,time:1796184404584,scores:parse_scores(RAW).unwrap()}}
    #[test]fn coverage_compares_actual_span_without_rounding(){
        assert_eq!(coverage(Window::H1,3_600_000),Coverage::Exact);
        assert_eq!(coverage(Window::H1,3_599_999),Coverage::Partial);
        assert_eq!(coverage(Window::H1,3_600_001),Coverage::OlderBaseline);
        assert_eq!(coverage(Window::H1,116_880_000),Coverage::OlderBaseline);
        assert_eq!(coverage(Window::All,116_880_000),Coverage::All);
        for window in Window::ALL{
            if let Some(ms)=window.millis(){
                assert_eq!(coverage(window,ms),Coverage::Exact);
                assert_eq!(coverage(window,ms-1),Coverage::Partial);
                assert_eq!(coverage(window,ms+1),Coverage::OlderBaseline);
            }
        }
    }
    #[test]fn known_format(){let s=parse_scores(RAW).unwrap();assert_eq!(s,[4395,2829,2670,2635,2055,1618,1611,1436,799,770]);assert_eq!(parse_personal("Your rank: #63 (38 hits)",&s),Some(Personal{rank:63,hits:38}));}
    #[test]fn invalid_rows(){for s in [RAW.replace("**4.**","**5.**"),RAW.replace("**770**","**900**"),RAW.replace("<@10>","unknown"),RAW.replace(" · "," "),format!("{RAW}\nextra")]{assert!(parse_scores(&s).is_none());}assert!(parse_scores(RAW.lines().next().unwrap()).is_none());}
    #[test]fn duplicate_player_rejected_in_all_categories(){
        for metric in Metric::ALL{
            let raw=RAW.replace(" hits",&format!(" {}",metric.unit()));
            assert!(parse_board(metric,&raw).is_some());
            assert!(parse_board(metric,&raw.replace("<@10>","<@!1>")).is_none());
        }
    }
    #[test]fn personal_rank_must_match_exact_player_even_with_ties(){
        let raw=RAW.replace("2829","4395");
        let p=parse_board(Metric::Hits,&raw).unwrap();
        assert_eq!(p.personal(Metric::Hits,"Your rank: #2 (4395 hits)",2),Some(Personal{rank:2,hits:4395}));
        assert!(p.personal(Metric::Hits,"Your rank: #2 (4395 hits)",1).is_none());
        assert!(p.personal(Metric::Hits,"Your rank: #2 (4395 hits)",99).is_none());
        assert!(p.personal(Metric::Hits,"Your rank: #2 (4395 hits)",0).is_none());
    }
    #[test]fn outside_top_ten_requires_absent_player(){
        for metric in Metric::ALL{
            let raw=RAW.replace(" hits",&format!(" {}",metric.unit()));
            let p=parse_board(metric,&raw).unwrap();
            let footer=format!("Your rank: #63 (38 {})",metric.unit());
            assert!(p.personal(metric,&footer,99).is_some());
            assert!(p.personal(metric,&footer,1).is_none());
            assert!(p.personal(metric,&format!("Your rank: #63 (800 {})",metric.unit()),99).is_none());
        }
    }
    #[test]fn invalid_personal(){let s=parse_scores(RAW).unwrap();for v in ["Your rank: #0 (1 hits)","Your rank: #1 (1 hits)","Your rank: #63 (800 hits)","unknown"]{assert!(parse_personal(v,&s).is_none());}}
    #[test]fn dedup_update_old(){let mut b=Board::default();assert_eq!(b.push(snap(1)),Change::Added);assert_eq!(b.push(snap(1)),Change::Duplicate);let mut s=snap(1);s.scores[0]+=1;s.time+=100;assert_eq!(b.push(s),Change::Replaced);assert_eq!(b.rows[0].time,snap(1).time);assert_eq!(b.push(snap(2)),Change::Added);assert_eq!(b.push(snap(1)),Change::Old);assert_eq!(b.rows.len(),2);}
    #[test]fn bounded_roundtrip(){let mut b=Board::default();for id in 1..=(LIMIT as u64+44){assert_eq!(b.push(snap(id)),Change::Added);}assert_eq!(b.rows.len(),LIMIT);assert_eq!(b.rows[0].id,1);assert_eq!(b.rows.last().unwrap().id,LIMIT as u64+44);assert_eq!(Board::decode(&b.encode()),Some(b));}
    #[test]fn maximum_board_encoding_stays_within_decoder_limit(){
        let mut b=Board::default();
        for i in 0..LIMIT as u64{
            assert_eq!(b.push(Snapshot{id:u64::MAX-LIMIT as u64+i,time:u64::MAX-i,scores:[u32::MAX;10]}),Change::Added);
        }
        let raw=b.encode();assert!(raw.len()<=MAX_BYTES);
        assert_eq!(Board::decode(&raw),Some(b));
    }
    #[test]fn shared_board_snapshot_is_stable_across_mutation(){
        use std::rc::Rc;
        let mut b=Rc::new(Board::default());Rc::make_mut(&mut b).push(snap(1));
        let render=Rc::clone(&b);assert!(Rc::ptr_eq(&render,&b));
        assert_eq!(Rc::make_mut(&mut b).push(snap(2)),Change::Added);
        assert_eq!(render.rows.len(),1);assert_eq!(b.rows.len(),2);
    }
    #[test]fn bad_archive(){let mut b=Board::default();b.push(snap(1));assert!(Board::decode(&b.encode().replace(",4395,",",4396,")).is_none());assert!(Board::decode(&b.encode().replacen("[1,","[2,",1)).is_none());assert!(Board::decode(&" ".repeat(MAX_BYTES+1)).is_none());}
    #[test]fn local_receipts_are_explicit_and_never_change_raw_time(){
        let ms=1796184404584;
        assert_eq!(utc_cell(ms),"2026-12-02 04:06:44");
        assert_eq!(local_receipt(ms,Some(3600)),"2026-12-02 05:06:44 UTC+01:00");
        assert_eq!(local_receipt(ms,Some(7200)),"2026-12-02 06:06:44 UTC+02:00");
        assert_eq!(local_receipt(ms,Some(-18000)),"2026-12-01 23:06:44 UTC-05:00");
        assert_eq!(local_receipt(86_400_000,Some(19800)),"1970-01-02 05:30:00 UTC+05:30");
        assert_eq!(local_receipt(86_400_000,Some(61)),"1970-01-02 00:01:01 UTC+00:01:01");
        assert_eq!(local_receipt(ms,None),utc(ms));
        assert_eq!(local_receipt(ms,Some(i32::MIN)),utc(ms));
        assert_eq!(local_receipt(0,Some(-3600)),utc(0));
        assert_eq!(local_receipt(u64::MAX,Some(3600)),utc(u64::MAX));
        assert_eq!(utc_cell(u64::MAX),utc(u64::MAX));
    }
    #[test]fn time(){assert_eq!(utc(0),"1970-01-01 00:00:00 UTC");assert_eq!(utc(951782400000),"2000-02-29 00:00:00 UTC");assert_eq!(utc(1796184404584),"2026-12-02 04:06:44 UTC");}
    #[test]fn inventory(){assert_eq!(inventory_fill(19,20,10,9),500);assert_eq!(inventory_fill(20,20,10,9),1000);assert_eq!(inventory_fill(0,20,10,0),0);assert_eq!(inventory_fill(1,8,8,0),1000);assert_eq!(inventory_fill(1,8,8,1),0);}
    #[test]fn trend_negative(){
        let mut a=snap(1);let mut b=snap(2);let mut c=snap(3);
        a.time=100;b.time=200;c.time=500;a.scores[0]=100;b.scores[0]=110;c.scores[0]=90;
        let p=trend_coords(&[a,b,c],0,-10,10,PlotSize::Compact);
        assert_eq!(p.iter().map(|p|p.0).collect::<Vec<_>>(),vec![0,72,288]);
        assert!(p[1].1<p[0].1&&p[2].1>p[0].1);
        assert!(!tile_path(&p,PlotSize::Compact,0,0).is_empty());assert!(!tile_path(&p,PlotSize::Compact,11,0).is_empty());
    }
    #[test]fn widened_trend_dense_and_flat(){
        let mut rows=Vec::new();
        for i in 0..=1000u64{let mut s=snap(i+1);s.time=i+1;s.scores[0]=100;rows.push(s);}
        for size in [PlotSize::Compact,PlotSize::Wide]{
            let p=trend_coords(&rows,0,0,1,size);
            assert_eq!(p.len(),(size.width()+1) as usize);
            assert_eq!(p.first(),Some(&(0,size.height()-3)));assert_eq!(p.last(),Some(&(size.width(),size.height()-3)));
            for i in 0..size.columns(){assert!(!tile_path(&p,size,i,size.rows()-1).is_empty());}
            assert!(tile_path(&p,size,size.columns(),0).is_empty());
        }
    }
    #[test]fn tile_clipping_matches_horizontal_and_vertical_seams(){
        let size=PlotSize::Wide;let p=[(0,3),(48,45)];
        assert_eq!(tile_path(&p,size,0,0),"M0.00 3.00 L24.00 24.00 ");
        assert_eq!(tile_path(&p,size,1,1),"M0.00 0.00 L24.00 21.00 ");
        assert!(tile_path(&p,size,1,0).is_empty());
        assert!(tile_path(&p,size,0,1).is_empty());
        assert!(tile_path(&p,size,0,2).is_empty());
    }
    #[test]fn tile_fast_rejection_keeps_boundary_lines_and_crossings(){
        let size=PlotSize::Wide;
        assert_eq!(tile_path(&[(0,24),(48,24)],size,1,0),"M0.00 24.00 L24.00 24.00 ");
        assert_eq!(tile_path(&[(0,24),(48,24)],size,1,1),"M0.00 0.00 L24.00 0.00 ");
        assert_eq!(tile_path(&[(24,3),(24,45)],size,1,0),"M0.00 3.00 L0.00 24.00 ");
        assert!(tile_path(&[(0,3),(23,3)],size,1,0).is_empty());
        assert!(tile_path(&[(0,25),(48,25)],size,1,0).is_empty());
        assert_eq!(tile_path(&[(0,0),(48,48)],size,1,1),"M0.00 0.00 L24.00 24.00 ");
    }
    #[test]fn vertical_transitions_are_clipped_not_dropped(){
        let size=PlotSize::Wide;let p=[(12,45),(12,3)];
        assert_eq!(tile_path(&p,size,0,1),"M12.00 21.00 L12.00 0.00 ");
        assert_eq!(tile_path(&p,size,0,0),"M12.00 24.00 L12.00 3.00 ");
        assert!(tile_path(&p,size,1,0).is_empty());
    }
    #[test]fn wide_and_compact_preserve_time_and_shared_scale(){
        let mut a=snap(1);let mut b=snap(2);let mut c=snap(3);
        a.time=100;b.time=200;c.time=500;
        a.scores[0]=100;b.scores[0]=110;c.scores[0]=90;
        for size in [PlotSize::Compact,PlotSize::Wide]{
            assert_eq!(size.toggled().toggled(),size);
            let p=trend_coords(&[a.clone(),b.clone(),c.clone()],0,-10,10,size);
            assert_eq!(p,vec![(0,size.height()/2),(size.width()/4,3),(size.width(),size.height()-3)]);
            assert_eq!(size.y(0,0),size.height()/2);
        }
    }
    #[test]fn presentation_labels_and_windows(){
        for (i,m) in Metric::ALL.into_iter().enumerate(){
            assert_eq!(m.index(),i);assert!(!m.label().is_empty());assert!(!m.unit().is_empty());assert!(m.key().starts_with("snowball-board-"));
        }
        assert_eq!(Window::ALL.map(Window::label),["15m","1h","6h","24h","All"]);
        assert_eq!(Window::ALL.map(Window::millis),[Some(900_000),Some(3_600_000),Some(21_600_000),Some(86_400_000),None]);
        assert_eq!(span_text(3_888_000),"1h 4m");
    }
    #[test]fn categories_and_units(){
        let coins=RAW.replace(" hits"," coins");
        let pelted=RAW.replace(" hits"," times hit");
        assert_eq!(Metric::from_title("🪙 Richest Snowballers"),Some(Metric::Coins));
        assert_eq!(Metric::from_title("☃️ Most Pelted"),Some(Metric::Pelted));
        assert_eq!(Metric::from_title("🎯 Top Snipers"),Some(Metric::Hits));
        assert_eq!(Metric::from_title("Unknown Top Snipers"),None);
        assert!(parse_scores_for(Metric::Hits,&coins).is_none());
        let c=parse_scores_for(Metric::Coins,&coins).unwrap();
        let p=parse_scores_for(Metric::Pelted,&pelted).unwrap();
        assert_eq!(c,p);
        assert_eq!(parse_personal_for(Metric::Coins,"Your rank: #29 (351 coins)",&c),Some(Personal{rank:29,hits:351}));
        assert_eq!(parse_personal_for(Metric::Pelted,"Your rank: #1316 (2 times hit)",&p),Some(Personal{rank:1316,hits:2}));
        assert!(parse_personal_for(Metric::Hits,"Your rank: #29 (351 coins)",&c).is_none());
    }
    #[test]fn windows_ignore_dense_recent_burst(){
        let mut rows:Vec<_>=(0..100).map(|i|{let mut s=snap(i+1);s.time=1_000+60_000*i;s}).collect();
        let last=rows.last().unwrap().time;
        for i in 1..=40{let mut s=snap(100+i);s.time=last+i*100;rows.push(s);}
        let w=window_rows(&rows,Window::H1);
        assert!(w.last().unwrap().time-w[0].time>=3_600_000);
        assert!(w.last().unwrap().time-w[0].time<3_660_000);
        assert_eq!(window_rows(&rows,Window::H24).len(),rows.len());
        assert_eq!(window_rows(&rows,Window::All).len(),rows.len());
    }
    #[test]fn backward_clock_starts_new_segment(){
        let mut a=snap(1);let mut b=snap(2);let mut c=snap(3);
        a.time=500;b.time=100;c.time=200;
        let rows=[a,b,c];assert_eq!(window_rows(&rows,Window::All),&rows[1..]);
        assert!(trend_coords(&rows[1..2],0,0,1,PlotSize::Wide).is_empty());
    }
    #[test]fn retention_keeps_old_baseline(){
        let mut b=Board::default();for id in 1..=LIMIT as u64+100{
            let mut s=snap(id);s.time=if id<100{1+id*600_000}else{60_000_000+id};b.push(s);
        }
        assert_eq!(b.rows.len(),LIMIT);assert_eq!(b.rows[0].id,1);
        assert!(b.rows.iter().any(|s|s.id==50));assert_eq!(Board::decode(&b.encode()),Some(b));
    }
    #[test]fn trend_common_scale(){let mut a=snap(1);let mut b=snap(2);a.scores[0]=4500;b.scores[0]=4400;b.scores[2]+=50;assert_eq!(trend_range(&[a,b],&[0,2]),(-100,50));}
}
