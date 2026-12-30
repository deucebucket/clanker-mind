//! Private, volatile evidence for an experimental conversation. A reviewed
//! word association can influence recall across chats. It cannot fill a fact,
//! train speech, publish a user's affect, or count a generated observation.
use super::*;
use std::{collections::BTreeSet, sync::Arc, time::Duration};

mod frames;
mod predicate_school;
pub use predicate_school::PredicateSchool;
pub use frames::AffectFrame;
mod choice;
mod meaning;
mod ownership;
mod thread_roles;
mod topics;
pub use ownership::OwnershipGuard;
mod states;
pub use states::{Inquiry, ReportGuard, StateReport};
mod attributes;
pub use attributes::{AttributeSchool, Attributes};
mod forms;
pub use forms::PastForms;
mod roles;
pub use roles::{Disagreement, RoleReceipt, Suspension};

type Pair = (String, String);
type Links<T> = BTreeMap<String, BTreeMap<String, T>>;
fn key(a: &str, b: &str) -> Pair {
    if a < b {
        (a.into(), b.into())
    } else {
        (b.into(), a.into())
    }
}

#[derive(Default)]
struct Evidence {
    count: u32,
    total: Raw,
}
impl Evidence {
    fn see(&mut self, feeling: Vadugwi) {
        if self.count == u32::MAX {
            return;
        }
        self.count += 1;
        for (sum, v) in self.total.iter_mut().zip(feeling.to_raw()) {
            *sum += v;
        }
    }
    fn feeling(&self) -> Vadugwi {
        Vadugwi::from_raw(&self.total.map(|v| v / f64::from(self.count)))
    }
    fn weight(&self) -> f64 {
        let n = f64::from(self.count);
        THEIR_OWN * n / (n + 1.)
    }
}

/// Explicitly reviewed, transferable word ties. Identifiers refer to trusted
/// independent sources supplied by the lab, never names typed into a browser.
#[derive(Default)]
pub struct DreamBank {
    reviewed: BTreeMap<Pair, BTreeSet<String>>,
    retired: BTreeSet<(Pair, String)>,
    shared: Arc<Links<f64>>,
    dirty: bool,
}
impl DreamBank {
    /// Number of distinct reviewed sources. Repeats from one source count once.
    pub fn support(&self, a: &str, b: &str) -> usize {
        self.reviewed.get(&key(a, b)).map_or(0, BTreeSet::len)
    }
    /// Remove a source's mistaken observation. Retire it against stale replay.
    /// Suspend the affected association immediately if it lost corroboration.
    pub fn withdraw(&mut self, source: &str, a: &str, b: &str) -> bool {
        let pair = key(a, b);
        let Some(sources) = self.reviewed.get_mut(&pair) else {
            return false;
        };
        if !sources.remove(source) {
            return false;
        }
        self.retired.insert((pair, source.to_owned()));
        if sources.len() < 2 {
            for (x, y) in [(a, b), (b, a)] {
                if let Some(row) = Arc::make_mut(&mut self.shared).get_mut(x) {
                    row.remove(y);
                }
            }
        }
        self.dirty = true;
        true
    }
    /// Publish only during the existing nap window. Each source gets at most
    /// one observation, irrespective of local repetitions. A published link
    /// carries one eighth of a single local observation, never a fact.
    pub fn consolidate(&mut self, quiet: Duration) -> bool {
        if !IdleCycle::dreaming(quiet) || !self.dirty {
            return false;
        }
        let mut links = Links::new();
        for ((a, b), sources) in &self.reviewed {
            if sources.len() >= 2 {
                for (x, y) in [(a, b), (b, a)] {
                    links
                        .entry(x.clone())
                        .or_default()
                        .insert(y.clone(), THEIR_OWN / 2. / 8.);
                }
            }
        }
        self.shared = Arc::new(links);
        self.dirty = false;
        true
    }
}

/// The mutable word evidence of exactly one active conversation.
#[derive(Default)]
pub struct Local {
    pub(super) meanings: Option<meaning::Meanings>,
    attributes: Option<attributes::Bindings>,
    pub(super) reports: states::Reports,
    frozen: bool,
    answered_questions: bool,
    answer_parts: bool,
    topics: Option<topics::Topics>,
    pub(super) focus_topic: bool,
    pub(super) reserve_topic: bool,
    thread_roles: Option<thread_roles::ThreadRoles>,
    choices: Option<choice::Choices>,
    ownership: bool,
    pub(super) search_work: Option<usize>,
    pub(super) visitor_subject: Option<Subject>,
    roles: roles::Roles,
    facts: BTreeMap<String, Fact>,
    deeds: Deeds,
    links: Links<Evidence>,
    eligible: BTreeSet<Pair>,
    pending: Person,
    shared: Arc<Links<f64>>,
}
impl Local {
    /// Enable only within a disposable frozen replay.
    pub fn track_answers(&mut self) {
        assert!(self.frozen);
        self.answered_questions = true;
    }
    /// Permit independently complete generated answers to compete in the frozen trial.
    pub fn compete_answers(&mut self) {
        self.track_answers();
        self.answer_parts = true;
    }
    /// The visitor alone supplies these decaying word weights.
    pub fn track_subject(&mut self) {
        assert!(self.frozen);
        self.visitor_subject = Some(Subject::default());
    }
    /// Only a frozen copy may change the budget. Zero observes the original limit.
    pub fn trace_search_work(&mut self, work: usize) {
        assert!(self.frozen || work == 0);
        self.search_work = Some(work);
    }

    /// Preserve discourse slots but disable new word associations.
    pub fn freeze_weights(&mut self) {
        self.frozen = true;
    }

    /// The caller has reviewed the specific observed pair for transferability.
    pub fn review(&self, bank: &mut DreamBank, source: &str, a: &str, b: &str) -> bool {
        let pair = key(a, b);
        if source.trim().is_empty()
            || !self.eligible.contains(&pair)
            || bank.retired.contains(&(pair.clone(), source.to_owned()))
        {
            return false;
        }
        let added = bank.reviewed.entry(pair).or_default().insert(source.into());
        bank.dirty |= added;
        added
    }
    pub(super) fn fact(&self, thing: &str) -> Option<&Fact> {
        self.pending
            .facts
            .get(thing)
            .or_else(|| self.facts.get(thing))
    }
    pub(super) fn fill_deed(&self, asked: &Parsed) -> Option<(&str, &str)> {
        self.pending
            .deeds
            .fill(asked)
            .or_else(|| self.deeds.fill(asked))
    }
    pub(super) fn prepare(&mut self, text: &str, base: &Weights) {
        self.pending = Person::default();
        if crate::boundary(text) != crate::Boundary::Closed {
            return;
        }
        for sentence in sentences(text) {
            let p = tag(sentence, &base.kinds);
            self.pending.deeds.learn(&p);
            if denied(&p) {
                continue;
            }
            for c in claims(sentence, &base.names) {
                if c.owner == Owner::Speaker {
                    state(
                        &mut self.pending.facts,
                        c.thing,
                        Fact {
                            verb: c.verb,
                            value: c.value,
                            lived: false,
                        },
                    );
                }
            }
        }
    }
    pub(super) fn learn(&mut self, text: &str, feeling: Vadugwi, base: &Weights) {
        if let Some(m) = &mut self.meanings {
            m.observe(text);
        }
        if let Some(bindings) = &mut self.attributes {
            bindings.observe(text);
        }
        if let Some(roles) = &mut self.thread_roles {
            roles.observe(text, base);
        }
        if let Some(topics) = &mut self.topics {
            topics.observe(text);
        }
        if let Some(subject) = &mut self.visitor_subject {
            subject.hear_whole(text);
        }
        if let Some(choices) = &mut self.choices {
            choices.observe(text);
        }
        self.roles.commit(text, base, self.meanings.as_ref());
        let pending = std::mem::take(&mut self.pending);
        self.facts.extend(pending.facts);
        self.deeds.absorb(pending.deeds);
        if self.frozen {
            return;
        }
        if crate::boundary(text) != crate::Boundary::Closed {
            return;
        }
        let mut seen = BTreeSet::new();
        for sentence in sentences(text) {
            let p = tag(sentence, &base.kinds);
            if p.question || sentence.trim_end().ends_with('?') || denied(&p) {
                continue;
            }
            // Keep corrections to a personal slot in that slot. An obsolete
            // value must not live on as a second, competing association.
            if !claims(sentence, &base.names).is_empty() {
                continue;
            }
            let transferable = !p.words.iter().any(|t| {
                matches!(
                    t.part,
                    Part::Speaker | Part::Listener | Part::Other | Part::Asker
                )
            });
            let words: Vec<_> = tokenize(sentence).collect();
            let hubs: Vec<_> = p
                .actor
                .iter()
                .chain(p.action.iter())
                .filter(|w| words.contains(w))
                .collect();
            // All positions, linear cost. Each token connects to nearby content
            // and the parsed actor and action, once per pair per observation.
            for (i, a) in words.iter().enumerate() {
                for b in words[..i].iter().rev().take(3).chain(hubs.iter().copied()) {
                    if a == b {
                        continue;
                    }
                    let pair = key(a, b);
                    if transferable
                        && base.web.id(a).is_some()
                        && base.web.id(b).is_some()
                        && !base.names.contains_key(a)
                        && !base.names.contains_key(b)
                    {
                        self.eligible.insert(pair.clone());
                    }
                    if seen.insert(pair) {
                        for (x, y) in [(a, b), (b, a)] {
                            self.links
                                .entry(x.clone())
                                .or_default()
                                .entry(y.clone())
                                .or_default()
                                .see(feeling);
                        }
                    }
                }
            }
        }
    }
    pub(super) fn associations(
        &self,
        via: &str,
    ) -> impl Iterator<Item = (&String, f64, Vadugwi, bool)> {
        let direct = self
            .links
            .get(via)
            .into_iter()
            .flatten()
            .map(|(w, e)| (w, e.weight(), e.feeling(), true));
        let shared = self
            .shared
            .get(via)
            .into_iter()
            .flatten()
            .map(|(w, n)| (w, *n, Vadugwi::NEUTRAL, false));
        direct.chain(shared)
    }
}
fn denied(p: &Parsed) -> bool {
    p.words
        .iter()
        .any(|t| t.part == Part::Not || t.word.ends_with("n't"))
}
impl MemoryStore {
    /// Install one conversation for an exclusive turn, or take it back out.
    /// No learned web or speech model is cloned.
    #[doc(hidden)]
    pub fn exchange_local(&mut self, local: &mut Option<Box<Local>>, bank: &DreamBank) {
        std::mem::swap(&mut self.local, local);
        if let Some(active) = &mut self.local {
            active.shared = bank.shared.clone();
        }
        if let Some(done) = local {
            done.shared = Arc::default();
            done.pending = Person::default();
        }
    }
    /// Scoped experimental control for matched context trials.
    #[doc(hidden)]
    pub fn weights_frozen(&self) -> bool {
        self.local.as_ref().is_some_and(|local| local.frozen)
    }
    /// Recalculate proposal fit only for an opt-in, frozen answer trial.
    pub fn answer_fit(&self, cue: &Cue<'_>, recalled: &[Recalled], text: &str) -> Option<f64> {
        if !self.competing_answers() {
            return None;
        }
        let pull = self.pull(cue, recalled);
        let moment = self.moment(cue, &pull);
        self.all.voice.report_fit(&moment, text)
    }
    /// Whether this frozen chat can compare an answer on its own.
    pub fn competing_answers(&self) -> bool {
        self.tracking_answers() && self.local.as_ref().is_some_and(|l| l.answer_parts)
    }
    /// Whether the frozen answered-question experiment is enabled.
    #[doc(hidden)]
    pub fn tracking_answers(&self) -> bool {
        self.local
            .as_ref()
            .is_some_and(|l| l.frozen && l.answered_questions)
    }
    /// Whether this turn is restricted to volatile learning.
    #[doc(hidden)]
    pub fn is_local(&self) -> bool {
        self.local.is_some()
    }
}

impl MemoryStore {
    /// Review capitalization as evidence only. Initial words and fresh chat
    /// are excluded. Return uppercase uses, total uses and prior name claims.
    pub fn name_evidence(&self, word: &str) -> [u32; 3] {
        let word = word.to_lowercase();
        let [up, n] = self.all.voice.inside_case(&word);
        let [u, m] = self.fresh.voice.inside_case(&word);
        let named = self.all.names.get(&word).copied().unwrap_or(0);
        let recent = self.fresh.names.get(&word).copied().unwrap_or(0);
        [
            up.saturating_sub(u),
            n.saturating_sub(m),
            named.saturating_sub(recent),
        ]
    }
    /// Adjacency evidence is distinct from capitalization and identity.
    pub fn sequence_counts(&self, words: &[String]) -> Vec<u32> {
        self.all.voice.settled_orders(words, &self.fresh.voice)
    }
}

impl MemoryStore {
    /// Compare a possible name head against the preliminary action tag.
    /// A name reading must still leave a predicate in its own clause.
    /// No identity is inferred or written by this structural comparison.
    pub fn parse_with_names(&self, text: &str) -> Parsed {
        let mut parsed = tag(text, &self.all.kinds);
        let mut changed = false;
        let mut start = 0;
        for clause in text.split_inclusive(['.', '!', '?', ';', ',']) {
            let n = tag(clause, &self.all.kinds).words.len();
            if n == 0 {
                continue;
            }
            let chunk = &mut parsed.words[start..start + n];
            start += n;
            for i in 1..chunk.len() {
                if chunk[i].part != Part::Action
                    || chunk[i].sure
                    || !matches!(chunk[i - 1].part, Part::Thing | Part::Describer)
                {
                    continue;
                }
                let next = &chunk[i + 1..];
                let alternate = next
                    .iter()
                    .take_while(|t| t.part != Part::Joiner)
                    .any(|t| matches!(t.part, Part::Action | Part::Helper));
                if !alternate {
                    continue;
                }
                let [upper, total, _] = self.name_evidence(&chunk[i].word);
                let pair =
                    self.sequence_counts(&[chunk[i - 1].word.clone(), chunk[i].word.clone()])[0];
                let odds = (f64::from(upper) + 1.) / (f64::from(total - upper) + 1.);
                let support = f64::from(pair) / (f64::from(pair) + 1.);
                if odds * support > 1. {
                    chunk[i].part = Part::Thing;
                    chunk[i].sure = false;
                    changed = true;
                }
            }
        }
        if changed {
            crate::tagger::outline(text, parsed.words)
        } else {
            parsed
        }
    }
}

impl MemoryStore {
    /// Aggregate inventory only. Never emit tokens, participant IDs or private links.
    pub fn word_inventory(&self, fresh: bool) -> BTreeMap<&'static str, usize> {
        let bank = if fresh { &self.fresh } else { &self.all };
        let web = &bank.web;
        let mut stats = BTreeMap::new();
        let mut count = |name, condition| {
            *stats.entry(name).or_default() += usize::from(condition);
        };
        let invalid = |w: &crate::web::Weight| {
            w.felt
                .iter()
                .any(|x| !x.is_finite() || *x < 0. || f64::from(*x) > 255. * f64::from(w.count))
        };
        for word in bank.classes.vocabulary() {
            count("classified", true);
            count("class_without_web", web.id(word).is_none());
            count(
                "content_class_without_web",
                web.id(word).is_none() && !crate::web::is_small(word),
            );
        }
        for (index, (word, weight)) in web.words().enumerate() {
            let classes = bank.classes.of(word);
            count("words", true);
            count("invalid_word_sums", invalid(weight));
            count("zero_weight", weight.count == 0);
            count("one_observation", weight.count == 1);
            count("over_observed", weight.count > web.met());
            count(
                "id_mismatch",
                web.id(word).map(|id| id as usize) != Some(index),
            );
            count("no_class", classes.is_empty());
            count("no_phase", bank.classes.phase(word).is_none());
            count("multiple_classes", classes.len() > 1);
            count(
                "neutral_only",
                matches!(classes.as_slice(), [(Class::Neutral, _)]),
            );
            count("no_role", bank.kinds.could_be(word).is_empty());
            count("empty_token", word.is_empty());
        }
        for ((a, b), weight) in web.edges() {
            count("links", true);
            count("invalid_link_sums", invalid(weight));
            count("bad_order", a >= b);
            count("zero_link", weight.count == 0);
            count(
                "link_above_endpoint",
                weight.count > web.weight(a).count.min(web.weight(b).count),
            );
        }
        stats
    }
}

impl MemoryStore {
    /// Derive position evidence for this isolated bank.
    pub fn slot_evidence(&self) -> crate::SlotEvidence<'_> {
        self.all.voice.slot_evidence(&self.all.kinds)
    }
}

#[cfg(test)]
mod subject_checks {
    use super::*;

    #[test]
    fn observing_the_original_search_preserves_local_learning() {
        let mut active = Local::default();
        let mut frozen = Local::default();
        frozen.freeze_weights();
        for chat in [&mut active, &mut frozen] {
            chat.trace_search_work(0);
            chat.learn(
                "Copper conducts heat.",
                Vadugwi::NEUTRAL,
                &Weights::default(),
            );
            assert_eq!(chat.search_work, Some(0));
        }
        assert!(active
            .associations("copper")
            .any(|(w, _, _, _)| w == "heat"));
        assert!(frozen.associations("copper").next().is_none());
        frozen.trace_search_work(100);
        assert_eq!(frozen.search_work, Some(100));
    }

    #[test]
    #[should_panic(expected = "self.frozen || work == 0")]
    fn changing_search_budget_still_requires_frozen_weights() {
        Local::default().trace_search_work(1);
    }

    #[test]
    fn visitor_subject_is_volatile_decays_and_ignores_repetition_within_a_turn() {
        let mut a = Local::default();
        let mut b = Local::default();
        let base = Weights::default();
        for chat in [&mut a, &mut b] {
            chat.freeze_weights();
            chat.track_subject();
        }
        let weight = |chat: &Local, word: &str| {
            chat.visitor_subject
                .as_ref()
                .unwrap()
                .held()
                .into_iter()
                .find(|(w, _)| *w == word)
                .map(|(_, v)| v)
        };
        a.learn("Copper copper copper.", Vadugwi::NEUTRAL, &base);
        assert_eq!(weight(&a, "copper"), Some(1.));
        let mut before = 1.;
        for _ in 0..48 {
            a.learn("The wind moves the leaves.", Vadugwi::NEUTRAL, &base);
            let now = weight(&a, "copper").unwrap();
            assert!(now < before && now > 0.);
            before = now;
            assert_eq!(weight(&a, "wind"), Some(1.));
            assert_eq!(weight(&b, "wind"), None);
        }
        a.learn("Copper conducts heat.", Vadugwi::NEUTRAL, &base);
        assert_eq!(weight(&a, "copper"), Some(1.));
        assert!(a.links.is_empty() && a.eligible.is_empty());
        assert_eq!(weight(&b, "copper"), None);
    }
}
