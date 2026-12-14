//! Dated reference economy, separate from account-local validated shop evidence.
//! Reference values are from GAME_MECHANICS.md (2026-12-03), not server guarantees.
use crate::core::Stats;
use crate::economy::Shop;
use crate::history::Quote;

pub const REFERENCE_DATE: &str = "2026-12-03";
pub const CAPS: [u32; 4] = [10, 5, 10, 5];
const BASE: [u32; 4] = [5, 1, 50, 30];
const PRICES: [&[u32]; 4] = [
    &[20, 30, 45, 68, 101, 152, 228, 342, 513, 769],
    &[30, 54, 97, 175, 315],
    &[25, 40, 64, 102, 164, 262, 419, 671, 1074, 1718],
    &[40, 76, 144, 274, 521],
];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Level {
    pub index: usize,
    pub level: u32,
    pub from: u32,
    pub to: u32,
    pub cost: u32,
}

pub fn reference_effect(index: usize, level: u32) -> Option<u32> {
    if level > *CAPS.get(index)? { return None; }
    Some(match index {
        0 => BASE[0] + 3 * level,
        1 => BASE[1] + level,
        2 => BASE[2] + 4 * level,
        3 => BASE[3] - 4 * level,
        _ => return None,
    })
}

pub fn reference(index: usize, level: u32) -> Option<Level> {
    let previous = level.checked_sub(1)?;
    let cost = *PRICES.get(index)?.get(previous as usize)?;
    Some(Level {
        index, level, from: reference_effect(index, previous)?,
        to: reference_effect(index, level)?, cost,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Reference,
    Saved { time: u64 },
    MatchingShop,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row {
    pub value: Level,
    pub source: Source,
    // Includes observed levels outside the historical reference caps.
    pub differs: bool,
}
impl From<&Quote> for Level {
    fn from(q: &Quote) -> Self {
        Self { index: q.index, level: q.level, from: q.from, to: q.to, cost: q.cost }
    }
}

/// Display-only merge. History is the existing validated, account-scoped quote
/// collection; a matching in-memory shop takes precedence without pretending
/// that a saved record or the reference is current. No storage writes, tracker
/// changes, or synthesized purchase offers. Keep observed levels beyond the
/// reference caps, within the existing parser's level bound of ten.
pub fn rows(saved: &[Quote], matching: Option<(&Shop, &Stats)>) -> Vec<Row> {
    let shop = matching.and_then(|(q, s)| q.input(s).map(|_| q));
    let mut result = Vec::with_capacity(40);
    for index in 0..4 {
        for level in 1..=10 {
            let baseline = reference(index, level);
            let current = shop.and_then(|q| {
                let (at, max) = q.levels[index];
                if at >= max || at.checked_add(1) != Some(level) { return None; }
                let o = q.offers.iter().find(|o| o.index == index)?;
                Some(Level { index, level, from: q.current[index], to: o.value, cost: o.cost })
            });
            let history = saved.iter().filter(|q| q.index == index && q.level == level)
                .max_by_key(|q| q.message);
            let (value, source) = if let Some(value) = current {
                (value, Source::MatchingShop)
            } else if let Some(q) = history {
                (Level::from(q), Source::Saved { time: q.time })
            } else if let Some(value) = baseline {
                (value, Source::Reference)
            } else {
                continue;
            };
            result.push(Row { value, source, differs: Some(value) != baseline });
        }
    }
    result
}

/// Estimate only; never used to reconcile a real purchase.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Remaining {
    pub levels: [u32; 4],
    pub costs: [u32; 4],
    pub total: u32,
    pub missing: u32,
    pub reference_count: u32,
    pub saved_count: u32,
    pub shop_count: u32,
    pub shovel_checked: bool,
}
impl Remaining {
    pub fn count(self) -> u32 { self.levels.iter().sum() }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RemainingError {
    Caps,
    Effects,
    ShopMismatch,
    ShopBalanceMismatch,
    ShopNeedsStats,
    RemainingConflict { index: usize, level: u32 },
}

/// Account-local evidence latch for the new reference models only.
/// Never turns an observed shop into purchase evidence. A discarded or
/// replaced SHOP slot cannot hide a known mismatch; only a newly observed
/// compatible quote or an account reset clears it.
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct ShopEvidence { blocked:Option<RemainingError> }
impl ShopEvidence {
    pub const fn new()->Self{Self{blocked:None}}
    pub fn check(self)->Result<(),RemainingError>{
        self.blocked.map_or(Ok(()),Err)
    }
    pub fn observe(&mut self,stats:Option<&Stats>,shop:&Shop){
        self.blocked=match stats{
            None=>Some(RemainingError::ShopNeedsStats),
            Some(s)=>match remaining(s,Some(shop),&[]){
                Err(e)=>Some(e),
                Ok(_) if shop.coins!=s.coins=>Some(RemainingError::ShopBalanceMismatch),
                Ok(_)=>None,
            }
        };
    }
}

/// A full-path estimate against the dated reference. A changed remaining
/// price/effect cannot establish a new future price schedule. Suppress the
/// total rather than mixing a known changed economy with reference guesses.
/// Past-level price changes do not affect future cost. A matching shop is
/// optional; without one shovel yield has not been independently checked.
pub fn remaining(s: &Stats, shop: Option<&Shop>, saved: &[Quote]) -> Result<Remaining, RemainingError> {
    for (i, &(level, cap)) in s.upgrades.iter().enumerate() {
        if cap != CAPS[i] || level > cap { return Err(RemainingError::Caps); }
    }
    let effects: [u32; 4] = std::array::from_fn(|i|
        reference_effect(i, s.upgrades[i].0).expect("checked reference level"));
    if s.capacity != effects[0] || s.chance != effects[2] || s.cooldown != effects[3]
        || s.balls > s.capacity {
        return Err(RemainingError::Effects);
    }
    let matching = if let Some(q) = shop {
        if q.input(s).is_none() { return Err(RemainingError::ShopMismatch); }
        if q.current != effects { return Err(RemainingError::Effects); }
        let expected = s.upgrades.iter().filter(|(l,m)| l < m).count();
        if q.offers.len() != expected || q.offers.iter().any(|o|
            o.index >= 4 || o.cost == 0 || s.upgrades[o.index].0 >= CAPS[o.index])
            || (0..4).any(|i| q.offers.iter().filter(|o| o.index == i).count()
                != usize::from(s.upgrades[i].0 < CAPS[i])) {
            return Err(RemainingError::ShopMismatch);
        }
        Some((q,s))
    } else { None };
    let mut result = Remaining {
        levels: std::array::from_fn(|i| CAPS[i] - s.upgrades[i].0),
        costs: [0;4], total:0, missing:0,
        reference_count:0, saved_count:0, shop_count:0,
        shovel_checked:matching.is_some(),
    };
    for row in rows(saved,matching) {
        let v = row.value;
        if v.level <= s.upgrades[v.index].0 { continue; }
        if row.differs {
            return Err(RemainingError::RemainingConflict { index:v.index, level:v.level });
        }
        // Equality with the bounded reference was established above.
        result.costs[v.index] += v.cost;
        match row.source {
            Source::Reference => result.reference_count += 1,
            Source::Saved { .. } => result.saved_count += 1,
            Source::MatchingShop => result.shop_count += 1,
        }
    }
    result.total = result.costs.iter().sum();
    result.missing = result.total.saturating_sub(s.coins);
    debug_assert_eq!(result.count(), result.reference_count + result.saved_count + result.shop_count);
    Ok(result)
}

/// Display-only shovel estimate; never creates a verified shop quote.
/// A conflict at the current level or its next transition overrides the reference.
pub fn reference_shovel(s:&Stats,saved:&[Quote],evidence:ShopEvidence)->Option<u32>{
    evidence.check().ok()?;
    remaining(s,None,saved).ok()?;
    let level=s.upgrades[1].0;
    let value=reference_effect(1,level)?;
    if saved.iter().any(|q|q.index==1&&((q.level==level&&q.to!=value)
        ||(q.level==level+1&&q.from!=value))){return None;}
    Some(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::Offer;

    fn fixture() -> (Shop, Stats) {
        let s = Stats { balls: 18, capacity: 20, coins: 6301, hits: 462, misses: 193,
            times_hit: 55, collected: 670, chance: 86, cooldown: 18,
            upgrades: [(5,10),(5,5),(9,10),(3,5)] };
        let q = Shop { coins: s.coins, levels: s.upgrades, current: [20,6,86,18],
            offers: vec![Offer { index:0, value:23, cost:152 },
                Offer { index:2, value:90, cost:1718 }, Offer { index:3, value:14, cost:274 }] };
        (q,s)
    }
    fn quote(index: usize, level: u32, from: u32, to: u32, cost: u32, message: u64) -> Quote {
        Quote { index, level, from, to, cost, message, time: message + 100 }
    }

    #[test]
    fn display_shovel_reference_requires_compatible_evidence(){
        let (mut q,mut s)=fixture();
        let mut evidence=ShopEvidence::new();
        assert_eq!(reference_shovel(&s,&[],evidence),Some(6));
        let changed=quote(1,5,5,7,315,1);
        assert_eq!(reference_shovel(&s,&[changed],evidence),None);
        let price_only=quote(1,5,5,6,999,1);
        assert_eq!(reference_shovel(&s,&[price_only],evidence),Some(6));
        s.capacity+=1;
        assert_eq!(reference_shovel(&s,&[],evidence),None);
        s.capacity-=1;
        q.coins+=1;evidence.observe(Some(&s),&q);
        assert_eq!(reference_shovel(&s,&[],evidence),None);
        q.coins-=1;evidence.observe(Some(&s),&q);
        assert_eq!(reference_shovel(&s,&[],evidence),Some(6));
    }

    #[test]
    fn documented_reference_snapshot_matches_every_embedded_level(){
        // Native repository test only; never embedded into the guest.
        let doc=include_str!("../../GAME_MECHANICS.md");
        assert!(doc.contains(&format!("**Reference snapshot: {REFERENCE_DATE} · 30/30 upgrade levels documented.**")));
        let table=doc.split("## Upgrade catalog").nth(1).unwrap()
            .split("\n## ").next().unwrap();
        let mut count=0;
        let mut levels=0;
        for line in table.lines().filter(|l|l.starts_with('|')){
            let cells:Vec<_>=line.split('|').skip(1).take(5).map(str::trim).collect();
            let Ok(level)=cells[0].parse::<u32>()else{continue;};
            levels+=1;
            assert_eq!(level,levels);
            assert_eq!(cells.len(),5);
            for (index,cell) in cells[1..].iter().enumerate(){
                match reference(index,level){
                    None=>assert_eq!(*cell,"—"),
                    Some(v)=>{
                        let (cost,effect)=cell.split_once(" / ").expect("documented price/effect");
                        let effect=effect.trim_end_matches('%').trim_end_matches('s');
                        assert_eq!(cost.parse::<u32>().unwrap(),v.cost);
                        assert_eq!(effect.parse::<u32>().unwrap(),v.to);
                        count+=1;
                    }
                }
            }
        }
        assert_eq!((levels,count),(10,30));
        assert!(doc.contains("**Full upgrade cost: 8,533 coins from level zero (30 purchases).**"));
        let sum:u32=(0..4).flat_map(|i|(1..=CAPS[i]).map(move |n|reference(i,n).unwrap().cost)).sum();
        assert_eq!(sum,8533);
    }

    #[test]
    fn remaining_matches_full_purchase_series_and_sources() {
        let (q,s)=fixture();
        let saved=[quote(0,7,23,26,228,2),quote(0,4,14,17,99,3)];
        let r=remaining(&s,Some(&q),&saved).unwrap();
        assert_eq!(r.levels,[5,0,1,2]);
        assert_eq!(r.costs,[2004,0,1718,795]);
        assert_eq!((r.total,r.missing,r.count()),(4517,0,8));
        assert_eq!((r.reference_count,r.saved_count,r.shop_count),(4,1,3));
        assert!(r.shovel_checked);
        let mut s=s;s.coins=1000;
        let r=remaining(&s,Some(&q),&saved).unwrap();
        assert_eq!(r.missing,3517);
        let r=remaining(&s,None,&[]).unwrap();
        assert_eq!((r.reference_count,r.saved_count,r.shop_count),(8,0,0));
        assert!(!r.shovel_checked);
    }
    #[test]
    fn remaining_all_level_combinations_match_independent_suffix_sums() {
        let (_,mut s)=fixture();s.balls=0;s.coins=0;
        let mut cases=0;
        for a in 0..=10 { for b in 0..=5 { for c in 0..=10 { for d in 0..=5 {
            let at=[a,b,c,d];
            s.upgrades=std::array::from_fn(|i|(at[i],CAPS[i]));
            s.capacity=5+3*a;s.chance=50+4*c;s.cooldown=30-4*d;
            let r=remaining(&s,None,&[]).unwrap();
            let sums:[u32;4]=std::array::from_fn(|i| PRICES[i][at[i] as usize..].iter().sum());
            assert_eq!(r.costs,sums);
            assert_eq!(r.total,sums.iter().sum::<u32>());
            assert_eq!(r.missing,r.total);
            assert_eq!(r.count(),30-at.iter().sum::<u32>());
            assert_eq!(r.reference_count,r.count());
            cases+=1;
        }}}}
        assert_eq!(cases,4356);
        assert_eq!(remaining(&s,None,&[]).unwrap().total,0);
    }
    #[test]
    fn remaining_rejects_changed_caps_and_current_effects() {
        let (mut q,mut s)=fixture();
        s.upgrades[1].1=6;
        assert_eq!(remaining(&s,None,&[]),Err(RemainingError::Caps));
        s.upgrades[1]=(6,5);
        assert_eq!(remaining(&s,None,&[]),Err(RemainingError::Caps));
        s.upgrades[1]=(5,5);s.capacity=21;
        assert_eq!(remaining(&s,None,&[]),Err(RemainingError::Effects));
        s.capacity=20;s.balls=21;
        assert_eq!(remaining(&s,None,&[]),Err(RemainingError::Effects));
        s.balls=18;q.current[1]=7;
        assert_eq!(remaining(&s,Some(&q),&[]),Err(RemainingError::Effects));
        q.current[1]=6;q.levels[0].0=4;
        assert_eq!(remaining(&s,Some(&q),&[]),Err(RemainingError::ShopMismatch));
    }
    #[test]
    fn remaining_conflicts_block_estimate_and_matching_shop_can_supersede_saved() {
        let (mut q,s)=fixture();
        let old=[quote(0,6,20,23,160,1)];
        assert_eq!(remaining(&s,None,&old),Err(RemainingError::RemainingConflict{index:0,level:6}));
        assert_eq!(remaining(&s,Some(&q),&old).unwrap().total,4517);
        q.offers[0].cost=160;
        assert_eq!(remaining(&s,Some(&q),&[]),Err(RemainingError::RemainingConflict{index:0,level:6}));
        q.offers[0].cost=152;q.offers[0].value=24;
        assert_eq!(remaining(&s,Some(&q),&[]),Err(RemainingError::RemainingConflict{index:0,level:6}));
        q.offers[0].value=23;
        let future=[quote(0,7,23,26,230,2)];
        assert_eq!(remaining(&s,Some(&q),&future),Err(RemainingError::RemainingConflict{index:0,level:7}));
        let past=[quote(0,4,14,17,99,1)];
        assert_eq!(remaining(&s,Some(&q),&past).unwrap().total,4517);
        let extra=[quote(1,6,6,7,600,1)];
        assert_eq!(remaining(&s,None,&extra),Err(RemainingError::RemainingConflict{index:1,level:6}));
    }
    #[test]
    fn remaining_rejects_incomplete_or_duplicate_shop_offers() {
        let (mut q,s)=fixture();
        q.offers.pop();
        assert_eq!(remaining(&s,Some(&q),&[]),Err(RemainingError::ShopMismatch));
        q.offers.push(q.offers[0]);
        assert_eq!(remaining(&s,Some(&q),&[]),Err(RemainingError::ShopMismatch));
        q.offers[2].index=usize::MAX;
        assert_eq!(remaining(&s,Some(&q),&[]),Err(RemainingError::ShopMismatch));
    }

    #[test]
    fn complete_reference_and_totals() {
        let all = rows(&[], None);
        assert_eq!(all.len(), 30);
        assert!(all.iter().all(|r| r.source == Source::Reference && !r.differs));
        let costs: [u32;4] = std::array::from_fn(|i|
            all.iter().filter(|r| r.value.index == i).map(|r| r.value.cost).sum());
        assert_eq!(costs, [2268,671,4539,1055]);
        assert_eq!(costs.iter().sum::<u32>(), 8533);
        assert_eq!(std::array::from_fn::<_,4,_>(|i| reference_effect(i, 0).unwrap()), [5,1,50,30]);
        assert_eq!(std::array::from_fn::<_,4,_>(|i| reference_effect(i, CAPS[i]).unwrap()), [35,6,90,10]);
        for i in 0..4 {
            assert_eq!(PRICES[i].len(), CAPS[i] as usize);
            for level in 1..=CAPS[i] {
                let r = reference(i,level).unwrap();
                assert_eq!(r.from, reference_effect(i,level-1).unwrap());
                assert_eq!(r.to, reference_effect(i,level).unwrap());
                assert_eq!(r.cost, ([20.0_f64,30.0,25.0,40.0][i] *
                    [1.5_f64,1.8,1.6,1.9][i].powi(level as i32-1)).round() as u32);
            }
            assert!(reference(i,0).is_none());
            assert!(reference(i,CAPS[i]+1).is_none());
            assert!(reference(i,u32::MAX).is_none());
        }
        assert!(reference(4,1).is_none());
        assert!(reference_effect(usize::MAX,0).is_none());
    }
    #[test]
    fn matching_shop_over_saved_over_reference() {
        let (mut q,s) = fixture();
        q.offers[0].cost=160;
        let saved = [quote(0,6,20,23,155,2),quote(0,6,20,23,157,3),
            quote(2,8,78,82,671,1)];
        let all=rows(&saved,Some((&q,&s)));
        assert_eq!(all.len(),30);
        let pick=|i,n| *all.iter().find(|r| r.value.index==i && r.value.level==n).unwrap();
        assert_eq!(pick(0,6),Row{value:Level{index:0,level:6,from:20,to:23,cost:160},source:Source::MatchingShop,differs:true});
        assert_eq!(pick(2,8).source,Source::Saved{time:101});
        assert!(!pick(2,8).differs);
        assert_eq!(pick(0,7).source,Source::Reference);
        let all=rows(&saved,None);
        assert_eq!(all[5].value.cost,157);
        assert_eq!(all[5].source,Source::Saved{time:103});
        assert!(all[5].differs);
    }
    #[test]
    fn incompatible_shop_does_not_override_and_extra_levels_are_retained() {
        let (mut q,s)=fixture();
        q.current[0]=21;
        let saved=[quote(1,6,6,7,600,1)];
        let all=rows(&saved,Some((&q,&s)));
        assert_eq!(all.len(),31);
        assert_eq!(all[5].source,Source::Reference);
        let extra=all.iter().find(|r|r.value.index==1 && r.value.level==6).unwrap();
        assert_eq!(extra.source,Source::Saved{time:101});
        assert!(extra.differs);
        assert_eq!(extra.value.cost,600);
    }
    #[test]
    fn maxed_shop_and_empty_history_keep_full_reference() {
        let (mut q,mut s)=fixture();
        s.upgrades=[(10,10),(5,5),(10,10),(5,5)];
        s.capacity=35;s.chance=90;s.cooldown=10;
        q.levels=s.upgrades;q.current=[35,6,90,10];q.offers.clear();
        assert_eq!(rows(&[],Some((&q,&s))),rows(&[],None));
        assert!(q.input(&s).unwrap().offers.is_empty());
    }
}
