//! What the participant explicitly reported, independent of the mind's mood.
//! One participant per Local. Never infer a cause from another turn.
use super::*;
mod events;
mod inquiry;
pub use inquiry::Inquiry;
mod revision;
pub(super) mod scope;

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

#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum Gap {
    #[default]
    Unknown,
    Withdrawn,
    Uncertain,
}

#[derive(Default, Clone)]
pub(in crate::store) struct Reports {
    pub enabled: bool,
    compete: bool,
    prefer: bool,
    guard: bool,
    declined_now: bool,
    turn: u64,
    last: Option<StateReport>,
    last_quoted: bool,
    past: bool,
    events: Option<events::Index>,
    tracker: Option<inquiry::Tracker>,
    gap: Gap,
    // Permission and truth are independent. Reopening discussion cannot
    // restore a withdrawn observation.
    withheld: bool,
    attempted: Option<u64>,
    // A bare judgment may refer only to the immediately preceding sentence.
    ended_with_report: bool,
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
    let [ask, "did", "i", verb, rest @ ..] = terms.as_slice() else {
        return false;
    };
    let clause = match (*verb, rest) {
        ("say" | "report" | "mention", tail) => tail,
        ("tell", ["you", tail @ ..]) => tail,
        _ => return false,
    };
    let clause = match *ask {
        "how" => clause.strip_prefix(&["that"]).unwrap_or(clause),
        "what" => {
            let Some(topic) = clause.strip_prefix(&["about"]) else {
                return false;
            };
            let Some(state) = topic.strip_prefix(&["how"]) else {
                return false;
            };
            state
        }
        _ => return false,
    };
    matches!(
        clause,
        ["i", "felt" | "feel"] | ["i", "was" | "am", "feeling"]
    )
}

// Restrict discourse markers to a detached, explicit correction. Do not
// turn third-party speech or a conditional into a first-person report.
fn detached(clause: &str) -> &str {
    match clause.split_once(',') {
        Some((cue, body))
            if matches!(
                cue.trim(),
                "actually" | "no" | "sorry" | "correction" | "rather"
            ) =>
        {
            body.trim()
        }
        _ => clause,
    }
}

// Revocation is scoped to an adjacent observation. A reference to some
// other object or person is not evidence against that observation.
pub(super) fn withdraws(words: &[&str]) -> bool {
    let deictic = |w: &str| matches!(w, "it" | "this" | "that");
    // Restrict manner modifiers to the embedded act. A matrix negation
    // ("I was not joking") must never become a withdrawal.
    let discourse_act = |verb: &str| matches!(verb, "joking" | "kidding" | "lying" | "pretending");
    match words {
        ["scratch" | "forget" | "disregard" | "ignore", object] => deictic(object),
        ["forget" | "disregard" | "ignore", "what", "i", tail @ ..] => {
            let tail = tail.strip_prefix(&["just"]).unwrap_or(tail);
            matches!(tail, ["said" | "wrote" | "reported" | "claimed"])
        }
        [object, "was" | "is", "sarcasm" | "fiction"] => deictic(object),
        ["i", "was", verb] if discourse_act(verb) => true,
        ["i", "was", "only" | "just" | "merely", verb] => discourse_act(verb),
        ["i", "withdraw" | "retract", object]
        | ["i", "take", object, "back"]
        | ["i", "didn't", "mean", object]
        | ["i", "did", "not", "mean", object]
        | ["i", "was", "wrong" | "mistaken", "about", object] => deictic(object),
        ["i", "was", "quoting", ..] => true,
        [object, "was" | "is", "a", "joke" | "quote" | "mistake" | "lie"] => deictic(object),
        _ => false,
    }
}

// Discourse scope is separate from emotional polarity. A preceding
// instruction or attribution can govern the next sentence even after a
// full stop. In the experiment, decline to bind until the next user turn.
pub(super) fn introduces_other_frame(words: &[&str]) -> bool {
    let words = words.strip_prefix(&["please"]).unwrap_or(words);
    let words = words.strip_prefix(&["now"]).unwrap_or(words);
    let presentation = matches!(
        words,
        ["here" | "this" | "that", "is" | "was", ..] | ["here's", ..]
    );
    let external = words.iter().any(|w| {
        matches!(
            *w,
            "quote"
                | "quotation"
                | "excerpt"
                | "dialogue"
                | "script"
                | "line"
                | "aloud"
                | "example"
        )
    });
    (presentation && external)
        || matches!(
            words,
            [
                "imagine" | "suppose" | "pretend" | "assume" | "picture",
                _,
                ..
            ] | ["what", "if", ..]
                | ["for", "example" | "instance", ..]
        )
        || matches!(
            words,
            [.., "said" | "wrote" | "read" | "quoted", "this" | "that"]
        )
}

// A reviewed event can be repudiated without repeating its local name.
// Keep this recognition separate from the speaker's emotional state.
pub(super) fn disputes_event(words: &[&str]) -> bool {
    if withdraws(words)
        || matches!(
            revision::effect(words, true),
            Some(
                revision::Effect::Withdraw
                    | revision::Effect::Uncertain
                    | revision::Effect::ExternalSource
            )
        )
    {
        return true;
    }
    let report = |object: &[&str]| {
        matches!(
            object,
            ["this" | "that" | "it"]
                | [
                    "that" | "this" | "my" | "the",
                    "report" | "account" | "story" | "statement" | "claim"
                ]
                | [
                    "that" | "this" | "my" | "the",
                    "whole" | "entire" | "last",
                    "report" | "account" | "story" | "statement" | "claim"
                ]
        )
    };
    match words {
        ["i", "made", object @ .., "up"]
        | ["i", "made", "up", object @ ..]
        | ["i", "invented" | "fabricated" | "retract" | "withdraw", object @ ..]
        | ["i", "take" | "took", object @ .., "back"]
        | ["i", "take" | "took", "back", object @ ..]
        | ["forget" | "ignore" | "disregard", object @ ..] => report(object),
        ["that" | "it" | "this", "was" | "is", rest @ ..] => {
            let source = match rest {
                ["only" | "just" | "merely", tail @ ..] => tail,
                _ => rest,
            };
            matches!(
                source,
                ["a", "dream" | "fantasy" | "joke" | "lie"] | ["made", "up"]
            )
        }
        ["that" | "it" | "this", "never", "happened"] => true,
        _ => false,
    }
}

pub(super) fn topic_permission(words: &[&str], question: bool) -> Option<(String, bool)> {
    revision::discussion_target(words, question, |object, allow| {
        let head = match object {
            ["my" | "the" | "that", head] | [head] => head,
            _ => return None,
        };
        Some(((*head).to_owned(), allow))
    })
}

fn casts_doubt(words: &[&str]) -> bool {
    let rest = words.strip_prefix(&["or"]).unwrap_or(words);
    let rest = rest
        .strip_prefix(&["maybe"])
        .or_else(|| rest.strip_prefix(&["perhaps"]))
        .unwrap_or(rest);
    matches!(
        rest,
        ["i", "am" | "did" | "was", "not"]
            | ["i", "didn't" | "wasn't" | "don't"]
            | ["did" | "was", "i"]
            | ["not", "me"]
            | [
                "that" | "it",
                "was" | "is",
                "my" | "his" | "her" | "their",
                ..
            ]
    )
}

impl Reports {
    fn suspend(&mut self, reason: Gap) {
        if let (Some(index), Some(last)) = (&mut self.events, &self.last) {
            index.forget(last);
        }
        self.last = None;
        self.gap = reason;
    }

    fn restricted(&self, text: &str) -> bool {
        self.withheld
            || self
                .events
                .as_ref()
                .is_some_and(|index| index.restricted(text, self.last.as_ref()))
    }

    pub(super) fn lookup(&self, text: &str) -> Option<&StateReport> {
        if self.restricted(text) {
            return None;
        }
        if let Some(index) = &self.events {
            if let Some(key) = events::Event::question(text) {
                return index.get(&key);
            }
        }
        self.last
            .as_ref()
            .filter(|_| self.enabled && recall_request(text))
    }
    pub(in crate::store) fn observe(&mut self, text: &str, reading: &Reading, base: &Weights) {
        if !self.enabled {
            return;
        }
        self.turn += 1;
        self.declined_now = false;
        // A recall points back to an observation. Never change its source
        // turn or count the mind's answer as a second observation.
        let mut recalled = self.answer.is_some() && self.answer == self.last;
        let mut previous_report = std::mem::take(&mut self.ended_with_report);
        self.answer = self.lookup(text).cloned();
        if self.answer.is_some()
            || (self.events.is_some() && events::Event::question(text).is_some())
        {
            return;
        }
        let raw = text.trim().replace('’', "'").to_lowercase();
        let closed = crate::boundary(text) == crate::Boundary::Closed;
        if !self.prefer {
            self.clause(&raw, reading, base, closed);
            return;
        }
        let Some((visible, quotes)) = scope::scan(text) else {
            return;
        };
        let raw = visible.to_lowercase();
        let mut quotes = quotes.into_iter();
        let mut repeating = false;
        // Preserve source order and the one turn number. A final question
        // cannot erase an earlier statement. A later withdrawal can.
        for sentence in raw.split_inclusive(['.', '!', '?', ';']) {
            let terminated = sentence.ends_with(';');
            let sentence = sentence.trim_end_matches(';');
            let sentence = sentence.trim();
            if sentence.is_empty() {
                continue;
            }
            let recalled_here = std::mem::take(&mut recalled);
            let adjacent =
                std::mem::take(&mut previous_report) || std::mem::take(&mut self.ended_with_report);
            if std::mem::take(&mut repeating) {
                quotes
                    .by_ref()
                    .take(sentence.matches(scope::OBJECT).count())
                    .for_each(drop);
                continue;
            }
            let frame = sentence
                .trim_end_matches(['.', '!', '?', ':'])
                .split_whitespace()
                .collect::<Vec<_>>();
            let normalized = if self.events.is_some() {
                let (first, continuation) = sentence
                    .split_once(", but ")
                    .map_or((sentence, ""), |(first, _)| {
                        (first, &sentence[first.len()..])
                    });
                events::fronted(first).map(|mut first| {
                    first.push_str(continuation);
                    first
                })
            } else {
                None
            };
            let sentence = normalized.as_deref().unwrap_or(sentence);
            let sentence = match sentence.split_once(',') {
                Some((time, body))
                    if matches!(
                        time.split_whitespace().next(),
                        Some("when" | "after" | "before" | "while" | "once")
                    ) && !time.contains(scope::OBJECT)
                        && !time.split_whitespace().any(|w| {
                            matches!(w, "if" | "would" | "said" | "told" | "imagine" | "pretend")
                        })
                        && (tag(time, &base.kinds).actor.is_some()
                            || time
                                .split_whitespace()
                                .nth(1)
                                .is_some_and(|t| t.ends_with("ed"))) =>
                {
                    body.trim()
                }
                _ => sentence,
            };
            // A complete quoted object on the left cannot supply the
            // subject of an independent first-person clause on the right.
            let sentence = match sentence.split_once(", but ") {
                Some((left, right))
                    if left.contains(scope::OBJECT)
                        && !right.contains(scope::OBJECT)
                        && right.starts_with("i ")
                        && !sentence.ends_with('?') =>
                {
                    quotes
                        .by_ref()
                        .take(left.matches(scope::OBJECT).count())
                        .for_each(drop);
                    right
                }
                _ => sentence,
            };
            let objects = sentence.matches(scope::OBJECT).count();
            if objects > 0 {
                let mut spans = quotes.by_ref().take(objects);
                let quoted = spans.next();
                spans.for_each(drop);
                if objects == 1 && closed && scope::self_attribution(sentence) {
                    if let Some(quoted) = quoted {
                        let quoted = quoted.trim().replace('’', "'").to_lowercase();
                        if !quoted.ends_with('?')
                            && !quoted
                                .trim_end_matches(['.', '!', ','])
                                .contains(['.', '!', '?', ';', ':'])
                        {
                            self.observe_clause(
                                quoted.trim_end_matches(','),
                                reading,
                                base,
                                true,
                                true,
                                false,
                            );
                        }
                    }
                }
                continue;
            }
            let in_scope = self
                .last
                .as_ref()
                .is_some_and(|r| recalled_here || r.turn + 1 >= self.turn);
            if self.events.is_some() && adjacent && closed && !sentence.ends_with('?') {
                let (claim, continuation) = sentence
                    .split_once(':')
                    .map_or((sentence, None), |(a, b)| (a, Some(b.trim())));
                let words = detached(claim)
                    .trim_end_matches(['.', '!'])
                    .split_whitespace()
                    .collect::<Vec<_>>();
                if self.last.as_ref().is_some_and(|r| {
                    r.turn + 1 >= self.turn
                        && revision::rejects_predicate(&words, &r.predicate, self.past, r.negated)
                }) {
                    self.suspend(Gap::Withdrawn);
                    if let Some(next) = continuation {
                        self.clause(next, reading, base, closed);
                    }
                    continue;
                }
            }
            // A colon opens a new assertion only after a resolved
            // retraction. Preserve the entire original emotional reading.
            let sentence = match sentence.split_once(':') {
                Some((left, right))
                    if closed
                        && !sentence.ends_with('?')
                        && in_scope
                        && revision::effect(
                            &detached(left).split_whitespace().collect::<Vec<_>>(),
                            adjacent,
                        ) == Some(revision::Effect::Withdraw) =>
                {
                    self.suspend(Gap::Withdrawn);
                    right.trim()
                }
                _ => sentence,
            };
            let act = detached(sentence)
                .trim_end_matches(['.', '!', '?'])
                .split_whitespace()
                .collect::<Vec<_>>();
            if let Some(allow) = self
                .events
                .as_mut()
                .and_then(|index| index.discussion(&act, sentence.ends_with('?'), closed))
            {
                self.declined_now = !allow;
                continue;
            }
            if let Some(allow) = revision::discussion(&act, sentence.ends_with('?')) {
                if !allow || closed {
                    self.withheld = !allow;
                    self.declined_now = !allow;
                }
                continue;
            }
            if !sentence.ends_with('?') && revision::declines_disclosure(&act) {
                self.declined_now = true;
            }
            if !sentence.ends_with('?') && closed {
                use revision::Effect::*;
                let named_report =
                    act.ends_with(&["my", "report"]) || act.ends_with(&["my", "feelings"]);
                let recent_attempt = self.attempted.is_some_and(|t| t + 1 >= self.turn);
                match revision::effect(&act, adjacent) {
                    Some(RepeatNext) => {
                        repeating = true;
                        continue;
                    }
                    Some(ExternalSource)
                        if !self.last_quoted
                            && !act.iter().any(|w| {
                                matches!(*w, "words" | "line" | "lines" | "quotation" | "quote")
                            }) => {}
                    Some(effect @ (Withdraw | Uncertain | ExternalSource))
                        if (in_scope && !recalled_here)
                            || (recalled_here || recent_attempt || named_report)
                                && matches!(effect, Withdraw | Uncertain) =>
                    {
                        self.suspend(if effect == Withdraw {
                            Gap::Withdrawn
                        } else {
                            Gap::Uncertain
                        });
                        continue;
                    }
                    _ => {}
                }
            }
            if introduces_other_frame(&frame) || scope::attributed(&frame) {
                return;
            }
            let correction = sentence != detached(sentence)
                && matches!(frame.first(), Some(&"no," | &"correction," | &"actually,"));
            let sentence = detached(sentence);
            if self.last.as_ref().is_some_and(|r| r.turn + 1 >= self.turn) {
                let parts = sentence
                    .trim_end_matches(['.', '!', '?'])
                    .split_whitespace()
                    .collect::<Vec<_>>();
                let denied_source = matches!(frame.first(), Some(&"no," | &"correction,"));
                if scope::denies_experience(&parts)
                    || (denied_source
                        || matches!(parts.first(), Some(&"or" | &"maybe" | &"perhaps" | &"not")))
                        && casts_doubt(&parts)
                {
                    self.suspend(Gap::Uncertain);
                    continue;
                }
            }
            if sentence.ends_with('?') {
                continue;
            }
            let statement_end = sentence.ends_with(['.', '!']) || terminated;
            let sentence = scope::complement(sentence);
            if let Some((left, right)) = sentence
                .split_once(", but ")
                .or_else(|| sentence.split_once(", and "))
            {
                if self.events.is_some() && closed && statement_end {
                    // A contrast may share a subject and verb. Require a
                    // supported second predicate with its own event.
                    let left_terms: Vec<_> = left.split_whitespace().collect();
                    let right_terms: Vec<_> = right
                        .trim_end_matches(['.', '!'])
                        .split_whitespace()
                        .collect();
                    let body = right_terms.strip_prefix(&["not"]).unwrap_or(&right_terms);
                    if let (["i", verb @ ("felt" | "was" | "feel" | "am"), ..], [head, tail @ ..]) =
                        (left_terms.as_slice(), body)
                    {
                        if base.voice.state_candidate(head)
                            && events::Event::from_tail(tail, true).is_some()
                        {
                            self.clause(left, reading, base, true);
                            if self.last.as_ref().is_some_and(|r| r.turn == self.turn) {
                                self.clause(&format!("i {verb} {right}"), reading, base, true);
                            }
                            continue;
                        }
                    }
                }
                let rhs = tag(right, &base.kinds);
                // A determiner may start a whole clause. The first parse
                // can group every later word into one noun phrase. Test a
                // competing internal verb only where both sides exist.
                let inner_action = rhs.words.first().is_some_and(|t| t.part == Part::Marker)
                    && rhs.words[1..].windows(3).any(|w| {
                        base.kinds
                            .could_be(&w[1].word)
                            .first()
                            .is_some_and(|&(kind, n)| kind == Part::Action && n >= 2)
                    });
                let separate = rhs.words.first().is_some_and(|t| {
                    matches!(
                        t.part,
                        Part::Speaker | Part::Listener | Part::Other | Part::Marker
                    )
                }) && rhs.actor.is_some()
                    && !rhs.question
                    && (inner_action
                        || rhs.action.is_some()
                        || rhs.words.iter().any(|w| w.part == Part::Helper));
                let complement = scope::complement(right);
                let disavow = self.events.is_some()
                    && matches!(
                        right
                            .trim_end_matches(['.', '!'])
                            .split_whitespace()
                            .collect::<Vec<_>>()
                            .as_slice(),
                        ["i", "got" | "had", "it" | "that", "wrong"]
                            | ["i", "was", "joking" | "mistaken"]
                    );
                if separate || complement != right || disavow {
                    self.clause(left, reading, base, closed && statement_end);
                    // Resolve a coordinated withdrawal against the left
                    // observation. Never inherit a different actor or
                    // promote a quoted/embedded retraction to a new act.
                    let parts = right
                        .trim_end_matches(['.', '!'])
                        .split_whitespace()
                        .collect::<Vec<_>>();
                    if closed
                        && statement_end
                        && self.last.as_ref().is_some_and(|r| r.turn == self.turn)
                        && (disavow
                            || revision::effect(&parts, true) == Some(revision::Effect::Withdraw))
                    {
                        self.suspend(Gap::Withdrawn);
                    } else {
                        self.clause(complement, reading, base, closed && statement_end);
                    }
                    continue;
                }
            }
            self.observe_clause(
                sentence,
                reading,
                base,
                closed && statement_end,
                false,
                correction,
            );
        }
    }

    fn clause(&mut self, raw: &str, reading: &Reading, base: &Weights, closed: bool) {
        self.observe_clause(raw, reading, base, closed, false, false);
    }

    fn observe_clause(
        &mut self,
        raw: &str,
        reading: &Reading,
        base: &Weights,
        closed: bool,
        quoted: bool,
        correction: bool,
    ) {
        if raw.ends_with('?') {
            return;
        }
        let adjacent = self.last.as_ref().is_some_and(|r| r.turn + 1 >= self.turn);
        if adjacent && closed && super::roles::qualifies_previous(raw, &tag(raw, &base.kinds)) {
            self.suspend(Gap::Uncertain);
            return;
        }
        if self.prefer {
            let trimmed = raw.trim_end_matches(['.', '!']);
            let parts = trimmed.split_whitespace().collect::<Vec<_>>();
            if withdraws(&parts) {
                if adjacent {
                    self.suspend(Gap::Withdrawn);
                }
                return;
            }
            // A correction about some other object has no state target.
            if matches!(
                parts.as_slice(),
                ["i", "was", "wrong" | "mistaken", "about", _, ..]
            ) {
                return;
            }
            if let Some((_, tail)) = trimmed.rsplit_once(',') {
                let terms = tail.split_whitespace().collect::<Vec<_>>();
                if matches!(terms.as_slice(), ["i", "am" | "feel", ..] | ["i'm", ..]) {
                    self.last = None;
                }
            }
        }
        let raw = if self.prefer {
            let bare = raw.trim_end_matches(['.', '!']);
            match bare.rsplit_once(", not ") {
                Some((positive, denied))
                    if denied.chars().all(char::is_alphabetic)
                        && base.voice.state_candidate(denied)
                        && positive
                            .split_whitespace()
                            .last()
                            .is_some_and(|w| w != denied && base.voice.state_candidate(w)) =>
                {
                    positive
                }
                _ => raw,
            }
        } else {
            raw
        };
        let (raw, later) = match raw.split_once(", then ") {
            Some((first, later)) if self.prefer => (first, Some(later)),
            _ => (raw, None),
        };
        let words = raw
            .trim_end_matches(['.', '!'])
            .split_whitespace()
            .collect::<Vec<_>>();
        // Temporal adjuncts can attach before or after the subject.
        // Do not strip contingency, reported speech or epistemic hedges.
        let words = if self.prefer {
            match words.as_slice() {
                ["now" | "today" | "currently" | "yesterday" | "later" | "earlier", rest @ ..] => {
                    rest
                }
                body => body,
            }
        } else {
            words.as_slice()
        };
        // An explicit correction targets the old evidence even when
        // the new predicate has not yet been learned. Resolve its event
        // before requiring a usable replacement. Never guess a new state.
        if correction && closed && !quoted && later.is_none() {
            if let (Some(index), ["i", verb @ ("felt" | "feel" | "was" | "am"), tail @ ..]) =
                (&mut self.events, words)
            {
                if let Some((denied, _)) = scope::predicate(tail, &base.kinds) {
                    let past = matches!(*verb, "felt" | "was");
                    if let Some(event) =
                        events::Event::from_tail(&tail[1 + usize::from(denied)..], past)
                    {
                        if let Some(replaced) = index.supersede(&event) {
                            if self.last.as_ref() == Some(&replaced) {
                                self.last = None;
                            }
                        }
                    }
                }
            }
        }
        let body = match words {
            ["i", "felt" | "was" | "am" | "feel", "actually", tail @ ..] if self.prefer => tail,
            ["i'm", tail @ ..] | ["i", "feel" | "am", tail @ ..] => tail,
            ["i", "now" | "currently" | "still", "am" | "feel", tail @ ..] if self.prefer => tail,
            ["i", "was" | "felt", tail @ ..]
                if self.prefer
                    && (matches!(tail, [_] | ["not", _])
                        || scope::predicate(tail, &base.kinds)
                            .is_some_and(|(_, head)| base.voice.state_candidate(head))) =>
            {
                tail
            }
            _ => return,
        };
        // A tactile object or a progressive action with an explicit object
        // is not by itself an update to a reported emotional predicate.
        if self.prefer && closed {
            let object = match (words, body) {
                (["i", "feel", ..], [marker, _, ..]) => Some(marker),
                (_, [action, marker, _, ..])
                    if *action != "feeling"
                        && action.ends_with("ing")
                        && !base.voice.state_candidate(action) =>
                {
                    Some(marker)
                }
                _ => None,
            };
            if object.is_some_and(|w| matches!(*w, "a" | "an" | "the")) {
                return;
            }
        }
        // Keep the attempt distinct from accepting an unknown predicate.
        // A subsequent withdrawal still matters when the bank lacks it.
        if self.prefer && closed {
            self.attempted = Some(self.turn);
        }
        // Do not let an unparsed newer state silently expose an older one.
        self.last = None;
        if !closed || (!self.prefer && !raw.ends_with(['.', '!'])) || raw.ends_with("..") {
            return;
        }
        let (negated, word) = match body {
            [word] => (false, *word),
            ["not", word] => (true, *word),
            _ if self.prefer => {
                let Some(found) = scope::predicate(body, &base.kinds) else {
                    return;
                };
                found
            }
            _ => return,
        };
        if !word.chars().all(char::is_alphabetic) {
            return;
        }
        // Coordinate ellipsis can inherit an explicit experiencer only
        // from the same statement. Reject unresolved continuations instead
        // of silently returning the first predicate as the latest one.
        let later_words;
        let (negated, word) = if let Some(next) = later {
            if !base.voice.state_candidate(word)
                || !reading
                    .words
                    .iter()
                    .any(|t| t.word == word && matches!(t.class, Class::Peace | Class::Emotional))
            {
                return;
            }
            later_words = next
                .trim_end_matches(['.', '!'])
                .split_whitespace()
                .collect::<Vec<_>>();
            let Some(value) = scope::predicate(&later_words, &base.kinds) else {
                return;
            };
            value
        } else {
            (negated, word)
        };
        // Require agreement across repeated occurrences until there is a
        // source offset for each reader token. Keep the whole-turn VADUGWI.
        let mut heads = reading.words.iter().filter(|t| t.word == word);
        let predicate = |class| {
            class == Class::Emotional
                || (self.prefer && class == Class::Peace && base.voice.felt_predicate(word))
        };
        if !heads.next().is_some_and(|head| predicate(head.class))
            || heads.any(|head| !predicate(head.class))
            || (self.events.is_some() && base.voice.place_reading(word))
            || !base.voice.state_candidate(word)
        {
            return;
        }
        self.gap = Gap::Unknown;
        self.withheld = false;
        self.ended_with_report = true;
        self.last_quoted = quoted;
        self.past = matches!(words, ["i", "felt" | "was", ..]);
        self.last = Some(StateReport {
            turn: self.turn,
            predicate: word.into(),
            negated,
            felt: reading.felt,
        });
        if let (Some(index), Some(report)) = (&mut self.events, &self.last) {
            if !quoted && later.is_none() {
                let tail = &body[1 + usize::from(negated)..];
                if let Some(key) = events::Event::from_tail(tail, self.past) {
                    index.remember(key, report, correction);
                }
            }
        }
    }
}
impl Local {
    /// Enable explicit report recall in a disposable chat only.
    pub fn enable_reports(&mut self) {
        self.reports.enabled = true;
    }
    /// Compare audited paths against ordinary drafts in frozen experiments.
    pub fn compete_reports(&mut self) {
        self.enable_reports();
        self.reports.compete = true;
    }
    /// Use the best supported draft when a frozen chat explicitly asks
    /// for an unambiguous self-report.
    pub fn prefer_reports(&mut self) {
        self.compete_reports();
        self.reports.prefer = true;
    }
    /// Enable the pre-selection experiment only in disposable chats.
    pub fn guard_reports(&mut self) {
        self.prefer_reports();
        self.reports.guard = true;
    }

    /// Current user act, independent of whether any draft was rejected.
    pub fn declined_now(&self) -> bool {
        self.reports.declined_now
    }

    /// Query permission is scoped to this disposable conversation.
    pub fn report_gap_open(&self) -> bool {
        if self.reports.events.is_some() {
            return self.inquiry() == Inquiry::Open;
        }
        self.reports.prefer
            && !self.reports.withheld
            && self.reports.gap == Gap::Unknown
            && self.reports.last.is_none()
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
    /// Only a disposable report trial may request a second lexical pass.
    pub fn trial_report_reading(&self) -> bool {
        self.weights_frozen() && self.local.as_ref().is_some_and(|l| l.reports.prefer)
    }

    /// Evidence for the trial's first comparison key. Ordinary draft
    /// scores still order candidates within both groups.
    pub fn preferred_report(&self, text: &str) -> Option<&StateReport> {
        let local = self.local.as_ref()?;
        if !local.reports.prefer || !self.weights_frozen() {
            return None;
        }
        local.reports.lookup(text)
    }

    /// Only frozen experimental chats can submit audited report drafts.
    /// Search probability is not a reply score. Re-evaluate each proposed
    /// wording with the voice's contextual and unconditional likelihoods.
    pub fn report_challengers(&self, cue: &Cue<'_>, recalled: &[Recalled]) -> Vec<(f64, String)> {
        if !self.weights_frozen() || !self.local.as_ref().is_some_and(|l| l.reports.compete) {
            return vec![];
        }
        let Some(report) = self.requested_state(cue.text) else {
            return vec![];
        };
        let pull = self.pull(cue, recalled);
        let moment = self.moment(cue, &pull);
        self.all
            .voice
            .walk_reports(&moment, report, true)
            .into_iter()
            .filter_map(|(_, text)| {
                self.all
                    .voice
                    .report_fit(&moment, &text)
                    .map(|fit| (fit, text))
            })
            .collect()
    }

    /// Statement counts for period after the predicate, then incoming edges
    /// from were, felt, not and weren't, excluding questions.
    pub fn report_edges(&self, word: &str) -> [u32; 5] {
        self.all.voice.report_edges(word)
    }

    /// Inspect question links for external test probes only.
    pub fn question_links(&self, words: &[&str]) -> Vec<[u32; 3]> {
        self.all.voice.question_links(words)
    }

    /// Inspect the learned question graph offline. The caller checks for
    /// a missing record. No proposed word can affect ranking or memory.
    pub fn recall_question_trial(
        &self,
        prompt: &str,
        coherent: bool,
        forms: &PastForms,
        preserve_frame: bool,
        focus: bool,
    ) -> Vec<(f64, String)> {
        if !recall_request(prompt) {
            return Vec::new();
        }
        let normalized = prompt.trim().trim_end_matches('?').to_lowercase();
        let terms: Vec<_> = normalized.split_whitespace().collect();
        let [_, _, _, reporting, .., state] = terms.as_slice() else {
            return Vec::new();
        };
        let pull = HashMap::new();
        let moment = Moment {
            text: prompt,
            felt: Vadugwi::NEUTRAL,
            earlier: None,
            pull: &pull,
            own_name: None,
            names: &self.all.names,
        };
        let root = forms.base_for(state).unwrap_or(state);
        if focus {
            let Some(ask) = terms
                .iter()
                .rev()
                .find(|w| crate::tagger::closed(w) == Some(Part::Asker))
            else {
                return Vec::new();
            };
            // The matrix verb reports an utterance. The missing slot
            // belongs to the embedded predicate and has its own tense.
            let past = *state == "felt" || terms.contains(&"was");
            self.all.voice.question_search(
                &moment,
                [state, root],
                coherent,
                false,
                Some((ask, past)),
            )
        } else {
            self.all.voice.question_search(
                &moment,
                [reporting, root],
                coherent,
                preserve_frame,
                None,
            )
        }
    }

    /// Offline reachability check. Never send these unverified strings.
    pub fn report_paths(&self, report: &StateReport) -> Vec<(f64, String)> {
        self.report_trial(report, false)
    }

    /// Compare strict transitions to checked terminal backoff in a frozen trial.
    pub fn report_trial(&self, report: &StateReport, backoff: bool) -> Vec<(f64, String)> {
        self.inspect_paths(report, backoff, false)
    }

    /// Counterfactual analysis only. Never queried by the speaker.
    pub fn person_trial(&self, report: &StateReport) -> Vec<(f64, String)> {
        self.inspect_paths(report, true, true)
    }

    fn inspect_paths(
        &self,
        report: &StateReport,
        backoff: bool,
        person: bool,
    ) -> Vec<(f64, String)> {
        let pull = HashMap::new();
        let moment = Moment {
            text: "",
            felt: report.felt,
            earlier: None,
            pull: &pull,
            own_name: None,
            names: &self.all.names,
        };
        if person {
            self.all.voice.person_paths(&moment, report)
        } else if backoff {
            self.all.voice.walk_reports(&moment, report, true)
        } else {
            self.all.voice.report_paths(&moment, report)
        }
    }
}

impl StateReport {
    /// Audit a completed draft, independently of the walk's coverage flags.
    /// Only a backshifted, unmodified assertion by the same participant can
    /// restate this observation. A current state or a forecast needs new evidence.
    pub fn supports_draft(&self, text: &str) -> bool {
        let Some(body) = text.trim().strip_suffix('.') else {
            return false;
        };
        let lower = body.to_lowercase().replace('’', "'");
        let terms: Vec<_> = lower.split_whitespace().collect();
        let Some((predicate, before)) = terms.split_last() else {
            return false;
        };
        if *predicate != self.predicate {
            return false;
        }
        let (negative, before) = match before.split_last() {
            Some((&"not", rest)) => (true, rest),
            _ => (false, before),
        };
        let Some((carrier, rest)) = before.split_last() else {
            return false;
        };
        let denied = match *carrier {
            "were" => negative,
            "felt" if !negative => false,
            "weren't" if !negative => true,
            _ => return false,
        };
        if denied != self.negated {
            return false;
        }
        let Some((experiencer, rest)) = rest.split_last() else {
            return false;
        };
        let matrix = rest.strip_suffix(&["that"]).unwrap_or(rest);
        let [reporter, verb, objects @ ..] = matrix else {
            return false;
        };
        *reporter == "you"
            && reporter == experiencer
            && match *verb {
                "said" | "reported" | "mentioned" => objects.is_empty(),
                "told" => objects == ["me"],
                _ => false,
            }
    }
}

#[cfg(test)]
mod audit {
    use super::*;

    #[test]
    fn role_scope_polarity_and_time_are_independent_requirements() {
        for predicate in ["relaxed", "happy", "calm", "angry", "sad", "nervous"] {
            for negated in [true, false] {
                let report = StateReport {
                    turn: 7,
                    predicate: predicate.into(),
                    negated,
                    felt: Vadugwi::NEUTRAL,
                };
                for verb in ["said", "mentioned", "reported", "told me"] {
                    for link in ["", " that"] {
                        for (state, sign) in [
                            ("were", false),
                            ("felt", false),
                            ("were not", true),
                            ("weren’t", true),
                        ] {
                            let valid = format!("You {verb}{link} you {state} {predicate}.");
                            assert_eq!(report.supports_draft(&valid), sign == negated);
                            for bad in [
                                valid.replacen("You", "They", 1),
                                valid.replace(" you ", " I "),
                                valid.replace(" you ", " she "),
                                valid.replace(" you ", " you might think you "),
                                valid.replace(state, "would be"),
                                valid.replace(state, "are"),
                                valid.replace(state, "weren't not"),
                                valid.replace(state, "would not be"),
                                valid.replace(verb, "never said"),
                                valid.replace(predicate, "proud"),
                                valid.replace(predicate, &format!("very {predicate}")),
                                valid.replace('.', "?"),
                                format!("I think {valid}"),
                            ] {
                                assert!(!report.supports_draft(&bad), "{bad}");
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Transient selection constraints. Never save a generated draft as evidence.
#[derive(Clone, Copy, Default)]
pub struct ReportGuard {
    declined: bool,
    missing: bool,
}

impl ReportGuard {
    /// Check every clause, including a question following an acknowledgment.
    pub fn permits(self, draft: &str) -> bool {
        if !self.declined && !self.missing {
            return true;
        }
        if self.declined && draft.contains('?') {
            return false;
        }
        let lower = draft.to_lowercase().replace('’', "'");
        for clause in lower.split(['.', ',', '!', '?', ':', ';', '—', '\n']) {
            let words: Vec<_> = clause.split_whitespace().collect();
            if words.windows(2).any(|w| {
                matches!(
                    w,
                    [
                        "you",
                        "said" | "told" | "reported" | "mentioned" | "felt" | "did"
                    ]
                )
            }) {
                return false;
            }
            if self.declined
                && (words.windows(2).any(|w| {
                    matches!(
                        w,
                        ["tell" | "show" | "explain", "me" | "more"]
                            | ["you" | "you're", "feel" | "feeling"]
                            | ["what", "happened"]
                    )
                }) || matches!(words.as_slice(), ["explain" | "describe" | "share", ..]))
            {
                return false;
            }
        }
        true
    }
}

impl MemoryStore {
    /// Look at the current user turn before choosing a reply. Observe only
    /// a temporary copy. The ordinary hear path commits the turn once.
    pub fn report_guard(&self, text: &str, reading: &Reading) -> ReportGuard {
        let Some(local) = self
            .local
            .as_ref()
            .filter(|l| l.reports.guard && self.weights_frozen())
        else {
            return ReportGuard::default();
        };
        let mut preview = local.reports.clone();
        preview.observe(text, reading, &self.all);
        let recall = recall_request(text)
            || (preview.events.is_some() && events::Event::question(text).is_some());
        ReportGuard {
            declined: preview.declined_now
                || (recall && (preview.restricted(text) || preview.gap != Gap::Unknown)),
            missing: recall && preview.answer.is_none(),
        }
    }
}

#[cfg(test)]
mod guard_tests {
    use super::*;
    #[test]
    fn filter_whole_drafts_without_mutating_observations() {
        let guard = ReportGuard {
            declined: true,
            missing: false,
        };
        for prefix in ["", "Okay. ", "All right! ", "I understand, "] {
            for request in [
                "What happened?",
                "Please tell me more.",
                "Explain that.",
                "I understand you're feeling sad.",
                "You said you felt happy.",
                "You did.",
                "Why? Fine.",
            ] {
                let draft = format!("{prefix}{request}");
                assert!(!guard.permits(&draft));
                assert!(ReportGuard::default().permits(&draft));
            }
        }
        assert!(guard.permits("I understand."));
        let unknown = ReportGuard {
            missing: true,
            declined: false,
        };
        assert!(unknown.permits("How are you feeling?"));
        assert!(!unknown.permits("Okay. You told me about it."));
    }
}
