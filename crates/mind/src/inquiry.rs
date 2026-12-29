//! Read-only search for questions that could address an unresolved role.
//! A matching question is a candidate. No new wording is inserted into a reply.
use crate::{Mind, Reader};
use clanker_memory::{boundary, Boundary, Part};
use std::collections::BTreeSet;

/// Transient evidence. The anchors are individual content words.
pub struct Inquiry {
    /// Why there may be missing information.
    pub gap: &'static str,
    /// Whether this speaker has earlier conversational context.
    pub prior: bool,
    anchors: BTreeSet<String>,
}

impl<R: Reader> Mind<R> {
    /// Gather the evidence before hearing this turn, so it cannot supply its
    /// own missing history. Do not borrow another participant's conversation.
    pub fn inquiry(&self, who: &str, text: &str) -> Inquiry {
        let prior = self.is_talking_with(who);
        let mut anchors = BTreeSet::new();
        let mut reference = false;
        for sentence in text.split_inclusive(['.', '!', '?', ';']) {
            for word in self.memory().parse(sentence).words {
                match word.part {
                    Part::Thing | Part::Action | Part::Describer => {
                        anchors.insert(word.word);
                    }
                    Part::Other => reference = true,
                    _ => {}
                }
            }
        }
        let state = boundary(text);
        let gap = match state {
            Boundary::Open | Boundary::Closed if reference && anchors.is_empty() && !prior => {
                "reference"
            }
            _ => state.code(),
        };
        Inquiry {
            gap,
            prior,
            anchors,
        }
    }

    /// Measure overlap with interrogative drafts from the normal generator.
    /// No question is added to the generator or preferred by the chat scorer.
    pub fn question_overlap(&self, inquiry: &Inquiry, draft: &str) -> usize {
        if matches!(inquiry.gap, "empty" | "open" | "closed")
            || !draft.trim_end().ends_with('?')
            || boundary(draft) != Boundary::Closed
        {
            return 0;
        }
        let question = draft
            .trim_end_matches('?')
            .rsplit(['.', '!', '?'])
            .next()
            .unwrap_or("");
        let parsed = self.memory().parse(question);
        if !parsed.words.iter().any(|w| w.part == Part::Asker) {
            return 0;
        }
        parsed
            .words
            .iter()
            .filter(|w| inquiry.anchors.contains(&w.word))
            .map(|w| &w.word)
            .collect::<BTreeSet<_>>()
            .len()
    }
}

#[cfg(feature = "experimental-presence")]
impl crate::Presence {
    /// Inspect an unresolved actor request after the turn, using only the
    /// reported relation. Neither the proposed names nor a generated question
    /// become evidence. The generator and ranker remain unchanged.
    pub fn role_inquiry(&self) -> Option<Inquiry> {
        let r = self.role_receipt()?;
        let gap = match r.witnesses.len() {
            1 => return None,
            0 if r.revisions.iter().any(|s| s.resolved.is_none()) => "uncertain",
            0 => "withdrawn",
            _ => "conflict",
        };
        Some(Inquiry {
            gap,
            prior: true,
            anchors: BTreeSet::from([r.action.clone(), r.object.clone()]),
        })
    }
}
