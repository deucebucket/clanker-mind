//! Explicit review of a term in the most recent visitor statement. The
//! unordered evidence is useful for search only, never for filling facts.
use super::*;

#[derive(Default)]
pub(in crate::store) struct Meanings {
    turn: u64,
    latest: BTreeSet<String>,
    accepted: BTreeMap<String, (u64, BTreeSet<String>)>,
    revisions: BTreeMap<String, u64>,
}

// The review signal is explicit. Even so, suppress ambiguous surfaces
// rather than strip punctuation or a negation and expose stale evidence.
fn single_affirmative(text: &str) -> bool {
    crate::boundary(text) == crate::Boundary::Closed
        && sentences(text.trim()).count() == 1
        && !text.contains(['"', '“', '”', '‘', '\n'])
        && !text
            .split(|c: char| !c.is_alphanumeric() && c != '\'' && c != '’')
            .any(|s| {
                let word = s.replace('’', "'").to_lowercase();
                crate::tagger::closed(&word) == Some(Part::Not)
                    || word.ends_with("n't")
                    || word.starts_with('\'')
                    || word.ends_with('\'')
            })
}

impl Meanings {
    pub(super) fn observe(&mut self, text: &str) {
        self.turn += 1;
        self.latest.clear();
        let eligible = single_affirmative(text);
        if eligible && text.trim_end().ends_with('?') {
            return;
        }
        let words: BTreeSet<_> = tokenize(text).collect();
        // A new statement about this term could correct it. Suspend the
        // earlier evidence until a person reviews the new use.
        self.accepted.retain(|term, _| !words.contains(term));
        if eligible && !text.contains('?') {
            self.latest = words;
        }
    }

    pub(in crate::store) fn evidence(&self, question: &str) -> Option<(u64, &BTreeSet<String>)> {
        if !question.trim_end().ends_with('?') || !single_affirmative(question) {
            return None;
        }
        let mentioned: BTreeSet<_> = tokenize(question).collect();
        let mut matches = mentioned.iter().filter_map(|word| self.accepted.get(word));
        let (turn, words) = matches.next()?;
        matches.next().is_none().then_some((*turn, words))
    }

    fn review(&mut self, term: &str, turn: u64, revision: u64, accept: bool) -> bool {
        if term.is_empty()
            || !term.chars().all(char::is_alphabetic)
            || revision <= self.revisions.get(term).copied().unwrap_or_default()
        {
            return false;
        }
        if accept {
            if self.turn != turn || !self.latest.contains(term) || self.latest.len() < 2 {
                return false;
            }
            let mut words = self.latest.clone();
            words.remove(term);
            self.accepted.insert(term.into(), (turn, words));
        } else {
            // Record a rejection even if it arrives before an older
            // approval of this turn. Never withdraw a different use.
            let current = self.accepted.get(term).map_or_else(
                || self.turn == turn && self.latest.contains(term),
                |(source, _)| *source == turn,
            );
            if !current {
                return false;
            }
            self.accepted.remove(term);
        }
        self.revisions.insert(term.into(), revision);
        true
    }
}

impl Local {
    /// Start the isolated, conversation-only review experiment.
    pub fn track_meanings(&mut self) {
        self.meanings.get_or_insert_with(Meanings::default);
    }
    /// Explicit operator feedback. Never interpret visitor text as a command.
    pub fn review_meaning(&mut self, term: &str, turn: u64, revision: u64, accept: bool) -> bool {
        self.meanings
            .as_mut()
            .is_some_and(|m| m.review(term, turn, revision, accept))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn review_is_local_unordered_and_independent_of_repetition() {
        let mut a = Meanings::default();
        let mut b = Meanings::default();
        let mut c = Meanings::default();
        a.observe("Velna means copper thread.");
        b.observe("Thread means velna copper copper.");
        c.observe("Velna means copper thread.");
        let q = "What does Velna mean?";
        assert!(a.evidence(q).is_none());
        for m in [&mut a, &mut b] {
            assert!(m.review("velna", 1, 1, true));
            assert!(!m.review("velna", 1, 1, true));
            for _ in 0..256 {
                m.observe("The weather looks good today.");
            }
            let (turn, terms) = m.evidence(q).unwrap();
            assert_eq!(turn, 1);
            assert!(terms.contains("copper") && terms.contains("thread"));
            assert!(!terms.contains("velna"));
            assert!(m.evidence("What does that mean?").is_none());
            assert!(m.evidence("What does velnax mean?").is_none());
            assert!(m.evidence("I have a velna.").is_none());
        }
        assert_eq!(a.evidence(q), b.evidence(q));
        assert!(c.evidence(q).is_none());
        assert!(a.review("velna", 1, 2, false));
        assert!(a.evidence(q).is_none());
        assert!(b.evidence(q).is_some());
    }

    #[test]
    fn current_turn_and_revision_are_both_required() {
        let mut m = Meanings::default();
        m.observe("Morvis means a quiet room.");
        for invalid in ["", "Morvis", "quiet room", "missing", "morvis!"] {
            assert!(!m.review(invalid, 1, 1, true));
        }
        assert!(!m.review("morvis", 0, 1, true));
        assert!(!m.review("morvis", 1, 0, true));
        assert!(m.review("morvis", 1, 2, false));
        assert!(!m.review("morvis", 1, 1, true));
        assert!(m.review("morvis", 1, 3, true));
        m.observe("Morvis means a loud whistle.");
        let q = "What is a morvis?";
        assert!(m.evidence(q).is_none());
        assert!(!m.review("morvis", 1, 4, true));
        assert!(m.review("morvis", 2, 4, true));
        assert!(!m.review("morvis", 1, 5, false));
        let (turn, terms) = m.evidence(q).unwrap();
        assert_eq!(turn, 2);
        assert!(terms.contains("whistle") && !terms.contains("room"));
        m.observe("A pinlar means a wooden pin.");
        assert!(m.review("pinlar", 3, 1, true));
        assert!(m.evidence("Compare pinlar and morvis?").is_none());
        assert!(m.evidence("Morvis or morvis?").is_some());
        m.observe("Morvis is wrong. What does morvis mean?");
        assert!(m.evidence(q).is_none());
        assert!(m.evidence("What is pinlar?").is_some());
    }

    #[test]
    fn rejected_surfaces_neither_supply_nor_retrieve_a_meaning() {
        for text in [
            "Seldra means a copper",
            "Seldra means a copper...",
            "Seldra means a piece of.",
            "Seldra means a copper wire?",
            "Seldra means a wire. I take it back.",
            "Seldra does not mean wire.",
            "Seldra doesn’t mean wire.",
            "Seldra never means wire.",
            "The note says “seldra means wire”.",
            "Someone said 'seldra means wire'.",
            "I read \"seldra means wire\".",
            "Seldra means wire; she disagrees.",
        ] {
            let mut m = Meanings::default();
            m.observe(text);
            assert!(!m.review("seldra", 1, 1, true), "{text}");
        }
        let mut m = Meanings::default();
        m.observe("Seldra means copper wire.");
        assert!(m.review("seldra", 1, 1, true));
        for q in [
            "Seldra isn't wire?",
            "Seldra is wrong. What is seldra?",
            "What does “seldra” mean?",
            "What is seldra…?",
            "Seldra? Really?",
        ] {
            assert!(m.evidence(q).is_none(), "{q}");
        }
    }
}

#[cfg(test)]
mod histories {
    use super::*;

    #[test]
    fn overlapping_local_terms_never_enter_shared_review_or_cross_conversations() {
        let mut left = Local::default();
        let mut right = Local::default();
        let weights = Weights::default();
        for local in [&mut left, &mut right] {
            local.freeze_weights();
            local.track_meanings();
        }
        let source = |local: &Local, query: &str| {
            local
                .meanings
                .as_ref()
                .unwrap()
                .evidence(query)
                .map(|(turn, words)| (turn, words.clone()))
        };
        let mut shared = DreamBank::default();
        for n in 0..128u64 {
            let first = char::from(b'a' + (n / 16) as u8);
            let last = char::from(b'a' + (n % 16) as u8);
            let label = format!("zyl{first}{last}");
            let query = format!("What is a {label}?");
            for (local, word) in [(&mut left, "glass"), (&mut right, "steel")] {
                local.learn(
                    &format!("A {label} is a {word} wheel."),
                    Vadugwi::NEUTRAL,
                    &weights,
                );
                local.track_meanings();
                assert!(local.review_meaning(&label, n + 1, 1, true));
                assert!(!local.review(&mut shared, "reviewer", &label, word));
                assert_eq!(shared.support(&label, word), 0);
            }
            assert!(source(&left, &query).unwrap().1.contains("glass"));
            assert!(source(&right, &query).unwrap().1.contains("steel"));
        }
        for n in 0..128u64 {
            let first = char::from(b'a' + (n / 16) as u8);
            let last = char::from(b'a' + (n % 16) as u8);
            let label = format!("zyl{first}{last}");
            let query = format!("What is a {label}?");
            for (local, here, there) in [(&left, "glass", "steel"), (&right, "steel", "glass")] {
                let (turn, words) = source(local, &query).unwrap();
                assert_eq!(turn, n + 1);
                assert!(words.contains(here) && !words.contains(there));
                assert!(local.fact(&label).is_none());
            }
            assert!(left.review_meaning(&label, n + 1, 2, false));
            assert!(!left.review_meaning(&label, n + 1, 1, true));
            assert!(source(&left, &query).is_none());
            assert!(source(&right, &query).is_some());
        }
        assert!(shared.reviewed.is_empty());
    }
}
