//! Volatile index for explicitly experienced states. Evidence enters here
//! only after the ordinary speaker, scope and learned predicate checks.
use super::*;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Event {
    past: bool,
    relation: Option<String>,
    terms: BTreeSet<String>,
    // A positional check prevents reversed participants from matching
    // just because the two events have the same content vocabulary.
    order: u64,
    first: String,
    last: String,
}

impl Event {
    pub(super) fn from_tail(tail: &[&str], past: bool) -> Option<Self> {
        let [link, rest @ ..] = tail else { return None };
        let relation = match *link {
            "before" | "after" | "during" => Some((*link).into()),
            "of" | "by" | "about" | "at" | "for" | "on" | "when" | "with" | "over" | "while"
            | "in" | "from" => None,
            _ => return None,
        };
        let mut terms = BTreeSet::new();
        let mut order = 0u64;
        let mut first = None;
        let mut last = "";
        for &term in rest {
            if !term.chars().all(char::is_alphabetic)
                || matches!(
                    term,
                    "if" | "unless"
                        | "or"
                        | "but"
                        | "and"
                        | "maybe"
                        | "perhaps"
                        | "would"
                        | "might"
                )
            {
                return None;
            }
            if !matches!(term, "a" | "an" | "the") {
                first.get_or_insert(term);
                last = term;
                for byte in term.bytes().chain([0]) {
                    order = order.wrapping_mul(257).wrapping_add(u64::from(byte) + 1);
                }
                terms.insert(term.to_owned());
            }
        }
        Some(Self {
            past,
            relation,
            terms,
            order,
            first: first?.to_owned(),
            last: last.to_owned(),
        })
    }

    pub(super) fn question(text: &str) -> Option<Self> {
        let raw = text.trim().strip_suffix('?')?.to_lowercase();
        let words: Vec<_> = raw.split_whitespace().collect();
        match words.as_slice() {
            ["how" | "what", "did", "i", "feel", rest @ ..]
            | ["how", "was", "i", "feeling", rest @ ..]
            | ["how", "did", "i", "say" | "report" | "mention", "i", "felt", rest @ ..]
            | ["which", "feeling", "did", "i", "have", rest @ ..] => Self::from_tail(rest, true),
            ["how" | "what", "do", "i", "feel", rest @ ..]
            | ["how", "am", "i", "feeling", rest @ ..] => Self::from_tail(rest, false),
            _ => None,
        }
    }
}

#[derive(Clone, Default)]
pub(super) struct Index {
    // Conflicting reports stay unresolved unless explicitly corrected.
    entries: BTreeMap<Event, Option<StateReport>>,
}

impl Index {
    pub(super) fn remember(&mut self, event: Event, report: &StateReport, correction: bool) {
        let entry = self
            .entries
            .entry(event)
            .or_insert_with(|| Some(report.clone()));
        if correction
            || entry.as_ref().is_some_and(|old| {
                old.predicate == report.predicate && old.negated == report.negated
            })
        {
            *entry = Some(report.clone());
        } else {
            *entry = None;
        }
    }

    pub(super) fn forget(&mut self, last: &StateReport) {
        self.entries.retain(|_, value| value.as_ref() != Some(last));
    }

    pub(super) fn get(&self, key: &Event) -> Option<&StateReport> {
        if let Some(hit) = self.entries.get(key) {
            return hit.as_ref();
        }
        // A shorter description can resolve only when every requested
        // anchor is present, with matching time and a unique source.
        // Never relax a reordered or contradictory description.
        let mut matches = self.entries.iter().filter(|(stored, _)| {
            stored.past == key.past
                && stored.relation == key.relation
                && key.terms.len() < stored.terms.len()
                && key.terms.is_subset(&stored.terms)
                && (key.last == stored.last || (key.terms.len() >= 2 && key.first == stored.first))
                && !["not", "no", "never", "before", "after", "without"]
                    .iter()
                    .any(|term| stored.terms.contains(*term) != key.terms.contains(*term))
        });
        let (_, value) = matches.next()?;
        if matches.next().is_some() {
            None
        } else {
            value.as_ref()
        }
    }
}

impl Local {
    /// Bind events only in a disposable, guarded conversation.
    pub fn bind_events(&mut self) {
        if self.frozen && self.reports.events.is_none() {
            self.guard_reports();
            self.track_inquiry();
            self.reports.events = Some(Index::default());
        }
    }
}

/// Attach a simple fronted event to its own predicate, never to a
/// subsequent coordinated clause or someone else's reported speech.
pub(super) fn fronted(raw: &str) -> Option<String> {
    let (prefix, body) = raw.split_once(" i ")?;
    let prefix = prefix.trim_end_matches(',');
    let mut parts = prefix.split_whitespace();
    if !matches!(parts.next(), Some("before" | "after" | "during" | "at")) {
        return None;
    }
    let terms: Vec<_> = parts.collect();
    if !matches!(terms.first(), Some(&"a" | &"the" | &"my" | &"an"))
        || terms.len() < 2
        || terms.iter().any(|w| {
            !w.chars().all(char::is_alphabetic)
                || matches!(
                    *w,
                    "if" | "unless"
                        | "or"
                        | "but"
                        | "and"
                        | "might"
                        | "not"
                        | "said"
                        | "told"
                        | "would"
                )
        })
    {
        return None;
    }
    let bare = body.trim_end_matches(['.', '!']);
    let head = bare.split_whitespace().collect::<Vec<_>>();
    if !matches!(
        head.as_slice(),
        ["felt" | "was" | "feel" | "am", _] | ["felt" | "was" | "feel" | "am", "not", _]
    ) {
        return None;
    }
    Some(format!("i {bare} {prefix}{}", &body[bare.len()..]))
}
