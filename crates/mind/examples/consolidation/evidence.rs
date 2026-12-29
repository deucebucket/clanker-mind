//! Experimental association weights kept apart from the word store.
//! A hypothesis can only come from a graph walk with converging paths.
//! A correction requires an observed, attributable preference on one event.
use clanker_memory::IdleOutput;
use std::collections::{BTreeMap, BTreeSet};

const CAP: usize = 8192;
const MAX_FEEDBACK: usize = 64;
const LIMIT: f64 = 0.25;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Pair(pub String, pub String);

#[derive(Debug, Clone, PartialEq)]
pub(super) struct Link {
    pub bridge: String,
    pub counts: [u32; 2],
    pub support: f64,
    pub dream: bool,
    // Keyed by the original decision, never by how often it was reviewed.
    observations: BTreeMap<u64, bool>,
    // Votes whose decision ids have aged out of the correction window. They
    // still contribute to weight; only their per-id correction handle is gone.
    // Archived [unsupported, supported] decisions.
    archived: [u64; 2],
}

impl Link {
    pub fn weight(&self) -> f64 {
        // The prior has half the mass of one explicit observation. Absence
        // of a preference is not negative feedback. Each miss reduces the
        // weight, never creates evidence for the opposite proposition.
        let prior = self.support / (1.0 + self.support);
        let positive = self.archived[1] + self.observations.values().filter(|v| **v).count() as u64;
        let total = self.archived.iter().sum::<u64>() + self.observations.len() as u64;
        LIMIT * (0.5 * prior + positive as f64) / (2.0 + total as f64)
    }
}

#[derive(Default, Clone, Debug, PartialEq)]
pub(super) struct Bank {
    pub links: BTreeMap<Pair, Link>,
    // One decision can affect at most one distinguishable association.
    edits: BTreeMap<u64, Pair>,
    retired: u64,
}

#[derive(Debug, PartialEq)]
pub(super) struct Change {
    pub pair: Pair,
    pub before: f64,
    pub after: f64,
    pub supported: bool,
}

impl Bank {
    pub fn consider(&mut self, event: &IdleOutput) {
        let r = &event.thought;
        let [source, via, target] = r.path.as_slice() else {
            return;
        };
        if r.inferred == 0
            || !r.strength.is_finite()
            || r.strength <= 0.0
            || source == target
            || source == via
            || target == via
            || event.links.contains(&0)
            || self.links.len() >= CAP
        {
            return;
        }
        // Freeze the first proposal. Sampling the same route again cannot
        // inflate either confidence or the number of observations.
        self.links
            .entry(Pair(source.clone(), target.clone()))
            .or_insert_with(|| Link {
                bridge: via.clone(),
                counts: event.links,
                support: r.strength,
                dream: event.dreaming,
                observations: BTreeMap::new(),
                archived: [0; 2],
            });
    }

    pub fn matches(&self, cue: &BTreeSet<String>, candidate: &BTreeSet<String>) -> BTreeSet<Pair> {
        let mut result = BTreeSet::new();
        for source in cue {
            for target in candidate.difference(cue) {
                let pair = Pair(source.clone(), target.clone());
                if self.links.contains_key(&pair) {
                    result.insert(pair);
                }
            }
        }
        result
    }

    pub fn influence(&self, matched: &BTreeSet<Pair>) -> f64 {
        matched
            .iter()
            .filter_map(|p| self.links.get(p))
            .map(Link::weight)
            .fold(0.0, f64::max)
    }

    // These sets identify the links used by the two drafts at decision time.
    // A shared link or several competing differences cannot assign credit.
    pub fn review(
        &mut self,
        id: u64,
        preferred: &BTreeSet<Pair>,
        other: &BTreeSet<Pair>,
    ) -> Option<Change> {
        if id <= self.retired {
            return None;
        }
        let mut different = preferred.symmetric_difference(other);
        let pair = different.next()?;
        if different.next().is_some() || !self.links.contains_key(pair) {
            return None;
        }
        let unique_weight = self.links.get(pair)?.weight();
        let shared_max = preferred
            .intersection(other)
            .filter_map(|shared| self.links.get(shared))
            .map(Link::weight)
            .fold(0.0, f64::max);
        // A shared association can explain both drafts. If it is at least as
        // influential as the sole difference, the choice cannot be assigned
        // cleanly to that difference.
        if shared_max >= unique_weight {
            return None;
        }
        if self.edits.get(&id).is_some_and(|old| old != pair) {
            return None;
        }
        let supported = preferred.contains(pair);
        let link = self.links.get_mut(pair)?;
        if link.observations.get(&id) == Some(&supported) {
            return None;
        }
        let before = link.weight();
        link.observations.insert(id, supported);
        self.edits.insert(id, pair.clone());
        // Bounded observation window. Ignore replay of retired events.
        if self.edits.len() > MAX_FEEDBACK {
            let (old, which) = self.edits.pop_first()?;
            self.retired = old;
            let retired_vote = self.links.get_mut(&which)?.observations.remove(&old)?;
            self.links.get_mut(&which)?.archived[usize::from(retired_vote)] += 1;
        }
        let after = self.links.get(pair)?.weight();
        Some(Change {
            pair: pair.clone(),
            before,
            after,
            supported,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clanker_memory::{Origin, Reflection};
    fn event(t: &str) -> IdleOutput {
        event_with(t, 1.5)
    }
    fn event_with(t: &str, strength: f64) -> IdleOutput {
        IdleOutput {
            thought: Reflection {
                path: vec!["a".into(), "b".into(), t.into()],
                inferred: 2,
                strength,
                ..Default::default()
            },
            origin: Origin::Revisit,
            dreaming: true,
            prior_at: 0,
            links: [4, 5],
            orders: vec![],
            triples: None,
        }
    }

    #[test]
    fn speculation_is_never_new_evidence() {
        let mut bank = Bank::default();
        for value in [0., -1., f64::NAN, f64::INFINITY] {
            let mut e = event("z");
            e.thought.strength = value;
            bank.consider(&e);
        }
        let mut unsupported = event("z");
        unsupported.thought.inferred = 0;
        bank.consider(&unsupported);
        bank.consider(&event("a"));
        assert!(bank.links.is_empty());
        bank.consider(&event("c"));
        let initial = bank.clone();
        for _ in 0..10000 {
            bank.consider(&event("c"));
        }
        assert_eq!(bank, initial);
    }

    #[test]
    fn correct_an_error_and_a_mistaken_correction() {
        let mut bank = Bank::default();
        bank.consider(&event("c"));
        bank.consider(&event("d"));
        let a = BTreeSet::from([Pair("a".into(), "c".into())]);
        let b = BTreeSet::from([Pair("a".into(), "d".into())]);
        let none = BTreeSet::new();
        let other = bank.influence(&b);
        let first = bank.influence(&a);
        assert!(bank.review(1, &a, &a).is_none());
        assert!(bank.review(1, &a, &b).is_none());
        let miss = bank.review(1, &none, &a).unwrap();
        assert!(miss.after < first);
        assert!(bank.review(1, &none, &a).is_none());
        assert!(bank.review(1, &b, &none).is_none());
        bank.consider(&event("c"));
        assert_eq!(bank.influence(&a), miss.after);
        let revision = bank.review(1, &a, &none).unwrap();
        assert!(revision.after > first);
        assert_eq!(bank.influence(&b), other);
        for id in 2..500 {
            bank.review(id, &none, &a).unwrap();
        }
        assert_eq!(bank.edits.len(), MAX_FEEDBACK);
        assert!(bank.review(1, &a, &none).is_none());
        assert!(bank.influence(&a) < first);
        for id in 500..600 {
            bank.review(id, &a, &none).unwrap();
        }
        assert!(bank.influence(&a) > first && bank.influence(&a) < LIMIT);
    }

    #[test]
    fn retired_votes_keep_weight_and_do_not_erase_unrelated_links() {
        let mut bank = Bank::default();
        bank.consider(&event("c"));
        bank.consider(&event("d"));
        let a = BTreeSet::from([Pair("a".into(), "c".into())]);
        let b = BTreeSet::from([Pair("a".into(), "d".into())]);
        assert!(bank.review(1, &a, &BTreeSet::new()).unwrap().supported);
        assert!(bank.review(2, &b, &BTreeSet::new()).unwrap().supported);

        for id in 3..=65 {
            bank.review(id, &BTreeSet::new(), &a).unwrap();
        }
        let pair_a = Pair("a".into(), "c".into());
        assert_eq!(bank.links[&pair_a].archived, [0, 1]);
        let correction = bank.review(3, &a, &BTreeSet::new()).unwrap();
        assert!(correction.supported);
        let after_a_retirement = bank.influence(&a);
        assert!(after_a_retirement > 0.0);
        assert!(bank.review(1, &BTreeSet::new(), &a).is_none());

        let pair_b = Pair("a".into(), "d".into());
        let before_b_retirement = bank.influence(&b);
        bank.review(66, &BTreeSet::new(), &a).unwrap();
        assert_eq!(bank.links[&pair_b].archived, [0, 1]);
        assert_eq!(bank.influence(&b), before_b_retirement);
        assert_eq!(bank.edits.len(), MAX_FEEDBACK);
    }

    #[test]
    fn shared_max_influence_makes_difference_unattributable() {
        let mut bank = Bank::default();
        bank.consider(&event_with("c", 0.1));
        bank.consider(&event_with("d", 2.0));
        let unique = Pair("a".into(), "c".into());
        let shared = Pair("a".into(), "d".into());
        let preferred = BTreeSet::from([unique.clone(), shared.clone()]);
        let other = BTreeSet::from([shared.clone()]);
        assert!(bank.links[&shared].weight() > bank.links[&unique].weight());
        assert!(bank.review(1, &preferred, &other).is_none());
        assert!(bank.links[&unique].observations.is_empty());
        assert!(bank.edits.is_empty());

        let mut clear = Bank::default();
        clear.consider(&event_with("c", 2.0));
        clear.consider(&event_with("d", 0.1));
        let preferred = BTreeSet::from([unique, shared.clone()]);
        let other = BTreeSet::from([shared]);
        assert!(clear.review(1, &preferred, &other).is_some());
    }
}
