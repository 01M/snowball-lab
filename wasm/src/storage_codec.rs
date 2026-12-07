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
/// Parse a bounded decimal array, including its trailing checksum token.
/// Callers keep their original byte caps and all schema/checksum validation.
/// Preserve the historical grammar: Unicode whitespace around ASCII digits,
/// leading zeroes permitted, no sign, no empty tokens, no u64 overflow.
pub fn decode_numbers(raw:&str,max_tokens:usize)->Option<Vec<u64>>{
    let inner=raw.trim().strip_prefix('[')?.strip_suffix(']')?;
    let mut values=Vec::new();
    for token in inner.split(','){
        if values.len()>=max_tokens{return None;}
        let token=token.trim();
        if token.is_empty()||!token.bytes().all(|b|b.is_ascii_digit()){return None;}
        values.push(token.parse::<u64>().ok()?);
    }
    Some(values)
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
    // Frozen pre-refactor loop: differential oracle, deliberately independent
    // of decode_numbers. The old callers performed their checks afterward.
    fn legacy_decode(raw:&str,limit:usize)->Option<Vec<u64>>{
        let s=raw.trim().strip_prefix('[')?.strip_suffix(']')?;
        let mut v=vec![];
        for token in s.split(','){
            if v.len()>=limit{return None;}
            let t=token.trim();
            if t.is_empty()||!t.bytes().all(|b|b.is_ascii_digit()){return None;}
            v.push(t.parse::<u64>().ok()?);
        }
        Some(v)
    }
    #[test]fn decode_preserves_accepted_grammar(){
        assert_eq!(decode_numbers(" \n[\u{2003}0001, 0,18446744073709551615\t]\r\n",3),Some(vec![1,0,u64::MAX]));
        assert_eq!(decode_numbers("[0]",1),Some(vec![0]));
        assert_eq!(decode_numbers("[0000000000000000000000000000000000000]",1),Some(vec![0]));
    }
    #[test]fn decode_rejects_malformed_and_overflow(){
        for raw in ["","[]","[ ]","0","[0","0]","[[0]]","[0,]","[,0]","[0,,1]","[+1]","[-0]","[1 2]","[1.0]","[1e2]","[0x1]","[١]","[１]","[18446744073709551616]","[0]\u{0}","[0] extra"]{
            assert_eq!(decode_numbers(raw,100),None,"{raw:?}");
        }
    }
    #[test]fn decode_exact_token_caps_for_all_formats(){
        // Caps count the checksum token, not just the payload.
        for limit in [1,4+256*24,3+2048*12,5+7*40+4*128,4+6+9*1024]{
            let exact=format!("[{}]",vec!["0";limit].join(","));
            assert_eq!(decode_numbers(&exact,limit).unwrap().len(),limit);
            assert!(decode_numbers(&exact,limit-1).is_none());
            let over=format!("[{},0]",&exact[1..exact.len()-1]);
            assert!(decode_numbers(&over,limit).is_none());
        }
        assert!(decode_numbers("[0]",0).is_none());
    }
    #[test]fn decode_matches_legacy_on_generated_mutations(){
        let mut seed=0x5eed_u64;
        for n in 0..256{
            seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let raw=encode_numbers(&[seed,seed>>32,n]);
            let chars=['0','9',',','[',']',' ','+','-','x','\n','\u{2003}','１'];
            let mut cases=vec![raw.clone()];
            for pos in [0,1,raw.len()/2,raw.len()-1]{
                for ch in chars{
                    let mut changed=raw.clone();changed.replace_range(pos..pos+1,&ch.to_string());cases.push(changed);
                }
            }
            for raw in cases{
                for cap in [0,1,3,4,5,16]{
                    assert_eq!(decode_numbers(&raw,cap),legacy_decode(&raw,cap),"raw={raw:?} cap={cap}");
                }
            }
        }
    }
    #[test]fn decode_roundtrips_exact_historical_bytes(){
        for values in [vec![],vec![0],vec![1,42,0],vec![u64::MAX,0,1,u32::MAX as u64]]{
            let raw=legacy(&values);
            let mut decoded=decode_numbers(&raw,values.len()+1).unwrap();
            assert_eq!(decoded.pop(),Some(checksum(&values)));
            assert_eq!(decoded,values);
            assert_eq!(encode_numbers(&decoded),raw);
        }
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
