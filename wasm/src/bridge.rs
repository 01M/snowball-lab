//! Diagnostic snapshot protocol v1. Independent of the Sunbird host.
pub const ENDPOINT:&str="http://127.0.0.1:48761/v1/snapshot";

pub fn valid_key(key:&str)->bool{
    key.len()==32&&key.bytes().all(|b|b.is_ascii_hexdigit())
}

/// Do not export historical or stale inventory as observed state.
/// Counts are observations, not proof of gameplay execution.
pub fn encode(stale:bool,state:Option<(u32,u32,u32)>,counts:[u32;4])->String{
    let (status,inventory)=match (stale,state){
        (true,_)=>("stale","-,-,-".to_owned()),
        (false,Some((balls,capacity,coins))) if capacity>0&&balls<=capacity=>
            ("observed",format!("{balls},{capacity},{coins}")),
        (false,Some(_))=>("stale","-,-,-".to_owned()),
        (false,None)=>("missing","-,-,-".to_owned()),
    };
    let [accepted,rejected,cooldowns,duplicates]=counts;
    format!("v1,{status},{inventory},{accepted},{rejected},{cooldowns},{duplicates}")
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn observed_wire_format(){
        assert_eq!(encode(false,Some((4,20,152)),[1,2,3,4]),"v1,observed,4,20,152,1,2,3,4");
    }
    #[test]fn stale_missing_and_invalid_hide_inventory(){
        assert_eq!(encode(true,Some((4,20,152)),[1,2,3,4]),"v1,stale,-,-,-,1,2,3,4");
        assert_eq!(encode(false,None,[0;4]),"v1,missing,-,-,-,0,0,0,0");
        assert_eq!(encode(false,Some((21,20,0)),[0;4]),"v1,stale,-,-,-,0,0,0,0");
        assert_eq!(encode(false,Some((0,0,0)),[0;4]),"v1,stale,-,-,-,0,0,0,0");
    }
    #[test]fn local_key_validation(){
        assert!(valid_key("0123456789abcdef0123456789abcdef"));
        assert!(!valid_key("secret"));
        assert!(!valid_key("gggggggggggggggggggggggggggggggg"));
        assert_eq!(ENDPOINT,"http://127.0.0.1:48761/v1/snapshot");
    }
}
