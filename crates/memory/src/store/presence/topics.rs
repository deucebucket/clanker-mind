//! Visitor-only topic relations. A word associated with a referent is a
//! search cue for a specific request, never a fact or a suggested reply.
use super::{states::scope, *};

#[derive(Default)]
pub(super) struct Topics {
    turn: u64,
    withheld: BTreeSet<String>,
    // Ambiguous keys stay suspended until an explicit correction.
    by_head: BTreeMap<String, Option<(String, u64)>>,
}

fn content(w: &str) -> bool {
    w.chars().all(char::is_alphabetic)
        && crate::tagger::closed(w).is_none()
        && !crate::web::is_small(w)
}

fn plain(text: &str) -> Option<String> {
    let (visible, quotes) = scope::scan(text)?;
    if !quotes.is_empty() || visible.contains(['(', ')', ':', ';', '—']) {
        return None;
    }
    Some(visible.to_lowercase().replace('’', "'"))
}

impl Topics {
    pub(super) fn observe(&mut self, text: &str) {
        self.turn += 1;
        let Some(visible) = plain(text) else { return };
        // A quote frame or hypothesis can govern the next sentence.
        // Suspended claims are not automatically restored on a later turn.
        let mut framed = false;
        for line in sentences(&visible) {
            let line = line.trim();
            let words = line
                .trim_end_matches(['.', '!', '?'])
                .split_whitespace()
                .map(|w| w.trim_end_matches(','))
                .collect::<Vec<_>>();
            let retracts = super::states::disputes_event(&words);
            if !retracts && super::states::introduces_other_frame(&words) {
                framed = true;
            }
            if framed {
                continue;
            }
            if let Some((name, allow)) =
                super::states::topic_permission(&words, line.ends_with('?'))
            {
                if matches!(name.as_str(), "this" | "it" | "that") {
                    for (head, value) in &self.by_head {
                        if !allow && value.as_ref().is_some_and(|(_, n)| self.turn - n <= 1) {
                            self.withheld.insert(head.clone());
                        }
                    }
                } else if allow {
                    self.withheld.remove(&name);
                } else {
                    self.withheld.insert(name);
                }
                continue;
            }
            if !line.ends_with(['.', '!']) {
                continue;
            }
            if retracts {
                // A deictic withdrawal attaches only to the current or
                // immediately preceding source. Never search through the
                // remaining keys for another answer to the same question.
                for value in self.by_head.values_mut() {
                    if value.as_ref().is_some_and(|(_, n)| self.turn - n <= 1) {
                        *value = None;
                    }
                }
                continue;
            }
            if let ["the" | "my" | "that", head, "is" | "was", "not", "about", value]
            | ["the" | "my" | "that", head, "isn't" | "wasn't", "about", value] =
                words.as_slice()
            {
                if let Some(current) = self.by_head.get_mut(*head) {
                    if current.as_ref().is_some_and(|(topic, _)| topic == value) {
                        *current = None;
                    }
                }
                continue;
            }
            let Some((last, prefix)) = words.split_last() else {
                continue;
            };
            let Some(stem) = prefix.strip_suffix(&["about"]) else {
                continue;
            };
            let copula = matches!(stem.last(), Some(&"is" | &"was"));
            let stem = match stem {
                [stem @ .., "is" | "was"] => stem,
                other => other,
            };
            let [before @ .., "a" | "an" | "the" | "my", head] = stem else {
                continue;
            };
            if !content(head) || !content(last) {
                continue;
            }
            let correction = matches!(before.first(), Some(&"actually" | &"correction"));
            let before = if correction { &before[1..] } else { before };
            // Restrict attribution to a direct assertion or a first-person
            // encounter with an object. No imagined or reported encounters.
            let before = match before {
                ["hi" | "hey" | "hello", tail @ ..] => tail,
                other => other,
            };
            let encounter = match before {
                ["i", "also" | "just", action] | ["i", action] => matches!(
                    *action,
                    "read"
                        | "saw"
                        | "heard"
                        | "watched"
                        | "found"
                        | "wrote"
                        | "mentioned"
                        | "have"
                        | "had"
                        | "finished"
                        | "started"
                        | "bought"
                ),
                ["i'm", "looking", "at"] | ["i'm", "reading" | "watching" | "writing"] => true,
                _ => false,
            };
            if !(if copula { before.is_empty() } else { encounter }) {
                continue;
            }
            let slot = self.by_head.entry((*head).to_owned());
            let report = Some(((*last).to_owned(), self.turn));
            slot.and_modify(|old| {
                if correction || old.as_ref().is_some_and(|(v, _)| v == last) {
                    *old = report.clone();
                } else {
                    *old = None;
                }
            })
            .or_insert(report);
        }
    }

    pub(super) fn requested(&self, question: &str) -> Option<(&str, u64)> {
        let q = plain(question)?;
        let words = q
            .trim()
            .strip_suffix('?')?
            .split_whitespace()
            .collect::<Vec<_>>();
        let ["what", "is" | "was", "the" | "my" | "that", head, relative @ .., "about"] =
            words.as_slice()
        else {
            return None;
        };
        if !matches!(relative, [] | ["i", "mentioned" | "described"]) {
            return None;
        }
        let (word, turn) = self.by_head.get(*head)?.as_ref()?;
        if self.withheld.contains(*head) || self.withheld.contains(word) {
            return None;
        }
        Some((word, *turn))
    }
}

impl Local {
    /// Enable the experimental relation reader only on a frozen bank.
    pub fn track_topics(&mut self) {
        assert!(self.frozen);
        self.topics = Some(Topics::default());
    }
    /// Compare one additional search seed on a supported request.
    pub fn focus_topic(&mut self) {
        assert!(self.frozen && self.topics.is_some());
        self.focus_topic = true;
    }
    /// Use an existing seed slot instead of expanding the search.
    pub fn reserve_topic(&mut self) {
        self.focus_topic();
        self.reserve_topic = true;
    }
    /// Return an observed topic and the visitor turn it came from.
    pub fn prior_topic(&self, text: &str) -> Option<(&str, u64)> {
        self.topics.as_ref()?.requested(text)
    }
}
