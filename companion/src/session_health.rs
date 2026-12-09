//! Pure diagnostic classification. No input, network, clipboard writes or retry effects.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PayloadRead {
    Matches,
    Mismatch,
    Busy,
    Unavailable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClipboardHealth {
    Verified,
    SequenceUnavailable,
    SequenceChanged,
    PayloadMismatch,
    Busy,
    PayloadUnavailable,
}

impl ClipboardHealth {
    pub fn classify(expected: u32, before: u32, read: PayloadRead, after: u32) -> Self {
        if expected == 0 || before == 0 || after == 0 {
            return Self::SequenceUnavailable;
        }
        if before != expected || after != expected {
            return Self::SequenceChanged;
        }
        match read {
            PayloadRead::Matches => Self::Verified,
            PayloadRead::Mismatch => Self::PayloadMismatch,
            PayloadRead::Busy => Self::Busy,
            PayloadRead::Unavailable => Self::PayloadUnavailable,
        }
    }

    pub fn reason(self) -> &'static str {
        match self {
            Self::Verified => "verified",
            Self::SequenceUnavailable => "sequence unavailable",
            Self::SequenceChanged => "sequence changed",
            Self::PayloadMismatch => "payload mismatch",
            Self::Busy => "read busy",
            Self::PayloadUnavailable => "payload unavailable",
        }
    }
}

// A read-only recovery may recheck the original binding. Never adopt a
// new sequence or retry a mismatched payload. The caller supplies the wait
// so the policy can be exercised without touching Windows or the clipboard.
pub fn retry_bound_read(mut read: impl FnMut() -> ClipboardHealth, mut wait: impl FnMut()) -> ClipboardHealth {
    const MAX_ATTEMPTS: usize = 5;
    for _ in 1..MAX_ATTEMPTS {
        let health = read();
        if !matches!(health, ClipboardHealth::Busy | ClipboardHealth::PayloadUnavailable) {
            return health;
        }
        wait();
    }
    read()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_a_matching_payload_and_original_sequence_are_verified() {
        use ClipboardHealth::*;
        for read in [PayloadRead::Matches, PayloadRead::Mismatch, PayloadRead::Busy, PayloadRead::Unavailable] {
            for before in [0, 7, 8] {
                for after in [0, 7, 8] {
                    let result = ClipboardHealth::classify(7, before, read, after);
                    assert_eq!(result == Verified, before == 7 && after == 7 && read == PayloadRead::Matches);
                    if before == 0 || after == 0 {
                        assert_eq!(result, SequenceUnavailable);
                    } else if before != 7 || after != 7 {
                        assert_eq!(result, SequenceChanged);
                    }
                }
            }
        }
        assert_eq!(ClipboardHealth::classify(7, 7, PayloadRead::Busy, 7), Busy);
        assert_eq!(ClipboardHealth::classify(7, 7, PayloadRead::Unavailable, 7), PayloadUnavailable);
        assert_eq!(ClipboardHealth::classify(7, 7, PayloadRead::Mismatch, 7), PayloadMismatch);
        assert_eq!(ClipboardHealth::classify(0, 0, PayloadRead::Matches, 0), SequenceUnavailable);
    }

    #[test]
    fn read_recovery_only_rechecks_transient_faults() {
        use ClipboardHealth::*;
        for transient in [Busy, PayloadUnavailable] {
            let mut samples = [transient, transient, Verified].into_iter();
            let mut waits = 0;
            assert_eq!(retry_bound_read(|| samples.next().unwrap(), || waits += 1), Verified);
            assert_eq!(waits, 2);
            assert_eq!(samples.next(), None);
        }
        for terminal in [SequenceUnavailable, SequenceChanged, PayloadMismatch, Verified] {
            let mut calls = 0;
            assert_eq!(retry_bound_read(|| { calls += 1; terminal }, || panic!("terminal observation must not retry")), terminal);
            assert_eq!(calls, 1);
        }
    }

    #[test]
    fn read_recovery_is_bounded_and_fails_closed() {
        use ClipboardHealth::*;
        let mut calls = 0;
        let mut waits = 0;
        assert_eq!(retry_bound_read(|| { calls += 1; Busy }, || waits += 1), Busy);
        assert_eq!((calls, waits), (5, 4));
        let mut samples = [Busy, SequenceChanged, Verified].into_iter();
        assert_eq!(retry_bound_read(|| samples.next().unwrap(), || {}), SequenceChanged);
        assert_eq!(samples.next(), Some(Verified));
    }

    // One sample per virtual second for 24 hours, with mixed fault injection.
    // This is a deterministic classifier fixture, NOT a Windows or live soak.
    #[test]
    fn virtual_day_preserves_original_sequence_and_distinguishes_faults() {
        let mut counts = [0u32; 6];
        for second in 0..86_400 {
            let (before, payload, after, expected) = match second % 6 {
                0 => (7, PayloadRead::Matches, 7, ClipboardHealth::Verified),
                1 => (7, PayloadRead::Busy, 7, ClipboardHealth::Busy),
                2 => (7, PayloadRead::Mismatch, 7, ClipboardHealth::PayloadMismatch),
                3 => (7, PayloadRead::Unavailable, 7, ClipboardHealth::PayloadUnavailable),
                4 => (7, PayloadRead::Matches, 8, ClipboardHealth::SequenceChanged),
                _ => (0, PayloadRead::Matches, 7, ClipboardHealth::SequenceUnavailable),
            };
            assert_eq!(ClipboardHealth::classify(7, before, payload, after), expected);
            counts[(second % 6) as usize] += 1;
        }
        assert_eq!(counts, [14_400; 6]);
    }
}
