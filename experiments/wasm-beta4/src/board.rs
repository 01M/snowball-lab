//! Passive public position totals, no player identifiers persisted.
pub const LIMIT:usize=256;
const WIDTH:usize=12;
const MAX_BYTES:usize=100_000;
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
fn valid_scores(s:&[u32;10])->bool{s.windows(2).all(|w|w[0]>=w[1])}
pub fn parse_personal(s:&str,scores:&[u32;10])->Option<Personal>{
    let s=clean(s);let (rank,hits)=s.trim().strip_prefix("Your rank:")?.trim().strip_prefix('#')?.split_once('(')?;
    let rank=num(rank)?;let hits=hits.trim().strip_suffix(')')?;
    let hits=num(hits.strip_suffix(" hits").or_else(||hits.strip_suffix(" hit"))?)?;
    if rank==0||(rank<=10&&scores[(rank-1) as usize]!=hits)||(rank>10&&hits>scores[9]){return None;}
    Some(Personal{rank,hits})
}
pub fn parse_scores(desc:&str)->Option<[u32;10]>{
    if desc.len()>8192{return None;}
    let s=clean(desc);let mut scores=[0;10];let mut count=0;
    for line in s.lines().map(str::trim).filter(|l|!l.is_empty()){
        if count==10{return None;}
        let (rank,tail)=if let Some(t)=line.strip_prefix('🥇'){(1,t)}
        else if let Some(t)=line.strip_prefix('🥈'){(2,t)}
        else if let Some(t)=line.strip_prefix('🥉'){(3,t)}
        else {let (r,t)=line.split_once('.')?;(num(r)?,t)};
        if rank!=count as u32+1{return None;}
        let (_,v)=tail.rsplit_once('·')?;
        let v=v.trim();let n=num(v.strip_suffix(" hits").or_else(||v.strip_suffix(" hit"))?)?;
        // Only accept the known mention-shaped row; do not retain its identifier.
        let who=tail.rsplit_once('·')?.0.trim().strip_prefix("<@")?.strip_suffix('>')?;
        let who=who.strip_prefix('!').unwrap_or(who);
        if who.parse::<u64>().ok().filter(|n|*n>0).is_none()||!who.bytes().all(|b|b.is_ascii_digit()){return None;}
        scores[count]=n;count+=1;
    }
    (count==10&&valid_scores(&scores)).then_some(scores)
}
fn checksum(ns:&[u64])->u64{let mut h=0xcbf29ce484222325_u64;for n in ns{for b in n.to_le_bytes(){h=(h^u64::from(b)).wrapping_mul(0x100000001b3);}}h}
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
        if self.rows.len()==LIMIT{self.rows.remove(0);}
        self.rows.push(s);Change::Added
    }
    pub fn encode(&self)->String{
        let mut v=vec![1,self.rows.len() as u64];
        for s in &self.rows{v.extend([s.id,s.time]);v.extend(s.scores.map(u64::from));}
        let h=checksum(&v);v.push(h);
        format!("[{}]",v.iter().map(u64::to_string).collect::<Vec<_>>().join(","))
    }
    pub fn decode(raw:&str)->Option<Self>{
        if raw.len()>MAX_BYTES{return None;}
        let s=raw.trim().strip_prefix('[')?.strip_suffix(']')?;
        let mut v=Vec::new();
        for token in s.split(','){
            if v.len()>=3+LIMIT*WIDTH{return None;}
            let t=token.trim();if t.is_empty()||!t.bytes().all(|b|b.is_ascii_digit()){return None;}v.push(t.parse::<u64>().ok()?);
        }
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
/// Fraction in each cell, in thousandths; never full unless truly full.
pub fn inventory_fill(value:u32,max:u32,slots:u32,i:u32)->u32{
    if max==0||slots==0||i>=slots{return 0;}
    let total=u64::from(value.min(max))*u64::from(slots.min(10))*1000;
    let base=u64::from(i)*u64::from(max)*1000;
    (total.saturating_sub(base)/u64::from(max)).min(1000) as u32
}
pub fn trend_range(rows:&[Snapshot],ranks:&[usize])->(i64,i64){
    let (mut lo,mut hi)=(0,0);
    if let Some(first)=rows.first(){for r in rows{for &i in ranks{let d=i64::from(r.scores[i])-i64::from(first.scores[i]);lo=lo.min(d);hi=hi.max(d);}}}
    if lo==hi{hi=1;}
    (lo,hi)
}
pub fn trend_points(values:[u32;3],lo:i64,hi:i64)->[u32;7]{
    let span=(hi-lo).max(1);
    let y=values.map(|v|{let d=(i64::from(v)-i64::from(values[0])).clamp(lo,hi);(21-((d-lo)*18+span/2)/span) as u32});
    let mut p=[0;7];
    for i in 0..=6{let j=(i/3).min(1);let k=(i-j*3) as u32;p[i]=(y[j]*(3-k)+y[j+1]*k+1)/3;}
    p
}
#[cfg(test)]
mod tests{
    use super::*;
    const RAW:&str="🥇 <@1> · **4395** hits\n🥈 <@2> · **2829** hits\n🥉 <@3> · **2670** hits\n**4.** <@4> · **2635** hits\n**5.** <@5> · **2055** hits\n**6.** <@6> · **1618** hits\n**7.** <@7> · **1611** hits\n**8.** <@8> · **1436** hits\n**9.** <@9> · **799** hits\n**10.** <@10> · **770** hits";
    fn snap(id:u64)->Snapshot{Snapshot{id,time:1796184404584,scores:parse_scores(RAW).unwrap()}}
    #[test]fn known_format(){let s=parse_scores(RAW).unwrap();assert_eq!(s,[4395,2829,2670,2635,2055,1618,1611,1436,799,770]);assert_eq!(parse_personal("Your rank: #63 (38 hits)",&s),Some(Personal{rank:63,hits:38}));}
    #[test]fn invalid_rows(){for s in [RAW.replace("**4.**","**5.**"),RAW.replace("**770**","**900**"),RAW.replace("<@10>","unknown"),RAW.replace(" · "," "),format!("{RAW}\nextra")]{assert!(parse_scores(&s).is_none());}assert!(parse_scores(RAW.lines().next().unwrap()).is_none());}
    #[test]fn invalid_personal(){let s=parse_scores(RAW).unwrap();for v in ["Your rank: #0 (1 hits)","Your rank: #1 (1 hits)","Your rank: #63 (800 hits)","unknown"]{assert!(parse_personal(v,&s).is_none());}}
    #[test]fn dedup_update_old(){let mut b=Board::default();assert_eq!(b.push(snap(1)),Change::Added);assert_eq!(b.push(snap(1)),Change::Duplicate);let mut s=snap(1);s.scores[0]+=1;s.time+=100;assert_eq!(b.push(s),Change::Replaced);assert_eq!(b.rows[0].time,snap(1).time);assert_eq!(b.push(snap(2)),Change::Added);assert_eq!(b.push(snap(1)),Change::Old);assert_eq!(b.rows.len(),2);}
    #[test]fn bounded_roundtrip(){let mut b=Board::default();for id in 1..=300{assert_eq!(b.push(snap(id)),Change::Added);}assert_eq!(b.rows.len(),256);assert_eq!(b.rows[0].id,45);assert_eq!(Board::decode(&b.encode()),Some(b));}
    #[test]fn bad_archive(){let mut b=Board::default();b.push(snap(1));assert!(Board::decode(&b.encode().replace(",4395,",",4396,")).is_none());assert!(Board::decode(&b.encode().replacen("[1,","[2,",1)).is_none());assert!(Board::decode(&" ".repeat(MAX_BYTES+1)).is_none());}
    #[test]fn time(){assert_eq!(utc(0),"1970-01-01 00:00:00 UTC");assert_eq!(utc(951782400000),"2000-02-29 00:00:00 UTC");assert_eq!(utc(1796184404584),"2026-12-02 04:06:44 UTC");}
    #[test]fn inventory(){assert_eq!(inventory_fill(19,20,10,9),500);assert_eq!(inventory_fill(20,20,10,9),1000);assert_eq!(inventory_fill(0,20,10,0),0);assert_eq!(inventory_fill(1,8,8,0),1000);assert_eq!(inventory_fill(1,8,8,1),0);}
    #[test]fn trend_negative(){let p=trend_points([100,110,90],-10,10);assert!(p[3]<p[0]&&p[6]>p[0]);assert_eq!(trend_points([100,100,100],0,1),[21;7]);}
    #[test]fn trend_common_scale(){let mut a=snap(1);let mut b=snap(2);a.scores[0]=4500;b.scores[0]=4400;b.scores[2]+=50;assert_eq!(trend_range(&[a,b],&[0,2]),(-100,50));}
}
