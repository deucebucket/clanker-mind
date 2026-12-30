//! Volatile role bindings. Only user reports can supply an actor. No sentence,
//! generated candidate, or shared association counts as a witness.
use super::*;
mod ordinary;

type Key = (String, String);
type Binding = (String, Option<String>, ordinary::Details);
type Witnesses = BTreeMap<Binding, u64>;

// A pronoun can only revise the immediately preceding single report. Keep
// its identity separate from recency, which also changes on retrieval.
type Focus = (Key, Binding);

/// A source qualified a previous assertion without denying it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Suspension {
    details: ordinary::Details,
    /// Person named in the original report.
    pub actor: String,
    /// Time modifier of that report, if any.
    pub when: Option<String>,
    /// Earlier report and later qualification, in local user-turn order.
    pub report: u64,
    /// Turn on which certainty was withdrawn.
    pub doubt: u64,
    /// A fresh assertion or denial can settle this suspension.
    pub resolved: Option<u64>,
}

#[derive(Default)]
pub(super) struct Roles {
    pub enabled: bool,
    ordinary: Option<ordinary::School>,
    question: Option<ordinary::Request>,
    paragraphs: bool,
    pub(super) forms: PastForms,
    turn: u64,
    touched: BTreeMap<Key, u64>,
    recent: BTreeMap<Key, Witnesses>,
    older: BTreeMap<Key, Witnesses>,
    pub receipt: Option<RoleReceipt>,
    differences: Vec<Disagreement>,
    retired: BTreeMap<Key, Witnesses>,
    focus: Option<Focus>,
    revisions: BTreeMap<Key, Vec<Suspension>>,
}

/// Provenance for an actor lookup. Multiple values leave the request open.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoleReceipt {
    /// The action named by the user.
    pub action: String,
    /// The affected object.
    pub object: String,
    /// Distinct reported actors and most recent supporting user-turn numbers.
    pub witnesses: Vec<(String, u64)>,
    /// Retain time qualifiers with their own actors and report turns.
    pub bindings: Vec<(String, Option<String>, u64)>,
    /// Whether the current subject index missed and required older context.
    pub older: bool,
    /// Actors explicitly withdrawn and their withdrawal turns.
    pub withdrawn: Vec<(String, u64)>,
    /// Source changes for this relation, including resolved uncertainty.
    pub revisions: Vec<Suspension>,
}

// Joachim Lambek, The Mathematics of Sentence Structure (1958), §5 p.160,
// doi:10.1080/00029890.1958.11989160. A time modifier may take a sentence
// to its right (s/s) or left (s\s). This restricted application keeps the
// modifier on the resulting relation. The time index and choice of eligible
// adverbs are ours. No tense, date arithmetic or factuality follows from this.
fn scope<'a>(text: &str, p: &'a Parsed) -> Option<(&'a [crate::Tagged], Option<String>)> {
    if crate::boundary(text) != crate::Boundary::Closed
        || text
            .trim()
            .trim_end_matches(['.', '!', '?'])
            .contains(['.', '!', '?', ':', ';', '“', '”', '"'])
    {
        return None;
    }
    let time = |w: &crate::Tagged| {
        w.part == Part::When && matches!(w.word.as_str(), "today" | "yesterday")
    };
    let words = p.words.as_slice();
    match words {
        [t, body @ ..]
            if time(t)
                && text.split_once(',').is_none_or(|(a, b)| {
                    a.trim().eq_ignore_ascii_case(&t.word) && !b.contains(',')
                }) =>
        {
            Some((body, Some(t.word.clone())))
        }
        [body @ .., t]
            if time(t)
                && text.split_once(',').is_none_or(|(a, b)| {
                    !a.contains(',')
                        && b.trim()
                            .trim_end_matches(['.', '!', '?'])
                            .eq_ignore_ascii_case(&t.word)
                }) =>
        {
            Some((body, Some(t.word.clone())))
        }
        _ if !text.contains(',') => Some((words, None)),
        _ => None,
    }
}
fn relation(text: &str, p: &Parsed) -> Option<(Key, String, Option<String>)> {
    let (words, when) = scope(text, p)?;
    let [head, action, marker, object] = words else {
        return None;
    };
    if marker.part != Part::Marker
        || object.part != Part::Thing
        || !matches!(action.part, Part::Action | Part::Thing)
        || denied(p)
    {
        return None;
    }
    if p.question {
        if head.part != Part::Asker || head.word != "who" {
            return None;
        }
    } else if head.part != Part::Thing
        || action.part != Part::Action
        || p.actor.as_ref() != Some(&head.word)
    {
        return None;
    }
    Some((
        (action.word.clone(), object.word.clone()),
        head.word.clone(),
        when,
    ))
}
// Narrow grammatical scope, not a keyword trigger. Require the speaker's
// present uncertainty and a complete proposition about the previous report.
// An omitted referent, another speaker or an embedded new event cannot bind.
pub(super) fn qualifies_previous(text: &str, p: &Parsed) -> bool {
    if text.trim().starts_with(['\'', '’'])
        || text
            .trim()
            .trim_end_matches(['.', '!'])
            .ends_with(['\'', '’'])
        || text
            .trim()
            .trim_end_matches(['.', '!'])
            .chars()
            .any(|c| !c.is_alphanumeric() && !c.is_whitespace() && !matches!(c, '\'' | '’'))
    {
        return false;
    }
    let words: Vec<_> = p.words.iter().map(|w| w.word.as_str()).collect();
    let tail = match words.as_slice() {
        ["i", "am", body @ ..] | ["i'm", body @ ..] => match body {
            ["not", "sure" | "certain" | "confident", "if" | "whether" | "that", rest @ ..]
            | ["uncertain" | "unsure", "if" | "whether", rest @ ..] => rest,
            _ => return false,
        },
        ["i", "doubt", rest @ ..] => rest,
        _ => return false,
    };
    matches!(
        tail,
        [
            "that" | "this" | "it",
            "is" | "was",
            "true" | "correct" | "accurate"
        ] | ["that" | "this" | "it", "happened"]
    )
}
impl Roles {
    pub(super) fn lookup(&self, text: &str, p: &Parsed) -> Option<RoleReceipt> {
        if !self.enabled || !p.question {
            return None;
        }
        let (key, _, when) = relation(text, p)?;
        if self.ordinary.is_some() && self.ordinary_answer(text).is_none() {
            return None;
        }
        let older = !self.recent.contains_key(&key);
        let found = self.recent.get(&key).or_else(|| self.older.get(&key))?;
        let collect = |items: &Witnesses| {
            let mut latest = BTreeMap::new();
            for ((name, time, d), turn) in items {
                if d.uncertain {
                    continue;
                }
                if when.is_none() || time == &when {
                    let n = latest.entry(name.clone()).or_insert(0u64);
                    *n = (*n).max(*turn);
                }
            }
            latest.into_iter().collect::<Vec<_>>()
        };
        let bindings = found
            .iter()
            .filter(|((_, time, d), _)| !d.uncertain && (when.is_none() || time == &when))
            .map(|((a, t, _), n)| (a.clone(), t.clone(), *n))
            .collect();
        let withdrawn = self.retired.get(&key).map(collect).unwrap_or_default();
        let witnesses = collect(found);
        let revisions: Vec<_> = self
            .revisions
            .get(&key)
            .into_iter()
            .flatten()
            .filter(|r| when.is_none() || r.when == when)
            .cloned()
            .collect();
        if witnesses.is_empty() && withdrawn.is_empty() && revisions.is_empty() {
            return None;
        }
        Some(RoleReceipt {
            revisions,
            withdrawn,
            bindings,
            action: key.0,
            object: key.1,
            older,
            witnesses,
        })
    }
    fn settle(&mut self, key: &Key, actor: &Binding, repair: bool) -> bool {
        let mut changed = false;
        if let Some(log) = self.revisions.get_mut(key) {
            for r in log {
                if r.resolved.is_none()
                    && r.details == actor.2
                    && r.when == actor.1
                    && (repair || r.actor == actor.0)
                {
                    changed = true;
                    r.resolved = Some(self.turn);
                }
            }
        }
        changed
    }

    fn suspend(&mut self, (key, actor): Focus) {
        let Some(report) = self
            .recent
            .get_mut(&key)
            .or_else(|| self.older.get_mut(&key))
            .and_then(|w| w.remove(&actor))
        else {
            return;
        };
        self.revisions.entry(key).or_default().push(Suspension {
            details: actor.2,
            actor: actor.0,
            when: actor.1,
            report,
            doubt: self.turn,
            resolved: None,
        });
    }

    fn retract(&mut self, text: &str, p: &Parsed) {
        let Some((words, when)) = scope(text, p) else {
            return;
        };
        let (head, verb, marker, object) = match words {
            [head, aux, neg, v, m, o] if aux.word == "did" && neg.word == "not" => (head, v, m, o),
            [head, aux, v, m, o] if aux.word == "didn't" => (head, v, m, o),
            _ => return,
        };
        if marker.part != Part::Marker || object.part != Part::Thing {
            return;
        }
        // Use reviewed forms before the regular spelling fallback. No prefix matches.
        let stem = &verb.word;
        let past = self
            .forms
            .resolve(stem)
            .map(str::to_owned)
            .unwrap_or_else(|| {
                if stem.ends_with('e') {
                    format!("{stem}d")
                } else {
                    format!("{stem}ed")
                }
            });
        {
            let key = (past, object.word.clone());
            let id = (
                head.word.clone(),
                when.clone(),
                ordinary::Details::default(),
            );
            let was_suspended = self.settle(&key, &id, false);
            if let Some(w) = self
                .recent
                .get_mut(&key)
                .or_else(|| self.older.get_mut(&key))
            {
                if w.remove(&id).is_some() || was_suspended {
                    self.retired.entry(key).or_default().insert(id, self.turn);
                }
            }
        }
    }
    pub(super) fn commit(
        &mut self,
        text: &str,
        base: &Weights,
        meanings: Option<&meaning::Meanings>,
    ) {
        if !self.enabled {
            return;
        }
        self.turn += 1;
        let previous = self.focus.take();
        self.differences = compare_self(text, base, self.turn);
        let p = tag(text, &base.kinds);
        self.receipt = self.lookup(text, &p);
        // Age is a retrieval cost, never a deletion or a reliability score.
        let stale: Vec<_> = self
            .touched
            .iter()
            .filter(|(_, n)| self.turn - **n > 4)
            .map(|(k, _)| k.clone())
            .collect();
        for key in stale {
            self.touched.remove(&key);
            if let Some(v) = self.recent.remove(&key) {
                self.older.insert(key, v);
            }
        }
        if let Some(r) = &self.receipt {
            let k = (r.action.clone(), r.object.clone());
            self.touched.insert(k.clone(), self.turn);
            if let Some(v) = self.older.remove(&k) {
                self.recent.insert(k, v);
            }
        }
        if p.question && self.ordinary.is_some() {
            // Multiple witnesses can now originate on a single turn.
            self.focus = self.ordinary_focus(text);
        }
        // Retain only a successful scoped question's slots. Any other
        // turn cuts the chain, including an unresolved reference.
        self.question = self.next_question(text);
        if p.question || crate::boundary(text) != crate::Boundary::Closed {
            return;
        }
        let single = sentences(text.trim()).count() == 1;
        if let Some(focus) = previous.as_ref().filter(|(key, _)| {
            (single && qualifies_previous(text, &p))
                || (self.ordinary.is_some()
                    && meanings.is_some_and(|m| m.disputes_report(text, &key.0)))
        }) {
            self.suspend(focus.clone());
            return;
        }
        if !single && self.paragraphs {
            // Parse the entire message before mutating anything. A
            // quotation, reversal, condition or unsupported sentence
            // can change how an earlier sentence should be interpreted.
            let Some(school) = self.ordinary.as_ref() else {
                return;
            };
            let mut batch = Vec::new();
            for sentence in sentences(text.trim()) {
                let sentence = sentence.trim();
                let Some((key, name, when, details)) = school
                    .report(sentence, base)
                    .or_else(|| school.continuation(sentence, batch.last()?, base))
                else {
                    return;
                };
                let parsed = tag(sentence, &base.kinds);
                if parsed.question || denied(&parsed) || details.uncertain {
                    return;
                }
                batch.push((key, (name, when, details)));
            }
            for (key, actor) in batch {
                self.record_report(key, actor, false);
            }
            return;
        }
        for sentence in sentences(text) {
            // A discourse repair must supply a complete replacement relation.
            // A second ordinary assertion stays ambiguous.
            let repair = sentence
                .split_once(',')
                .filter(|(lead, _)| lead.trim().eq_ignore_ascii_case("actually"));
            let body = repair.map_or(sentence, |(_, body)| body.trim());
            let p = tag(body, &base.kinds);
            if p.question {
                continue;
            }
            if let Some((key, actor, time, scope)) =
                self.ordinary.as_ref().and_then(|s| s.denial(body, base))
            {
                if single {
                    let removed = self
                        .recent
                        .get(&key)
                        .or_else(|| self.older.get(&key))
                        .into_iter()
                        .flat_map(|w| w.keys())
                        .filter(|(a, t, details)| {
                            a == &actor && (time.is_none() || t == &time) && scope.matches(details)
                        })
                        .cloned()
                        .collect::<Vec<_>>();
                    for id in removed {
                        self.suspend((key.clone(), id));
                    }
                }
                continue;
            }
            if denied(&p) {
                self.retract(body, &p);
                continue;
            }
            let observed = if let Some(school) = &self.ordinary {
                if !single {
                    continue;
                }
                school.report(body, base)
            } else {
                relation(body, &p).map(|(k, a, t)| (k, a, t, ordinary::Details::default()))
            };
            if let Some((key, name, when, detail)) = observed {
                // An explicit correction only replaces the same event scope.
                // A weak reading can compete but cannot retire a witness.
                let replace = repair.is_some() && !detail.uncertain;
                let actor = (name, when.clone(), detail);
                if replace && self.ordinary.is_some() {
                    if let Some((old, prior)) = &previous {
                        if prior.1 == when
                            && prior.2 == actor.2
                            && old.0 == key.0
                            && old.1 != key.1
                            && (prior.0 == actor.0 || (old.1 == actor.0 && prior.0 == key.1))
                        {
                            self.suspend((old.clone(), prior.clone()));
                        }
                    }
                }
                if single {
                    self.focus = Some((key.clone(), actor.clone()));
                }
                self.record_report(key, actor, replace);
            }
        }
    }
    fn record_report(&mut self, key: Key, actor: Binding, replace: bool) {
        self.settle(&key, &actor, replace);
        self.touched.insert(key.clone(), self.turn);
        let prior = self.older.remove(&key).unwrap_or_default();
        let active = self.recent.entry(key.clone()).or_insert(prior);
        if replace {
            let affected = |n: &Binding| n.1 == actor.1 && n.2 == actor.2;
            for name in active.keys().filter(|n| affected(n) && **n != actor) {
                self.retired
                    .entry(key.clone())
                    .or_default()
                    .insert(name.clone(), self.turn);
            }
            active.retain(|n, _| !affected(n));
        }
        if let Some(old) = self.retired.get_mut(&key) {
            old.remove(&actor);
        }
        active.insert(actor, self.turn);
    }
}
impl Local {
    /// Enable explicit indexing for this trial only.
    pub fn enable_roles(&mut self) {
        self.roles.enabled = true;
    }
    /// Evidence used for the most recent lookup, including ambiguous reports.
    pub fn role_receipt(&self) -> Option<&RoleReceipt> {
        self.roles.receipt.as_ref()
    }
}
impl MemoryStore {
    /// Project an unambiguous bound variable into the candidate pool.
    pub fn reported_actor(&self, text: &str) -> Option<String> {
        // Ordinary reports already enter through the weighted proposal.
        let roles = &self.local.as_ref()?.roles;
        if roles.ordinary.is_some() {
            return None;
        }
        let receipt = roles.lookup(text, &self.parse(text))?;
        let [(word, _)] = receipt.witnesses.as_slice() else {
            return None;
        };
        Some(word.clone())
    }
}

/// Incompatible current claims about a known attribute. This is a reason to
/// check the evidence, never a verdict about a speaker or their intentions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Disagreement {
    /// One established attribute on the mind's own record.
    pub attribute: String,
    /// Single value explicitly initialized through know_self.
    pub initialized: String,
    /// The alternative just attributed to this mind by the speaker.
    pub reported: String,
    /// One-based position in this private chat.
    pub turn: u64,
}

fn compare_self(text: &str, base: &Weights, turn: u64) -> Vec<Disagreement> {
    if crate::boundary(text) != crate::Boundary::Closed || text.contains(['“', '”', '"', '?', '‘'])
    {
        return vec![];
    }
    let mut differences = Vec::new();
    for sentence in sentences(text) {
        let p = tag(sentence, &base.kinds);
        if p.question || denied(&p) || sentence.contains([',', ':', ';']) {
            continue;
        }
        let [subject, attribute, verb, value] = p.words.as_slice() else {
            continue;
        };
        if subject.part != Part::Listener
            || verb.part != Part::Helper
            || !matches!(value.part, Part::Thing | Part::Describer | Part::Action)
        {
            continue;
        }
        let Some(fact) = base
            .own
            .get(&attribute.word)
            .filter(|f| f.lived && f.verb == verb.word)
        else {
            continue;
        };
        if !fact.value.chars().all(char::is_alphanumeric) {
            continue;
        }
        for c in claims(sentence, &base.names) {
            if c.owner == Owner::Listener
                && c.thing == attribute.word
                && c.value.to_lowercase() == value.word
                && fact.value.to_lowercase() != value.word
            {
                differences.push(Disagreement {
                    attribute: c.thing,
                    initialized: fact.value.clone(),
                    reported: c.value,
                    turn,
                });
            }
        }
    }
    differences
}
impl Local {
    /// Only available for the latest committed chat turn.
    pub fn disagreements(&self) -> &[Disagreement] {
        &self.roles.differences
    }
}

impl MemoryStore {
    /// Inspect questions without changing chat scores, history or training.
    pub fn question_paths(
        &self,
        receipt: &RoleReceipt,
        prompt: &str,
        coherent: bool,
    ) -> Vec<(f64, String)> {
        if receipt.witnesses.len() == 1 {
            return Vec::new();
        }
        self.gap_question_paths([&receipt.action, &receipt.object], prompt, coherent)
    }

    /// Compare productive question positions without inserting a draft.
    pub fn nominal_questions(
        &self,
        target: &str,
        role: crate::QuestionRole,
        prompt: &str,
    ) -> Vec<(usize, f64, String)> {
        let pull = HashMap::new();
        let moment = Moment {
            text: prompt,
            felt: Vadugwi::NEUTRAL,
            earlier: None,
            pull: &pull,
            own_name: None,
            names: &self.all.names,
        };
        self.all
            .voice
            .nominal_questions(&self.all.kinds, &moment, target, role)
    }

    /// Read-only search from an unresolved pair of word roles. No generated
    /// question becomes an observation or participates in the current reply.
    pub fn gap_question_paths(
        &self,
        anchors: [&str; 2],
        prompt: &str,
        coherent: bool,
    ) -> Vec<(f64, String)> {
        let pull = HashMap::new();
        let moment = Moment {
            text: prompt,
            felt: Vadugwi::NEUTRAL,
            earlier: None,
            pull: &pull,
            own_name: None,
            names: &self.all.names,
        };
        self.all.voice.questions(&moment, anchors, coherent)
    }
}

impl MemoryStore {
    /// Counts of statement endings after linking contexts, number of distinct
    /// contexts, and competing infinitive, modal or noun evidence.
    pub fn state_evidence(&self, word: &str) -> (u64, usize, u64) {
        self.all.voice.state_evidence(word)
    }
}

impl MemoryStore {
    /// Snapshot candidates before a frozen trial. Require evidence in
    /// multiple linking contexts and more support than competing uses.
    pub fn state_predicates(&self) -> Vec<&str> {
        self.all
            .voice
            .words()
            .iter()
            .map(String::as_str)
            .filter(|word| {
                if word.is_empty() || !word.chars().all(char::is_alphabetic) {
                    return false;
                }
                self.all.voice.state_candidate(word)
            })
            .collect()
    }
}
