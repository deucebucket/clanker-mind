//! Directional evidence from other words occupying a neighbor's open slot.
//! The bank supplies all counts. No test labels or utterances are retained.
use super::{Token, Voice, FIRST_WORD};
use crate::{Kinds, Part};

type Counts = [f64; 2];

/// Derived from a single frozen bank. Rebuild after changing the bank.
pub struct SlotEvidence<'a> {
    voice: &'a Voice,
    table: &'a SlotTable,
}

pub(crate) struct SlotTable {
    after: Vec<Counts>,
    before: Vec<Counts>,
    votes: Vec<Counts>,
    base: Counts,
}

fn add(to: &mut Counts, vote: Counts, weight: f64) {
    for (v, x) in to.iter_mut().zip(vote) {
        *v += x * weight;
    }
}

impl Voice {
    // Count distinct noun heads following an article and this word.
    // Repeating one collocation can never make the slot productive.
    pub(crate) fn modifier_heads(&self, word: &str, kinds: &Kinds) -> usize {
        let Some(&id) = self.ids.get(word) else {
            return 0;
        };
        let mut heads = std::collections::BTreeSet::new();
        for article in ["the", "a", "an"] {
            let Some(&a) = self.ids.get(article) else {
                continue;
            };
            let Some(edges) = self.two.get(&(a, id)) else {
                continue;
            };
            for &next in edges.next.keys().filter(|&&t| t >= FIRST_WORD) {
                let evidence = kinds.could_be(&self.words[next as usize]);
                if let Some(&(Part::Thing, n)) = evidence.first() {
                    if n >= 2 && evidence.get(1).is_none_or(|v| v.1 < n) {
                        heads.insert(next);
                    }
                }
            }
        }
        heads.len()
    }

    pub(crate) fn slot_evidence(&self, kinds: &Kinds) -> SlotEvidence<'_> {
        SlotEvidence {
            voice: self,
            table: self.slots.get_or_init(|| self.build_slots(kinds)),
        }
    }

    pub(crate) fn invalidate_slots(&mut self) {
        if self.slots.get().is_some() {
            self.slots.take();
        }
    }

    fn build_slots(&self, kinds: &Kinds) -> SlotTable {
        let n = self.words.len();
        let mut slots = SlotTable {
            after: vec![[0.; 2]; n],
            before: vec![[0.; 2]; n],
            votes: vec![[0.; 2]; n],
            base: [0.; 2],
        };
        for (i, word) in self.words.iter().enumerate().skip(FIRST_WORD as usize) {
            let mut votes = [0.; 2];
            let mut total = 1.;
            for (part, count) in kinds.could_be(word) {
                total += f64::from(count);
                match part {
                    Part::Thing => votes[0] = f64::from(count),
                    Part::Action => votes[1] = f64::from(count),
                    _ => {}
                }
            }
            slots.votes[i] = votes.map(|x| x / total);
        }
        // Token order keeps floating point summation reproducible.
        for a in 0..n {
            let Some(next) = self.one.get(&(a as Token)) else {
                continue;
            };
            for (&b, step) in &next.next {
                let b = b as usize;
                let weight = f64::from(step.count).sqrt();
                add(&mut slots.after[a], slots.votes[b], weight);
                add(&mut slots.before[b], slots.votes[a], weight);
                add(&mut slots.base, slots.votes[b], weight);
            }
        }
        slots
    }
}

impl SlotEvidence<'_> {
    /// Log odds favoring a noun for the left and right neighbors respectively.
    pub fn odds(&self, word: &str, left: Option<&str>, right: Option<&str>) -> [f64; 2] {
        let slots = self.table;
        let target = self.voice.ids.get(word).copied();
        let direction = |neighbor: Option<&str>, after: bool| {
            let Some(&id) = neighbor.and_then(|s| self.voice.ids.get(s)) else {
                return 0.;
            };
            let mut counts = if after {
                slots.after[id as usize]
            } else {
                slots.before[id as usize]
            };
            // Remove this word's own edge so its dominant dictionary use
            // cannot vote for itself in both positions.
            if let Some(t) = target {
                let (a, b) = if after { (id, t) } else { (t, id) };
                if let Some(step) = self.voice.one.get(&a).and_then(|f| f.next.get(&b)) {
                    add(
                        &mut counts,
                        slots.votes[t as usize],
                        -f64::from(step.count).sqrt(),
                    );
                }
            }
            let prior = (slots.base[0] + 1.) / (slots.base[0] + slots.base[1] + 2.);
            ((counts[0].max(0.) + prior) / prior).ln()
                - ((counts[1].max(0.) + 1. - prior) / (1. - prior)).ln()
        };
        [direction(left, true), direction(right, false)]
    }
}
