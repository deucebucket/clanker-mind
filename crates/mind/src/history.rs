//! Bounded numerical context for the current conversation, isolated by participant.
use clanker_vadugwi::Vadugwi;
use std::collections::VecDeque;

#[derive(Clone, Default)]
pub(crate) struct History {
    n: u64,
    sums: [u64; 7],
    recent: VecDeque<Vadugwi>,
}

/// The participant's previous readings. Dropped on reset and restart.
#[derive(Default)]
pub struct Backdrop {
    /// Earlier user turns, excluding the current remark.
    pub count: u64,
    /// Average of the earlier readings.
    pub mean: Option<Vadugwi>,
    /// Up to eight most recent readings.
    pub recent: Vec<Vadugwi>,
    /// Topic cues from the earlier discussion, with fading influence.
    pub topic: Vec<(String, f64)>,
}
impl History {
    pub(crate) fn push(&mut self, reading: Vadugwi) {
        self.n += 1;
        for (sum, x) in self.sums.iter_mut().zip(reading.to_bytes()) {
            *sum += u64::from(x)
        }
        if self.recent.len() == 8 {
            self.recent.pop_front();
        }
        self.recent.push_back(reading)
    }
    pub(crate) fn before(&self, topic: Vec<(String, f64)>) -> Backdrop {
        Backdrop {
            count: self.n,
            mean: (self.n > 0)
                .then(|| Vadugwi::from_raw(&self.sums.map(|s| s as f64 / self.n as f64))),
            recent: self.recent.iter().copied().collect(),
            topic,
        }
    }
}
impl Backdrop {
    /// Illustrative affect for the graph. Current reading, recent history and
    /// whole-conversation mean have 6:3:1 influence. No effect on chat scores.
    pub fn tint(&self, current: Vadugwi) -> Vadugwi {
        let Some(mean) = self.mean else {
            return current;
        };
        let now = current.to_raw();
        let avg = mean.to_raw();
        Vadugwi::from_raw(&std::array::from_fn(|k| {
            let recent = self.recent.iter().map(|v| v.to_raw()[k]).sum::<f64>()
                / self.recent.len().max(1) as f64;
            0.6 * now[k] + 0.3 * recent + 0.1 * avg[k]
        }))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_turn_is_in_the_mean_but_recent_storage_stays_bounded() {
        let mut history = History::default();
        let mut rows = Vec::new();
        for k in 0usize..2048 {
            let v = Vadugwi::from_bytes(std::array::from_fn(|i| ((k * 7 + i * 13) % 256) as u8));
            let before = history.before(vec![]);
            assert_eq!(before.count, k as u64);
            assert_eq!(before.recent, rows[k.saturating_sub(8)..]);
            history.push(v);
            rows.push(v);
        }
        assert_eq!(
            history.before(vec![]).mean,
            Some(Vadugwi::from_raw(&[127.5; 7]))
        );
    }
}
