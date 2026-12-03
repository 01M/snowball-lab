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
