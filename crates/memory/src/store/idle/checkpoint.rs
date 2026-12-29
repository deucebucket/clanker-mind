//! Experimental handoff between workers on the same bank and turn epoch.
//! Only graph references and cue times. No generated language or journal.
use super::{IdleCycle, MemoryStore, CUES};

impl IdleCycle {
    /// Serialize attention for a controlled restart. The caller owns the
    /// tick and quiet clock and must invalidate this on conversation.
    pub fn attention(&self, store: &MemoryStore) -> Option<Vec<u64>> {
        let graph = &store.all.company;
        let mut data = vec![
            if self.public_trial { 2 } else { 1 },
            self.visited.len() as u64,
            self.bridges.len() as u64,
            self.tip.is_some() as u64,
            self.last_dream.is_some() as u64,
        ];
        for word in &self.visited {
            data.push(graph.cue_key(word)?);
        }
        for (word, time) in self.bridges.iter().chain(self.tip.iter()) {
            data.extend([graph.cue_key(word)?, *time]);
        }
        if let Some(word) = &self.last_dream {
            data.push(graph.cue_key(word)?);
        }
        Some(data)
    }

    /// Reject a partial or incompatible handoff as a unit.
    pub fn resume_attention(store: &MemoryStore, data: &[u64], now: u64) -> Option<Self> {
        let &[version @ (1 | 2), visits, bridges, tip, dream, ref tail @ ..] = data else {
            return None;
        };
        if visits > CUES as u64
            || bridges > CUES as u64
            || tip > 1
            || dream > 1
            || tail.len() as u64 != visits + 2 * (bridges + tip) + dream
        {
            return None;
        }
        let mut it = tail.iter().copied();
        let word = |key| store.all.company.cue_word(key, &store.fresh.company);
        let mut cycle = Self {
            public_trial: version == 2,
            ..Self::default()
        };
        for _ in 0..visits {
            let visited = word(it.next()?)?;
            if cycle.visited.contains(&visited) {
                return None;
            }
            cycle.visited.push_back(visited);
        }
        for i in 0..bridges + tip {
            let cue = word(it.next()?)?;
            let at = it.next()?;
            if at > now {
                return None;
            }
            if i < bridges {
                cycle.bridges.push_back((cue, at));
            } else {
                if cycle.visited.back()? != &cue {
                    return None;
                }
                cycle.tip = Some((cue, at));
            }
        }
        if dream == 1 {
            cycle.last_dream = Some(word(it.next()?)?);
        }
        Some(cycle)
    }
}
