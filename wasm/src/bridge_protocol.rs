//! Shared local diagnostic wire format; no host or Windows dependencies.
pub const ADDRESS:&str="127.0.0.1:48761";
pub const PATH:&str="/v3/snapshot";
pub const ENDPOINT:&str="http://127.0.0.1:48761/v3/snapshot";
pub const MAX_BODY:usize=256;

pub fn valid_key(key:&str)->bool{
    key.len()==32&&key.bytes().all(|b|b.is_ascii_hexdigit())
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Kind{Start,Snapshot,Event,End}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Status{Observed,Missing,Stale}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Command{None,Stats,Collect,Throw,Upgrade}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ResultCode{None,Stats,Collected,Hit,Miss,Purchase,Cooldown,Empty,SelfTarget,Duplicate,Rejected,Unverified,Shop}
macro_rules! wire_enum{
    ($ty:ident {$($variant:ident=>$s:literal),+ $(,)?})=>{
        impl $ty{
            pub fn wire(self)->&'static str{match self{$(Self::$variant=>$s),+}}
            fn parse(s:&str)->Option<Self>{match s{$($s=>Some(Self::$variant)),+,_=>None}}
        }
    }
}
wire_enum!(Kind{Start=>"start",Snapshot=>"snapshot",Event=>"event",End=>"end"});
wire_enum!(Status{Observed=>"observed",Missing=>"missing",Stale=>"stale"});
wire_enum!(Command{None=>"none",Stats=>"stats",Collect=>"collect",Throw=>"throw",Upgrade=>"upgrade"});
wire_enum!(ResultCode{None=>"none",Stats=>"stats",Collected=>"collected",Hit=>"hit",Miss=>"miss",Purchase=>"purchase",Cooldown=>"cooldown",Empty=>"empty",SelfTarget=>"self_target",Duplicate=>"duplicate",Rejected=>"rejected",Unverified=>"unverified",Shop=>"shop"});
impl Command{
    pub fn from_name(name:&str)->Self{Self::parse(name).unwrap_or(Self::None)}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Snapshot{
    pub status:Status,
    pub inventory:Option<(u32,u32,u32)>,
    pub counters:[u32;4],
    /// Collect cooldown from /stats, and estimated full shovel batch.
    pub timing:Option<(u32,u32)>,
}
impl Snapshot{
    pub fn new(stale:bool,state:Option<(u32,u32,u32)>,counters:[u32;4])->Self{
        let (status,inventory)=match (stale,state){
            (true,_) => (Status::Stale,None),
            (false,Some((b,c,m))) if c>0&&b<=c => (Status::Observed,Some((b,c,m))),
            (false,Some(_)) => (Status::Stale,None),
            (false,None) => (Status::Missing,None),
        };
        Self{status,inventory,counters,timing:None}
    }
    pub fn with_timing(mut self,cooldown:u32,batch:u32)->Self{
        if self.status==Status::Observed&&(1..=600).contains(&cooldown)&&(1..=100).contains(&batch){
            self.timing=Some((cooldown,batch));
        }
        self
    }
    pub const EMPTY:Self=Self{status:Status::Missing,inventory:None,counters:[0;4],timing:None};
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Frame{
    pub seq:u64,
    pub kind:Kind,
    pub snapshot:Snapshot,
    pub command:Command,
    pub result:ResultCode,
}
fn number<T:std::str::FromStr>(s:&str)->Option<T>{
    if s.is_empty()||!s.bytes().all(|b|b.is_ascii_digit()){return None;}
    s.parse().ok()
}
impl Frame{
    pub fn valid(&self)->bool{
        if self.seq==0||(self.kind==Kind::Start)!=(self.seq==1){return false;}
        match (self.snapshot.status,self.snapshot.inventory){
            (Status::Observed,Some((b,c,_))) if c>0&&b<=c=>{},
            (Status::Missing|Status::Stale,None)=>{},
            _=>return false,
        }
        if let Some((cooldown,batch))=self.snapshot.timing{
            if self.snapshot.status!=Status::Observed||!(1..=600).contains(&cooldown)||!(1..=100).contains(&batch){return false;}
        }
        match self.kind{
            Kind::End=>self.snapshot==Snapshot::EMPTY&&self.command==Command::None&&self.result==ResultCode::None,
            Kind::Start|Kind::Snapshot=>self.command==Command::None&&self.result==ResultCode::None,
            Kind::Event=>match (self.command,self.result){
                (Command::Stats,ResultCode::Stats)|(Command::Collect,ResultCode::Collected)
                |(Command::Throw,ResultCode::Hit|ResultCode::Miss|ResultCode::Empty|ResultCode::SelfTarget)
                |(Command::Upgrade,ResultCode::Purchase|ResultCode::Shop)
                |(Command::Collect|Command::Throw,ResultCode::Cooldown)=>true,
                (Command::Stats|Command::Collect|Command::Throw|Command::Upgrade,ResultCode::Duplicate|ResultCode::Rejected|ResultCode::Unverified)=>true,
                _=>false,
            },
        }
    }
    pub fn encode(&self)->String{
        let inventory=self.snapshot.inventory.map_or_else(||"-,-,-".to_owned(),|(b,c,m)|format!("{b},{c},{m}"));
        let [a,r,c,d]=self.snapshot.counters;
        let timing=self.snapshot.timing.map_or_else(||"-,-".to_owned(),|(c,b)|format!("{c},{b}"));
        format!("v3,{},{},{},{inventory},{a},{r},{c},{d},{},{},{timing}",self.seq,self.kind.wire(),self.snapshot.status.wire(),self.command.wire(),self.result.wire())
    }
    pub fn parse(body:&[u8])->Option<Self>{
        if body.len()>MAX_BODY{return None;}
        let text=std::str::from_utf8(body).ok()?;
        let f:Vec<_>=text.split(',').collect();
        if f.len()!=15||f[0]!="v3"{return None;}
        let status=Status::parse(f[3])?;
        let inventory=match status{
            Status::Observed=>Some((number(f[4])?,number(f[5])?,number(f[6])?)),
            _ if f[4..7]==["-","-","-"]=>None,
            _=>return None,
        };
        let timing=match (f[13],f[14]){("-","-")=>None,(a,b)=>Some((number(a)?,number(b)?))};
        let frame=Self{seq:number(f[1])?,kind:Kind::parse(f[2])?,
            snapshot:Snapshot{status,inventory,counters:[number(f[7])?,number(f[8])?,number(f[9])?,number(f[10])?],timing},
            command:Command::parse(f[11])?,result:ResultCode::parse(f[12])?};
        frame.valid().then_some(frame)
    }
}
pub fn ack(seq:u64)->String{format!("OK v3 {seq}")}
// A fresh passive receiver has no evidence of the old stream. It may
// request a new diagnostic baseline, never acknowledge the missing prefix.
pub const PASSIVE_RESET:&str="RESET PASSIVE v3";

#[derive(Default)]
pub struct Receiver{last:u64,ended:bool}
impl Receiver{
    pub fn accept(&mut self,frame:&Frame)->bool{
        if self.ended||!frame.valid()||self.last.checked_add(1)!=Some(frame.seq){return false;}
        self.last=frame.seq;
        self.ended=frame.kind==Kind::End;
        true
    }
    pub fn ended(&self)->bool{self.ended}
}
#[cfg(test)]
mod tests{
    use super::*;
    fn frame(seq:u64,kind:Kind)->Frame{Frame{seq,kind,snapshot:Snapshot::EMPTY,command:Command::None,result:ResultCode::None}}
    #[test]fn endpoint_and_command_names_match_wire_contract(){
        assert_eq!(format!("http://{ADDRESS}{PATH}"),ENDPOINT);
        for command in [Command::None,Command::Stats,Command::Collect,Command::Throw,Command::Upgrade]{
            assert_eq!(Command::from_name(command.wire()),command);
        }
        assert_eq!(Command::from_name("unknown"),Command::None);
    }
    #[test]fn passive_reset_wire_contract_is_distinct_from_ack(){
        assert_eq!(PASSIVE_RESET,"RESET PASSIVE v3");
        assert_ne!(PASSIVE_RESET,ack(1));
        assert!(Frame::parse(PASSIVE_RESET.as_bytes()).is_none());
    }
    #[test]fn start_wire_roundtrip(){
        let mut f=frame(1,Kind::Start);f.snapshot=Snapshot::new(false,Some((18,20,788)),[1,0,0,0]);
        f.snapshot=f.snapshot.with_timing(18,5);
        assert_eq!(f.encode(),"v3,1,start,observed,18,20,788,1,0,0,0,none,none,18,5");
        assert_eq!(Frame::parse(f.encode().as_bytes()),Some(f));
        assert_eq!(ack(1),"OK v3 1");
    }
    #[test]fn stale_missing_hide_inventory(){
        assert_eq!(Snapshot::new(true,Some((1,2,3)),[0;4]).inventory,None);
        assert_eq!(Snapshot::new(false,Some((3,2,0)),[0;4]).status,Status::Stale);
        assert_eq!(Snapshot::new(false,None,[0;4]).status,Status::Missing);
    }
    #[test]fn validates_event_pair_and_end_privacy(){
        let mut f=frame(2,Kind::Event);f.command=Command::Throw;f.result=ResultCode::Hit;
        assert_eq!(Frame::parse(f.encode().as_bytes()),Some(f));
        f.command=Command::Collect;assert!(!f.valid());
        f=frame(2,Kind::End);f.snapshot.counters[0]=1;assert!(!f.valid());
    }
    #[test]fn timing_validation(){
        let mut f=frame(1,Kind::Start);
        f.snapshot=Snapshot::new(false,Some((4,20,8)),[0;4]).with_timing(18,5);
        assert!(f.valid());
        assert_eq!(Frame::parse(f.encode().as_bytes()),Some(f));
        f.snapshot.timing=Some((0,5));assert!(!f.valid());
        f.snapshot=Snapshot::EMPTY;f.snapshot.timing=Some((18,5));assert!(!f.valid());
        assert!(Frame::parse(b"v3,1,start,observed,4,20,8,0,0,0,0,none,none,18,-").is_none());
        assert!(Frame::parse(b"v2,1,start,observed,4,20,8,0,0,0,0,none,none").is_none());
    }
    #[test]fn rejects_bad_wire(){
        for s in [
            "v1,1,start,missing,-,-,-,0,0,0,0,none,none",
            "v3,0,start,missing,-,-,-,0,0,0,0,none,none,-,-",
            "v3,2,start,missing,-,-,-,0,0,0,0,none,none,-,-",
            "v3,1,start,stale,1,2,3,0,0,0,0,none,none,-,-",
            "v3,1,start,observed,3,2,0,0,0,0,0,none,none,-,-",
            "v3,1,start,missing,-,-,-,0,0,0,0,none,none,-,-,extra",
            "v3,1,start,missing,-,-,-,0,0,0,0,none,none,18,5",
            "v3,1,start,observed,1,20,0,0,0,0,0,none,none,601,5",
            "v3,1,start,observed,1,20,0,0,0,0,0,none,none,18,0",
        ]{
            assert!(Frame::parse(s.as_bytes()).is_none());
        }
    }
    #[test]fn receiver_refuses_replays_gaps_and_restart(){
        let mut r=Receiver::default();
        assert!(!r.accept(&frame(2,Kind::Snapshot)));
        assert!(r.accept(&frame(1,Kind::Start)));
        assert!(!r.accept(&frame(1,Kind::Start)));
        assert!(!r.accept(&frame(3,Kind::Snapshot)));
        assert!(r.accept(&frame(2,Kind::Snapshot)));
        assert!(r.accept(&frame(3,Kind::End)));
        assert!(r.ended());assert!(!r.accept(&frame(4,Kind::Snapshot)));
    }
    #[test]fn key_format(){
        assert!(valid_key("0123456789abcdef0123456789abcdef"));
        assert!(!valid_key("secret"));assert!(!valid_key("gggggggggggggggggggggggggggggggg"));
    }
}
