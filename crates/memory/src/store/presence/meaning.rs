//! Explicit review of a term in the most recent visitor statement. The
//! evidence guides search only. It cannot fill a fact.
use super::*;
mod commitment;
mod event;

#[derive(Default)]
pub(in crate::store) struct Meanings {
    arguments: Option<event::arguments::Arguments>,
    follow_events: bool,
    focused: Option<String>,
    commitment: Option<commitment::School>,
    challenges: BTreeMap<String, Vec<commitment::Receipt>>,
    spelling_support: Option<event::School>,
    school: Option<event::School>,
    targets: Option<event::Targets>,
    pending_event: Option<Option<event::Event>>,
    events: BTreeMap<String, Option<event::Event>>,
    check_direction: bool,
    pending_roles: BTreeSet<Relation>,
    roles: BTreeMap<String, BTreeSet<Relation>>,
    slot: bool,
    scopes: BTreeMap<u64, BTreeSet<Pair>>,
    grounded: bool,
    neighbors: BTreeMap<u64, BTreeSet<Pair>>,
    naming: BTreeMap<u64, BTreeMap<String, i32>>,
    turn: u64,
    latest: BTreeSet<String>,
    accepted: BTreeMap<String, (u64, BTreeSet<String>)>,
    revisions: BTreeMap<String, u64>,
}

// The directional roles follow the restricted experiment in #85, inspired
// by Joachim Lambek, The Mathematics of Sentence Structure (1958), §§2–3.
// https://doi.org/10.1080/00029890.1958.11989160
// This conservative check covers two simple marked nominals. Never infer
// symmetry, passive voice, or truth from a shared set of words.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Relation {
    modified: bool,
    subject: String,
    predicate: String,
    object: String,
}

fn relations(text: &str) -> BTreeSet<Relation> {
    use crate::tagger::closed;
    let mut result = BTreeSet::new();
    for clause in text.split([',', ':', '—', '(', ')']) {
        let words: Vec<_> = clause
            .split(|c: char| !c.is_alphanumeric())
            .filter(|word| !word.is_empty())
            .map(str::to_lowercase)
            .collect();
        // Pair adjacent nominal markers, with no fixed word window.
        // Treat a run of open-class modifiers as left modifiers of the
        // final head. Never step over a conjunction or an internal clause.
        let mut previous = None;
        for (right, token) in words.iter().enumerate() {
            if closed(token) != Some(Part::Marker) {
                continue;
            }
            let Some(left) = previous.replace(right) else {
                continue;
            };
            let [modifiers @ .., subject, predicate] = &words[left + 1..right] else {
                continue;
            };
            if modifiers.iter().any(|w| closed(w).is_some())
                || closed(subject).is_some()
                || !matches!(closed(predicate), None | Some(Part::Link))
            {
                continue;
            }
            let Some(object) = words[right + 1..]
                .iter()
                .take_while(|w| closed(w).is_none())
                .last()
            else {
                continue;
            };
            if subject != object {
                result.insert(Relation {
                    modified: !modifiers.is_empty() || object != &words[right + 1],
                    subject: subject.clone(),
                    predicate: predicate.clone(),
                    object: object.clone(),
                });
            }
        }
    }
    result
}

// Reuse the event school's validation of all five complete clauses.
pub(super) fn aligned_past(data: &str) -> Option<BTreeMap<String, String>> {
    let mut school = event::School::default();
    let mut pairs = BTreeMap::new();
    for line in data.lines() {
        if !school.learn(line) {
            return None;
        }
        let columns: Vec<_> = line.split('\t').collect();
        if let [_, past, _, _, emphatic] = columns.as_slice() {
            let earlier = event::words(past).get(1)?.clone();
            let base = event::words(emphatic).get(2)?.clone();
            if pairs
                .insert(base, earlier.clone())
                .is_some_and(|old| old != earlier)
            {
                return None;
            }
        }
    }
    Some(pairs)
}

pub(super) fn learned_links(data: &str) -> Option<BTreeSet<String>> {
    let mut school = event::School::default();
    for row in data.lines() {
        if row.split('\t').count() != 2 || !school.learn(row) {
            return None;
        }
    }
    Some(
        data.split_whitespace()
            .map(str::to_lowercase)
            .filter(|w| school.boundary(w))
            .collect(),
    )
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

// Direction matters here. Preserve only neighbor counts by lesson, never
// the example, and only for pairs touching a contrasting request word.
fn adjacent(text: &str) -> BTreeSet<Pair> {
    let words: Vec<_> = text
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect();
    words
        .windows(2)
        .map(|w| (w[0].clone(), w[1].clone()))
        .collect()
}

// A question word or participant can govern a distant operation. Record
// the directional relation only. Do not keep the intervening words.
fn scopes(text: &str) -> BTreeSet<Pair> {
    let mut governor = None;
    let mut result = BTreeSet::new();
    for w in text
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
    {
        let word = w.to_lowercase();
        let part = crate::tagger::closed(&word);
        if part == Some(Part::Asker)
            || (governor.is_none() && matches!(part, Some(Part::Speaker | Part::Listener)))
        {
            governor = Some(word);
        } else if let Some(head) = &governor {
            result.insert((head.clone(), word));
        }
    }
    result
}

impl Meanings {
    pub(super) fn disputes_report(&self, text: &str, action: &str) -> bool {
        self.school
            .as_ref()
            .zip(self.commitment.as_ref())
            .is_some_and(|(forms, school)| {
                school.assess(text, action, forms) == Some(commitment::Change::Disputed)
            })
    }

    fn keep_focus(&self, text: &str, eligible: bool) -> bool {
        let Some(label) = self.focused.as_ref() else {
            return false;
        };
        if !eligible {
            return false;
        }
        if text.trim_end().ends_with('?') {
            return self.project_argument(text).is_some();
        }
        let (Some(lessons), Some(school), Some(Some(event)), Some((_, evidence))) = (
            &self.arguments,
            &self.school,
            self.events.get(label),
            self.accepted.get(label),
        ) else {
            return false;
        };
        text.trim_end().ends_with('.')
            && !text.contains('?')
            && !lessons.competes(school, text, &event.action, self.commitment.as_ref())
            && !tokenize(text).any(|w| evidence.contains(&w) || self.accepted.contains_key(&w))
    }

    fn project_argument(&self, question: &str) -> Option<(&str, u64, usize, &str)> {
        let lessons = self.arguments.as_ref()?;
        let mentioned: BTreeSet<_> = tokenize(question)
            .filter(|w| self.accepted.contains_key(w))
            .collect();
        let indirect = lessons.reference(question);
        let (label, marker) = match mentioned.len() {
            1 if !self.follow_events || indirect.is_none() => {
                let name = mentioned.first()?;
                (name, name)
            }
            0 if self.follow_events && self.events.len() == 1 => {
                (self.focused.as_ref()?, indirect.as_ref()?)
            }
            _ => return None,
        };
        let event = self.events.get(label)?.as_ref()?;
        let (source, evidence) = self.accepted.get(label)?;
        let (word, n) =
            lessons.project(self.school.as_ref()?, event, marker, question, evidence)?;
        if !evidence.contains(word) || tokenize(question).any(|w| w == word) {
            return None;
        }
        Some((word, *source, n, &event.action))
    }

    pub(super) fn observe(&mut self, text: &str) {
        self.turn += 1;
        self.latest.clear();
        self.pending_roles.clear();
        self.pending_event = None;
        let eligible = single_affirmative(text);
        if let (Some(label), Some(school), Some(forms)) =
            (&self.focused, &self.commitment, &self.school)
        {
            let change = self
                .events
                .get(label)
                .and_then(Option::as_ref)
                .and_then(|event| school.assess(text, &event.action, forms));
            if let Some(kind) = change {
                if kind == commitment::Change::Disputed {
                    if let Some((source, _)) = self.accepted.remove(label) {
                        self.challenges.entry(label.clone()).or_default().push(
                            commitment::Receipt {
                                source,
                                revision: self.revisions[label],
                                challenged: self.turn,
                            },
                        );
                    }
                    self.roles.remove(label);
                    self.events.remove(label);
                }
                self.focused = None;
            }
        }
        if let Some(label) = self.focused.as_ref() {
            // A single unattributed statement may suspend the earlier source.
            // Never treat a question, quotation or embedded clause as a review.
            if text.trim_end().ends_with(['.', '!'])
                && sentences(text.trim()).count() == 1
                && !text.contains(['?', '"', '“', '”', '‘', '’', ':', ';', ',', '\n'])
            {
                let tokens = event::words(text);
                let terms: Vec<_> = tokens.iter().map(String::as_str).collect();
                if states::disputes_event(&terms) {
                    self.accepted.remove(label);
                    self.roles.remove(label);
                    self.events.remove(label);
                    self.focused = None;
                }
            }
        }
        if self.focused.is_some() && !self.keep_focus(text, eligible) {
            self.focused = None;
        }
        if eligible && text.trim_end().ends_with('?') {
            return;
        }
        let words: BTreeSet<_> = tokenize(text).collect();
        // A new statement about this term could correct it. Suspend the
        // earlier evidence until a person reviews the new use.
        self.accepted.retain(|term, _| !words.contains(term));
        self.events
            .retain(|term, _| self.accepted.contains_key(term));
        self.roles
            .retain(|term, _| self.accepted.contains_key(term));
        if eligible && !text.contains('?') {
            if self.check_direction {
                self.pending_roles = relations(text);
                self.pending_event = self
                    .school
                    .as_ref()
                    .and_then(|school| event::Event::read(text, school));
            }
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
            if self.check_direction {
                // A label itself is not an argument in its own meaning.
                let roles = self
                    .pending_roles
                    .iter()
                    .filter(|r| r.subject != term && r.object != term && r.predicate != term)
                    .cloned()
                    .collect();
                self.roles.insert(term.into(), roles);
            }
            if let Some(event) = self.pending_event.clone() {
                self.events.insert(term.into(), event);
            }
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
            self.roles.remove(term);
            self.events.remove(term);
        }
        if self.follow_events {
            self.focused = (accept
                && self.events.len() == 1
                && self.events.get(term).is_some_and(Option::is_some))
            .then(|| term.to_owned());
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

impl Meanings {
    // Keep only differences between two reviewed questions about the same
    // subject. A source can replace its own contribution, not multiply it.
    fn lesson(&mut self, id: u64, naming: &str, other: &str) -> bool {
        if ![naming, other]
            .iter()
            .all(|q| q.trim_end().ends_with('?') && single_affirmative(q))
        {
            return false;
        }
        let yes: BTreeSet<_> = tokenize(naming).collect();
        let no: BTreeSet<_> = tokenize(other).collect();
        if yes.is_disjoint(&no) || yes.difference(&no).next().is_none() {
            return false;
        }
        let delta: BTreeMap<_, _> = yes
            .symmetric_difference(&no)
            .map(|word| (word.clone(), if yes.contains(word) { 1 } else { -1 }))
            .collect();
        self.scopes.insert(
            id,
            scopes(naming)
                .into_iter()
                .filter(|(_, word)| delta.get(word) == Some(&1))
                .collect(),
        );
        let other_pairs = adjacent(other);
        self.neighbors.insert(
            id,
            adjacent(naming)
                .difference(&other_pairs)
                .filter(|(a, b)| delta.get(a) == Some(&1) || delta.get(b) == Some(&1))
                .cloned()
                .collect(),
        );
        if let Some(targets) = self.targets.as_mut() {
            targets.learn(id, naming, other);
        }
        self.naming.insert(id, delta);
        true
    }

    fn request_clues(&self, question: &str) -> Option<BTreeSet<String>> {
        if self.naming.is_empty()
            || !question.trim_end().ends_with('?')
            || !single_affirmative(question)
        {
            return None;
        }
        let mut clues = BTreeSet::new();
        let mut vote = 0i64;
        let pairs = adjacent(question);
        let governed = scopes(question);
        let mut positioned = false;
        for word in tokenize(question).collect::<BTreeSet<_>>() {
            if self.accepted.contains_key(&word) {
                return None;
            }
            let support: i64 = self
                .naming
                .values()
                .filter_map(|d| d.get(&word))
                .map(|&n| i64::from(n))
                .sum();
            if support.abs() >= 2 {
                vote += support;
                if support > 0
                    && self.neighbors.iter().any(|(id, examples)| {
                        (!self.slot
                            || self.scopes[id]
                                .intersection(&governed)
                                .any(|(_, operation)| operation == &word))
                            && examples
                                .intersection(&pairs)
                                .any(|(a, b)| a == &word || b == &word)
                    })
                {
                    positioned = true;
                }
            } else {
                clues.insert(word);
            }
        }
        if vote < 2 || (self.grounded && !positioned) {
            return None;
        }
        Some(clues)
    }

    fn identify(&self, question: &str) -> Option<(&str, u64, usize)> {
        let clues = self.request_clues(question)?;
        // The requested operation is separate from the clues identifying
        // its object. Multiple plausible labels leave the question open.
        let mut matches = self
            .accepted
            .iter()
            .filter_map(|(label, (turn, evidence))| {
                let n = clues.intersection(evidence).count();
                if n < 2 {
                    return None;
                }
                if let Some(event) = self.events.get(label) {
                    // Evaluate each binding before deciding that shared
                    // vocabulary makes the request ambiguous. Exact overlap
                    // remains the only count passed to the ordinary judge.
                    let event = event.as_ref()?;
                    if self.targets.as_ref().is_some_and(|t| !t.allows(question))
                        || !event.supports(question, self.school.as_ref()?)
                    {
                        return None;
                    }
                    // A supported change of inflection can account for the
                    // verb once. It cannot substitute for missing participants.
                    let aligned = n + usize::from(
                        !clues.contains(&event.action) && evidence.contains(&event.action),
                    );
                    if 2 * aligned <= clues.len().max(evidence.len()) {
                        return None;
                    }
                }
                Some((label.as_str(), *turn, n))
            });
        let found = matches.next()?;
        if self.events.contains_key(found.0) {
            return matches.next().is_none().then_some(found);
        }
        if self.grounded {
            let evidence = &self.accepted[found.0].1;
            // Require a majority on both sides. Repetition is one clue.
            if 2 * found.2 <= clues.len().max(evidence.len()) {
                return None;
            }
        }
        if let Some(roles) = self.roles.get(found.0).filter(|r| !r.is_empty()) {
            let asked = relations(question);
            // A head guessed inside a longer phrase is weak evidence.
            // It can flag an observed conflict, but missing it alone cannot
            // veto a proposal. Simple roles still need positive confirmation.
            if roles.iter().any(|r| {
                let mut matched = false;
                for q in &asked {
                    if r.object == q.subject && r.subject == q.object {
                        return true;
                    }
                    if r.subject == q.subject && r.object == q.object {
                        if q.predicate != r.predicate {
                            return true;
                        }
                        matched = true;
                    }
                }
                !r.modified && !matched
            }) {
                return None;
            }
        }
        matches.next().is_none().then_some(found)
    }
}

impl Local {
    /// Isolated trial of naming evidence in the final answer score.
    pub fn ground_names(&mut self) {
        self.meanings.get_or_insert_with(Meanings::default).grounded = true;
    }
    /// Compare a supported, one-word projection as an atomic value.
    pub fn name_slot(&mut self) {
        self.ground_names();
        self.meanings.as_mut().unwrap().slot = true;
    }
    /// Require matching participant roles for supported structures.
    pub fn check_name_direction(&mut self) {
        self.name_slot();
        self.meanings.as_mut().unwrap().check_direction = true;
    }
    /// Learn transformations from reviewed complete observations for this trial.
    pub fn event_school(&mut self, lessons: &str) -> bool {
        let mut school = event::School::default();
        if lessons.is_empty() || !lessons.lines().all(|line| school.learn(line)) {
            return false;
        }
        self.check_name_direction();
        self.meanings.as_mut().unwrap().school = Some(school);
        true
    }
    /// Start before the first reviewed contrast to keep source votes aligned.
    pub fn check_event_target(&mut self) -> bool {
        let Some(m) = self.meanings.as_mut() else {
            return false;
        };
        if m.school.is_none() || !m.naming.is_empty() {
            return false;
        }
        m.targets = Some(event::Targets::default());
        true
    }
    /// Learn which event participant a question requests in an offline trial.
    pub fn argument_school(&mut self, data: &str, weighted: bool) -> bool {
        let Some(m) = self.meanings.as_mut() else {
            return false;
        };
        let Some(school) = m.school.as_ref() else {
            return false;
        };
        let Some(lessons) = event::arguments::Arguments::learn(school, data, weighted) else {
            return false;
        };
        m.arguments = Some(lessons);
        true
    }
    /// Trial only. Additional spellings never authorize new event readings.
    pub fn support_action_forms(&mut self, data: &str) -> bool {
        let Some(m) = self.meanings.as_mut() else {
            return false;
        };
        if !m.arguments.as_ref().is_some_and(|a| a.weighted) {
            return false;
        }
        let mut school = event::School::default();
        if data.is_empty()
            || !data
                .lines()
                .all(|line| line.split('\t').count() == 5 && school.learn(line))
        {
            return false;
        }
        m.spelling_support = Some(school);
        true
    }
    /// Install a reviewed word-contrast school in this offline presence.
    pub fn commitment_school(&mut self, data: &str) -> bool {
        let Some(m) = self.meanings.as_mut() else {
            return false;
        };
        if !m.follow_events || m.turn != 0 {
            return false;
        }
        let Some(school) = commitment::School::learn(data) else {
            return false;
        };
        m.commitment = Some(school);
        true
    }
    /// Inspect source turn, review revision and challenge turn without chat text.
    pub fn challenged_source(&self, label: &str) -> Option<(u64, u64, u64)> {
        let receipt = self.meanings.as_ref()?.challenges.get(label)?.last()?;
        Some((receipt.source, receipt.revision, receipt.challenged))
    }
    /// Track one reviewed event across compatible turns in this presence.
    pub fn follow_reviewed_events(&mut self) {
        self.meanings
            .get_or_insert_with(Meanings::default)
            .follow_events = true;
    }
    /// A single projected participant, its source turn and distinct votes.
    pub fn reviewed_argument(&self, question: &str) -> Option<(&str, u64, usize)> {
        let (word, turn, votes, _) = self.meanings.as_ref()?.project_argument(question)?;
        Some((word, turn, votes))
    }
    /// Inspect the same projection before the turn commits.
    pub fn reviewed_name(&self, question: &str) -> Option<(&str, u64, usize)> {
        self.meanings.as_ref()?.identify(question)
    }
    /// A contrast can teach how to request a name, never which name to give.
    pub fn naming_lesson(&mut self, id: u64, naming: &str, other: &str) -> bool {
        self.meanings
            .as_mut()
            .is_some_and(|m| m.lesson(id, naming, other))
    }
}

impl MemoryStore {
    /// Read the existing response evidence for one spelling in an offline probe.
    pub fn action_information(&self, word: &str) -> Option<f64> {
        self.all.voice.subject_information(word)
    }
    /// Use the ordinary judge for an offline single-argument proposal.
    /// Credit a verified local binding by the information of its action,
    /// discounted by the number of distinct structural observations.
    pub fn argument_proposal(&self, question: &str) -> Option<(String, f64, Option<f64>)> {
        if let Some(option) = self.requirement_proposal(question) {
            return Some(option);
        }
        let m = self.local.as_ref()?.meanings.as_ref()?;
        let (word, _, votes, action) = m
            .project_argument(question)
            .or_else(|| self.local.as_ref()?.roles.ordinary_answer(question))?;
        let reliability = votes as f64 / (votes as f64 + 1.);
        let information = self
            .action_information(action)
            .or_else(|| {
                m.spelling_support
                    .as_ref()?
                    .family_support(action, |form| self.action_information(form))
            })
            .unwrap_or_default();
        if m.arguments.as_ref()?.weighted && information > 0. {
            Some((
                word.to_owned(),
                information * reliability,
                Some(reliability.ln()),
            ))
        } else {
            Some((word.to_owned(), 0., None))
        }
    }
    /// Dice overlap times mean information in the settled voice. Unseen
    /// words give no weight. This is a score, not a factual probability.
    pub fn naming_support(&self, question: &str) -> (f64, Option<f64>) {
        let Some(m) = self
            .local
            .as_ref()
            .and_then(|l| l.meanings.as_ref())
            .filter(|m| m.grounded)
        else {
            return (0., None);
        };
        let Some((term, _, matched)) = m.identify(question) else {
            return (0., None);
        };
        let evidence = &m.accepted[term].1;
        let words: BTreeSet<_> = tokenize(question)
            .filter(|w| {
                m.naming
                    .values()
                    .filter_map(|v| v.get(w))
                    .map(|&v| i64::from(v))
                    .sum::<i64>()
                    .abs()
                    < 2
            })
            .collect();
        let information: f64 = words
            .intersection(evidence)
            .filter_map(|w| self.all.voice.subject_information(w))
            .sum();
        let scale = 2. / (words.len() + evidence.len()) as f64;
        // A label has no internal joins. Score how tightly the reviewed
        // definition and this request fit instead. Zero support cannot qualify.
        let cohesion = (m.slot && information > 0.).then(|| (matched as f64 * scale).ln());
        (information * scale, cohesion)
    }
    /// Local suggestion, source visitor turn and count of distinct clues.
    pub fn reviewed_name(&self, question: &str) -> Option<(&str, u64, usize)> {
        self.local.as_ref()?.reviewed_name(question)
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

#[cfg(test)]
mod naming_tests {
    use super::*;

    fn lesson(m: &mut Meanings, id: u64) {
        let (question, alternative) = match id {
            1 => (
                "Which glorp fits the woven bag?",
                "Which dye fits the woven bag?",
            ),
            _ => (
                "Which glorp describes the silk hat?",
                "Which dye colors the silk hat?",
            ),
        };
        assert!(m.lesson(id, question, alternative));
    }

    #[test]
    fn reverse_lookup_requires_both_a_learned_operation_and_an_unambiguous_subject() {
        let mut m = Meanings::default();
        let q = "Which glorp fits a copper wheel?";
        m.observe("A ravell is a copper wheel.");
        assert!(m.review("ravell", 1, 1, true));
        assert!(m.identify(q).is_none());
        for _ in 0..20 {
            lesson(&mut m, 1);
        }
        assert!(m.identify(q).is_none());
        lesson(&mut m, 2);
        assert_eq!(m.identify(q), Some(("ravell", 1, 2)));
        for invalid in [
            "Which glorp matches copper copper?",
            "What is a copper wheel?",
            "Which dye fits a copper wheel?",
            "Which glorp or dye fits the copper wheel?",
            "Which glorp fits a copper wheel called ravell?",
            "Which glorp fits a copper wheel",
            "Someone said “which glorp matches a copper wheel?”",
            "Which glorp never fits a copper wheel?",
            "A copper wheel. Which glorp fits it?",
        ] {
            assert!(m.identify(invalid).is_none(), "{invalid}");
        }
        m.observe("A dovren is a copper wheel with spokes.");
        assert!(m.review("dovren", 2, 1, true));
        assert!(m.identify(q).is_none());
        assert!(m.review("ravell", 1, 2, false));
        assert_eq!(m.identify(q), Some(("dovren", 2, 2)));
        assert!(m.lesson(1, "Which dye suits the hat?", "Which glorp suits the hat?"));
        assert!(m.identify(q).is_none());
    }

    #[test]
    fn grounding_requires_a_request_neighbor_and_two_sided_coverage() {
        let mut m = Meanings::default();
        lesson(&mut m, 1);
        lesson(&mut m, 2);
        m.observe("A ravell is a copper wheel.");
        assert!(m.review("ravell", 1, 1, true));
        let displaced = "Will the copper wheel roll past glorp today?";
        let incidental = "Which glorp fits a copper wheel under a wooden desk?";
        let good = "Which glorp fits a copper wheel?";
        assert!(m.identify(displaced).is_some());
        assert!(m.identify(incidental).is_some());
        m.grounded = true;
        assert_eq!(m.identify(good), Some(("ravell", 1, 2)));
        assert!(m.identify(displaced).is_none());
        assert!(m.identify(incidental).is_none());
        assert!(m
            .identify("Which glorp fits copper copper copper?")
            .is_none());
        m.observe("A ravell is a copper wheel beside a garden shed.");
        assert!(m.review("ravell", 2, 2, true));
        assert!(m.identify(good).is_none());
        assert_eq!(
            m.identify("Which glorp fits a copper wheel beside a garden shed?"),
            Some(("ravell", 2, 5))
        );
        assert!(m.review("ravell", 2, 3, false));
        assert!(m
            .identify("Which glorp fits a copper wheel beside a garden shed?")
            .is_none());
    }

    #[test]
    fn grounding_preserves_competition_between_reversed_roles() {
        for reversed in [false, true] {
            let mut m = Meanings {
                grounded: true,
                ..Default::default()
            };
            lesson(&mut m, 1);
            lesson(&mut m, 2);
            let mut declarations = [
                ("avrel", "Avrel means a cat chasing a bird."),
                ("lerav", "Lerav means a bird chasing a cat."),
            ];
            if reversed {
                declarations.reverse();
            }
            for (i, (label, text)) in declarations.into_iter().enumerate() {
                m.observe(text);
                assert!(m.review(label, i as u64 + 1, 1, true));
            }
            assert!(m
                .identify("Which glorp describes a bird chasing a cat?")
                .is_none());
            assert!(m
                .identify("Which glorp describes a cat chasing a bird?")
                .is_none());
        }
    }

    #[test]
    fn naming_operation_requires_compatible_question_and_neighbor_in_one_lesson() {
        let mut m = Meanings {
            grounded: true,
            ..Default::default()
        };
        assert!(m.lesson(
            11,
            "What did I call the paper kite?",
            "Where did I fly the paper kite?"
        ));
        assert!(m.lesson(
            12,
            "What do you call the tall ship?",
            "Where do you keep the tall ship?"
        ));
        m.observe("A vilven is a metal lantern with a glass door.");
        assert!(m.review("vilven", 1, 1, true));
        let description = "What did I call the metal lantern with a glass door?";
        let shifted = "Can I call the metal lantern with a glass door safe?";
        assert!(m.identify(shifted).is_some());
        m.slot = true;
        assert_eq!(m.identify(description), Some(("vilven", 1, 4)));
        assert!(m.identify(shifted).is_none());
        assert!(m
            .identify("Does the metal lantern with a glass door need a call?")
            .is_none());
        assert!(m.review("vilven", 1, 2, false));
        assert!(m.identify(description).is_none());
    }

    #[test]
    fn reviewed_request_patterns_refresh_by_source_without_phrases() {
        let mut m = Meanings {
            grounded: true,
            slot: true,
            ..Default::default()
        };
        for i in 1..=2 {
            lesson(&mut m, i);
        }
        for i in 0..32 {
            assert!(m.lesson(
                1,
                "Which glorp fits the woven bag?",
                "Which dye fits the woven bag?"
            ));
            assert_eq!(m.scopes[&1].len(), 1);
            assert_eq!(m.neighbors[&1].len(), 2);
            m.observe("A naver is a smooth copper wheel.");
            assert!(m.review("naver", i + 1, i + 1, true));
            assert_eq!(
                m.identify("Which glorp fits a smooth copper wheel?"),
                Some(("naver", i + 1, 3))
            );
        }
        assert!(m.lesson(
            1,
            "Which dye suits the wheel?",
            "Which glorp suits the wheel?"
        ));
        assert!(m
            .identify("Which glorp fits a smooth copper wheel?")
            .is_none());
        assert!(m.scopes[&1].iter().all(|(_, word)| word != "glorp"));
        assert!(m.neighbors[&1]
            .iter()
            .all(|(a, b)| a != "glorp" && b != "glorp"));
    }

    #[test]
    fn current_relation_supersedes_prior_roles_and_suspends_on_uncertainty() {
        let mut local = Local::default();
        local.check_name_direction();
        let m = local.meanings.as_mut().unwrap();
        lesson(m, 1);
        lesson(m, 2);
        let first = "Which glorp describes a teacher helping a student?";
        let other = "Which glorp describes a student helping a teacher?";
        m.observe("A thavel means a teacher helping a student.");
        assert!(m.review("thavel", 1, 1, true));
        assert_eq!(m.roles["thavel"].len(), 1);
        assert!(m.identify(first).is_some());
        assert!(m.identify(other).is_none());
        assert!(m
            .identify("Which glorp describes a teacher ignoring a student?")
            .is_none());
        assert!(m
            .identify("Which glorp describes a teacher helping students?")
            .is_none());
        assert!(m.identify("Which glorp describes a teacher helping a student and a student helping a teacher?").is_none());
        m.observe("A thavel means a student helping a teacher.");
        assert!(m.roles.is_empty());
        assert!(m.identify(other).is_none());
        assert!(m.review("thavel", 2, 2, true));
        assert!(m.identify(first).is_none());
        assert!(m.identify(other).is_some());
        assert!(!m.review("thavel", 1, 3, false));
        assert!(m.review("thavel", 2, 3, false));
        assert!(m.roles.is_empty());
        assert!(m.identify(other).is_none());
        m.observe("The kettle is boiling.");
        assert!(m.pending_roles.is_empty());
    }

    #[test]
    fn ordered_roles_require_explicit_markers_and_an_intact_clause() {
        for left in ["a", "the", "this", "each"] {
            for right in ["a", "the", "that", "every"] {
                for predicate in ["helping", "below", "following", "near"] {
                    let text = format!("{left} bird {predicate} {right} fox");
                    let found = relations(&text);
                    assert_eq!(found.len(), 1);
                    let r = found.first().unwrap();
                    assert_eq!(r.subject, "bird");
                    assert_eq!(r.predicate, predicate);
                    assert_eq!(r.object, "fox");
                    for stop in [",", ":", "—", "(", ")"] {
                        let split = format!("{left} bird {stop} {predicate} {right} fox");
                        assert!(relations(&split).is_empty());
                    }
                }
            }
        }
    }

    #[test]
    fn modified_roles_still_block_conflicting_actions_and_inversions() {
        let mut local = Local::default();
        local.check_name_direction();
        let m = local.meanings.as_mut().unwrap();
        lesson(m, 1);
        lesson(m, 2);
        for (i, (a, b)) in [("young ", ""), ("", "quiet "), ("young ", "quiet ")]
            .into_iter()
            .enumerate()
        {
            m.observe(&format!(
                "A thavel means a {a}teacher helping a {b}student."
            ));
            let rev = i as u64 + 1;
            assert!(m.review("thavel", rev, rev, true));
            let close = format!("Which glorp describes a {a}teacher helping a {b}student?");
            assert!(m.identify(&close).is_some(), "{close}");
            // With two omissions, only three of six clues remain (including
            // the definition verb), below the strict majority threshold.
            assert_eq!(
                m.identify("Which glorp describes a teacher helping a student?")
                    .is_some(),
                a.is_empty() || b.is_empty(),
                "{close}"
            );
            for q in [
                "Which glorp describes a teacher ignoring a student?",
                "Which glorp describes a student helping a teacher?",
                "Which glorp describes a quiet student helping a young teacher?",
                "Which glorp describes a young teacher ignoring a quiet student?",
            ] {
                assert!(m.identify(q).is_none(), "{a} / {b} / {q}");
            }
        }
    }

    #[test]
    fn added_modifiers_preserve_both_heads_and_direction() {
        for a in ["", "young ", "quiet young ", "tall quiet young "] {
            for b in ["", "small ", "calm small ", "quick calm small "] {
                for verb in ["chasing", "watching", "behind", "below"] {
                    let learned = relations(&format!("The {a}dog {verb} a {b}cat."));
                    assert_eq!(learned.len(), 1);
                    let same = relations(&format!("What do you call a {b}dog {verb} the {a}cat?"));
                    let reversed =
                        relations(&format!("What do you call a {b}cat {verb} the {a}dog?"));
                    assert!(learned == same);
                    assert!(learned.is_disjoint(&reversed));
                }
            }
        }
    }

    #[test]
    fn invalid_contrasts_never_replace_earlier_evidence() {
        let mut m = Meanings::default();
        lesson(&mut m, 1);
        let before = m.naming.clone();
        for (left, right) in [
            ("Which glorp fits the bag?", "Which glorp fits the bag?"),
            ("Which glorp fits the bag?", "How hot was dinner?"),
            ("Which glorp fits the bag?", "What about a bag..."),
            ("Which glorp fits it? A bag?", "What is a bag?"),
        ] {
            assert!(!m.lesson(1, left, right));
            assert_eq!(m.naming, before);
        }
        assert!(!m.naming[&1].contains_key("bag"));
    }
}
