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

impl Meanings {
    pub(super) fn observe(&mut self, text: &str) {
        self.turn += 1;
        self.latest.clear();
        if text.trim_end().ends_with('?') {
            return;
        }
        let words: BTreeSet<_> = tokenize(text).collect();
        // A new statement about this term could correct it. Suspend the
        // earlier evidence until a person reviews the new use.
        self.accepted.retain(|term, _| !words.contains(term));
        if crate::boundary(text) == crate::Boundary::Closed
            && !text.contains('?')
            && sentences(text.trim()).count() == 1
        {
            self.latest = words;
        }
    }

    pub(in crate::store) fn evidence(&self, question: &str) -> Option<(u64, &BTreeSet<String>)> {
        if !question.trim_end().ends_with('?') {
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
            if self
                .accepted
                .get(term)
                .is_none_or(|(source, _)| *source != turn)
            {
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
