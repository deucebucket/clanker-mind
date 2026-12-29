//! What the participant explicitly reported, independent of the mind's mood.
//! One participant per Local. Never infer a cause from another turn.
use super::*;

/// A single reported predicate and its source. A denial does not imply the opposite.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StateReport {
    /// User turn in this presence, starting at one.
    pub turn: u64,
    /// Single word with evidence in distinct predicate contexts.
    pub predicate: String,
    /// Explicit negation of this predicate.
    pub negated: bool,
    /// Speaker-side reading at the report, before smoothing.
    pub felt: Vadugwi,
}

#[derive(Default)]
pub(in crate::store) struct Reports {
    pub enabled: bool,
    turn: u64,
    last: Option<StateReport>,
    pub answer: Option<StateReport>,
}

fn recall_request(text: &str) -> bool {
    let Some(body) = text.trim().strip_suffix('?') else {
        return false;
    };
    if !body.chars().all(|c| c.is_alphabetic() || c.is_whitespace()) {
        return false;
    }
    let words = body.to_lowercase();
    let terms = words.split_whitespace().collect::<Vec<_>>();
    // Both the reporter and the subject of the embedded state must be
    // the speaker. A request for an inference or cause cannot use this route.
    let ["how", "did", "i", verb, rest @ ..] = terms.as_slice() else {
        return false;
    };
    let clause = match (*verb, rest) {
        ("say" | "report" | "mention", tail) => tail,
        ("tell", ["you", tail @ ..]) => tail,
        _ => return false,
    };
    let clause = clause.strip_prefix(&["that"]).unwrap_or(clause);
    matches!(
        clause,
        ["i", "felt" | "feel"] | ["i", "was" | "am", "feeling"]
    )
}

impl Reports {
    pub(super) fn lookup(&self, text: &str) -> Option<&StateReport> {
        self.last
            .as_ref()
            .filter(|_| self.enabled && recall_request(text))
    }
    pub(in crate::store) fn observe(&mut self, text: &str, reading: &Reading, base: &Weights) {
        if !self.enabled {
            return;
        }
        self.turn += 1;
        self.answer = self.lookup(text).cloned();
        if self.answer.is_some() {
            return;
        }
        let raw = text.trim().replace('’', "'").to_lowercase();
        if raw.ends_with('?') {
            return;
        }
        if self.last.as_ref().is_some_and(|r| r.turn + 1 == self.turn)
            && crate::boundary(text) == crate::Boundary::Closed
            && super::roles::qualifies_previous(text, &tag(text, &base.kinds))
        {
            self.last = None;
            return;
        }
        let words = raw
            .trim_end_matches(['.', '!'])
            .split_whitespace()
            .collect::<Vec<_>>();
        let body = match words.as_slice() {
            ["i'm", tail @ ..] | ["i", "feel" | "am", tail @ ..] => tail,
            _ => return,
        };
        // Do not let an unparsed newer state silently expose an older one.
        self.last = None;
        if !raw.ends_with(['.', '!'])
            || raw.ends_with("..")
            || !words[1..]
                .iter()
                .all(|w| w.chars().all(char::is_alphabetic))
            || crate::boundary(text) != crate::Boundary::Closed
        {
            return;
        }
        let (negated, word) = match body {
            [word] => (false, *word),
            ["not", word] => (true, *word),
            _ => return,
        };
        let Some(head) = reading.words.last() else {
            return;
        };
        if head.class != Class::Emotional || head.word != word || !base.voice.state_candidate(word)
        {
            return;
        }
        self.last = Some(StateReport {
            turn: self.turn,
            predicate: word.into(),
            negated,
            felt: reading.felt,
        });
    }
}
impl Local {
    /// Enable explicit report recall in a disposable chat only.
    pub fn enable_reports(&mut self) {
        self.reports.enabled = true;
    }
    /// Evidence matching the most recent question only.
    pub fn state_report(&self) -> Option<&StateReport> {
        self.reports.answer.as_ref()
    }
}
impl MemoryStore {
    pub(in crate::store) fn requested_state(&self, text: &str) -> Option<&StateReport> {
        self.local.as_ref()?.reports.lookup(text)
    }
}

impl MemoryStore {
    /// Offline reachability check. Never send these unverified strings.
    pub fn report_paths(&self, report: &StateReport) -> Vec<(f64, String)> {
        let pull = HashMap::new();
        let moment = Moment {
            text: "",
            felt: report.felt,
            earlier: None,
            pull: &pull,
            own_name: None,
            names: &self.all.names,
        };
        self.all.voice.report_paths(&moment, report)
    }
}
