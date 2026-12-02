//! Common numeric persistence encoding. Byte-compatible with historical formats.
use std::fmt::Write as _;

pub fn checksum(ns:&[u64])->u64{
    let mut h=0xcbf29ce484222325_u64;
    for n in ns{for b in n.to_le_bytes(){h=(h^u64::from(b)).wrapping_mul(0x100000001b3);}}
    h
}
pub fn encode_numbers(ns:&[u64])->String{
    // One output buffer, no individual heap-allocated decimal strings.
    let mut out=String::with_capacity(ns.len().saturating_mul(8).saturating_add(23));
    out.push('[');
    for &n in ns{
        write!(&mut out,"{n},").expect("String formatting cannot fail");
    }
    write!(&mut out,"{}]",checksum(ns)).expect("String formatting cannot fail");
    out
}
#[cfg(test)]
mod tests{
    use super::*;
    fn legacy(ns:&[u64])->String{
        let mut v=ns.to_vec();
        let mut h=0xcbf29ce484222325_u64;
        for n in &v{for b in n.to_le_bytes(){h=(h^u64::from(b)).wrapping_mul(0x100000001b3);}}
        v.push(h);
        format!("[{}]",v.iter().map(u64::to_string).collect::<Vec<_>>().join(","))
    }
    #[test]fn exact_bytes_match_legacy(){
        for values in [vec![],vec![0],vec![1,42,0],vec![3,42,128,0,u64::MAX,u32::MAX as u64]]{
            assert_eq!(encode_numbers(&values),legacy(&values));
        }
    }
    #[test]fn large_numeric_sequence_matches_legacy(){
        let v:Vec<_>=(0..24_578u64).map(|i|if i%3==0{u64::MAX-i}else{i*1_000_003}).collect();
        assert_eq!(encode_numbers(&v),legacy(&v));
    }
}
