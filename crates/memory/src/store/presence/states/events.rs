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
    // A refusal changes access, never the underlying observation.
    closed: bool,
    exceptions: BTreeMap<Event, bool>,
    latest: Option<Event>,
}

impl Index {
    pub(super) fn discussion(
        &mut self,
        words: &[&str],
        question: bool,
        complete: bool,
    ) -> Option<bool> {
        if words
            .iter()
            .any(|w| matches!(*w, "if" | "unless" | "whether" | "pretend"))
        {
            return None;
        }
        // Preserve both boundaries in a contrast, even if the second
        // clause is unrelated. Only a complete assertion may grant access.
        let mut words = words;
        let mut decision = None;
        while let Some(at) = words.windows(3).position(|w| {
            w[0].ends_with(',')
                && matches!(w[1], "and" | "but")
                && matches!(w[2], "i" | "i'd" | "i'm" | "for")
        }) {
            let mut left = words[..=at].to_vec();
            left[at] = left[at].trim_end_matches(',');
            decision = self.act(&left, question, complete).or(decision);
            words = &words[at + 2..];
        }
        self.act(words, question, complete).or(decision)
    }

    fn act(&mut self, words: &[&str], question: bool, complete: bool) -> Option<bool> {
        let words = words.strip_prefix(&["for", "now"]).unwrap_or(words);
        let (allow, target) = revision::discussion_target(words, question, |object, allow| {
            let tail = match object {
                ["my", "own", "feelings" | "emotions", tail @ ..]
                | ["the", "emotions" | "feelings", "i", "had", tail @ ..]
                | ["my", "feelings" | "emotions" | "mood" | "reaction", tail @ ..]
                | ["how", "i", "felt" | "feel", tail @ ..]
                | ["what" | "how", "i'm", "feeling", tail @ ..] => tail,
                ["how", subject @ .., "made", "me", "feel"]
                | ["what", subject @ .., "brought", "up", "for", "me"]
                    if !allow =>
                {
                    subject
                }
                ["that" | "this", "feeling" | "reaction", ..] | ["that" | "it" | "this"]
                    if !allow =>
                {
                    return Some((false, None))
                }
                _ => object,
            };
            let target = match tail {
                ["there" | "here"]
                | ["about", "it" | "that" | "this"]
                | ["about", "that", "news"]
                    if !allow =>
                {
                    None
                }
                ["to" | "around", rest @ ..] if tail != object => {
                    let mut terms = vec!["about"];
                    terms.extend_from_slice(rest);
                    Some(Event::from_tail(&terms, true)?)
                }
                [] | ["yesterday" | "today" | "earlier"] if tail != object => None,
                ["the" | "a" | "an" | "my", _, ..] => {
                    let mut terms = vec!["about"];
                    terms.extend_from_slice(tail);
                    Some(Event::from_tail(&terms, true)?)
                }
                _ => Some(Event::from_tail(tail, true)?),
            };
            Some((allow, target))
        })?;
        if allow && !complete {
            return None;
        }
        if let Some(key) = target {
            if !allow {
                self.exceptions
                    .retain(|other, allowed| !*allowed || !Self::overlaps(&key, other));
            }
            self.exceptions.insert(key, allow);
        } else {
            self.closed = !allow;
            self.exceptions.clear();
        }
        Some(allow)
    }

    pub(super) fn restricted(&self, text: &str, last: Option<&StateReport>) -> bool {
        let key = Event::question(text);
        let topic = if let Some(key) = &key {
            key
        } else if recall_request(text) {
            let Some(key) = self
                .latest
                .as_ref()
                .filter(|k| last.is_some() && self.get(k) == last)
            else {
                return self.closed || self.exceptions.values().any(|allow| !allow);
            };
            key
        } else {
            return false;
        };
        // Time in a noun phrase can narrow a boundary. Grammatical
        // tense alone cannot turn a closed subject into an open one.
        let mut topic = topic.clone();
        topic.past = true;
        if let Some(allow) = self.exceptions.get(&topic) {
            return !allow;
        }
        self.closed
            || self
                .exceptions
                .iter()
                .any(|(key, allow)| !allow && Self::overlaps(key, &topic))
    }

    fn overlaps(key: &Event, topic: &Event) -> bool {
        (key.relation.is_none() || topic.relation.is_none() || key.relation == topic.relation)
            && (key.terms.is_subset(&topic.terms) || topic.terms.is_subset(&key.terms))
    }

    pub(super) fn remember(&mut self, event: Event, report: &StateReport, correction: bool) {
        self.latest = Some(event.clone());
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

    // Keep the unresolved key so an ambiguous shorter question cannot
    // silently pick a different event after a correction.
    pub(super) fn supersede(&mut self, event: &Event) -> Option<StateReport> {
        self.entries.get_mut(event)?.take()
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
