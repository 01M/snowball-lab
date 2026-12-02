//! Finite synthetic animation probe. Never consumes or mutates game state.
pub const STEPS:u32=6;
pub const FRAME_MS:u32=35;
pub const CAPACITY:u32=20;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Frame{pub coins:u32,pub hits:u32,pub balls:u32}
pub const START:Frame=Frame{coins:170,hits:122,balls:10};
pub const END:Frame=Frame{coins:240,hits:129,balls:18};
/// Integer smoothstep (3t²-2t³); exact endpoints, no floating-point drift.
pub fn interpolate(from:u32,to:u32,step:u32)->u32{
    let n=i128::from(STEPS);let i=i128::from(step.min(STEPS));
    let den=n*n*n;let weight=i*i*(3*n-2*i);
    let value=i128::from(from)*(den-weight)+i128::from(to)*weight;
    ((value+den/2)/den) as u32
}
pub fn frame(step:u32)->Frame{
    Frame{coins:interpolate(START.coins,END.coins,step),hits:interpolate(START.hits,END.hits,step),balls:interpolate(START.balls,END.balls,step)}
}
/// One active finite run. Ticket is issued by the UI owner, never reused
/// until u64 wrap; stale callbacks cannot advance a replacement run.
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct Run{ticket:Option<u64>,step:u32}
impl Run{
    pub fn start(&mut self,ticket:u64){self.ticket=Some(ticket);self.step=0;}
    pub fn cancel(&mut self){*self=Self::default();}
    pub fn accepts(self,ticket:u64)->bool{self.ticket==Some(ticket)&&self.step<STEPS}
    pub fn advance(&mut self,ticket:u64)->Option<(Frame,bool)>{
        if !self.accepts(ticket){return None;}
        self.step+=1;
        let done=self.step==STEPS;
        if done{self.ticket=None;}
        Some((frame(self.step),done))
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn interpolation_is_exact_bounded_and_monotonic(){
        assert_eq!(frame(0),START);assert_eq!(frame(STEPS),END);assert_eq!(frame(u32::MAX),END);
        for i in 1..=STEPS{
            let a=frame(i-1);let b=frame(i);
            assert!(a.coins<=b.coins&&a.hits<=b.hits&&a.balls<=b.balls&&b.balls<=CAPACITY);
            assert!(interpolate(u32::MAX,0,i)<=interpolate(u32::MAX,0,i-1));
        }
        assert_eq!(interpolate(u32::MAX,u32::MAX,3),u32::MAX);
    }
    #[test]fn exactly_six_steps_and_no_idle_work(){
        let mut r=Run::default();assert_eq!(r.advance(1),None);r.start(1);
        for i in 1..=STEPS{assert_eq!(r.advance(1),Some((frame(i),i==STEPS)));}
        assert!(!r.accepts(1));assert_eq!(r.advance(1),None);
    }
    #[test]fn stale_ticket_and_cancel_cannot_advance_replacement(){
        let mut r=Run::default();r.start(10);assert!(r.advance(10).is_some());
        r.cancel();assert_eq!(r.advance(10),None);r.start(11);
        assert_eq!(r.advance(10),None);assert_eq!(r.advance(11),Some((frame(1),false)));
        r.cancel();assert_eq!(r.advance(11),None);
    }
}
