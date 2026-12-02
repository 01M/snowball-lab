//! Pure, local-only rendering of an observed snapshot.
use crate::core::TrackerView;

pub fn render(t: &TrackerView) -> String {
    let Some(s) = &t.state else {
        return "Snowball Lab: no accepted snapshot. Run /stats yourself in the game channel.".to_owned();
    };
    let total = u64::from(s.hits) + u64::from(s.misses);
    let accuracy = if total == 0 { "N/A".to_owned() } else {
        format!("{:.1}%", 100.0 * f64::from(s.hits) / total as f64)
    };
    let status = if t.stale.is_some() {
        "STALE — historical values; refresh with /stats yourself."
    } else {
        "Last accepted observation — not a live server query."
    };
    format!("Snowball Lab — {status}\nSnowballs: {}/{} · Coins: {}\nHits: {} · Misses: {} · Accuracy: {}\nListed hit chance: {}% · Listed collect cooldown: {}s",
        s.balls, s.capacity, s.coins, s.hits, s.misses, accuracy, s.chance, s.cooldown)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{Stats, Tracker};

    fn observed() -> Tracker {
        let mut t = Tracker::default();
        t.state = Some(Stats {
            balls: 12, capacity: 20, coins: 99, hits: 81, misses: 75,
            times_hit: 2, collected: 165, chance: 66, cooldown: 18,
            upgrades: [(5,10),(3,5),(4,10),(3,5)],
        });
        t
    }

    #[test]
    fn missing_snapshot_is_explicit() {
        assert!(render(&Tracker::default().view()).contains("no accepted snapshot"));
    }
    #[test]
    fn local_totals_and_listed_values_are_distinct() {
        let s = render(&observed().view());
        assert!(s.contains("12/20 · Coins: 99"));
        assert!(s.contains("Accuracy: 51.9%"));
        assert!(s.contains("Listed hit chance: 66%"));
        assert!(s.contains("not a live server query"));
    }
    #[test]
    fn stale_snapshot_is_labeled() {
        let mut t = observed();
        t.stale = Some("fixture");
        assert!(render(&t.view()).contains("STALE"));
    }
    #[test]
    fn zero_throws_has_no_measured_accuracy() {
        let mut t = observed();
        let s = t.state.as_mut().unwrap();
        s.hits = 0;
        s.misses = 0;
        assert!(render(&t.view()).contains("Accuracy: N/A"));
    }
}
