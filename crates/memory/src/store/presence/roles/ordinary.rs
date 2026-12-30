//! Experimental local testimony, never a shared fact. Keep the same
//! role witnesses for both directions of a request.
mod appraisal;
mod observation;
use super::*;
use crate::tagger::closed;

#[derive(Default)]
pub(super) struct School {
    links: BTreeSet<String>,
    observations: observation::Observations,
    appraisals: appraisal::Appraisals,
    shifts: BTreeMap<(String, String), BTreeSet<String>>,
    past: BTreeMap<String, String>,
    votes: BTreeMap<(String, Option<String>), [BTreeSet<String>; 2]>,
}
fn tokens(text: &str, end: char) -> Option<Vec<String>> {
    let body = text.trim().strip_suffix(end)?;
    if !body.chars().all(|c| c.is_alphabetic() || c == ' ')
        || crate::boundary(text) != crate::Boundary::Closed
    {
        return None;
    }
    Some(body.split_whitespace().map(str::to_lowercase).collect())
}
fn article(w: &str) -> bool {
    matches!(w, "the" | "a" | "an")
}
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Details {
    pub(super) uncertain: bool,
    actor: BTreeSet<String>,
    object: BTreeSet<String>,
}
impl Details {
    pub(super) fn matches(&self, fact: &Self) -> bool {
        self.actor.is_subset(&fact.actor) && self.object.is_subset(&fact.object)
    }
}
type Report = (Key, String, Option<String>, Details);
#[derive(Clone, PartialEq, Eq)]
pub(super) struct Request {
    scope: Option<String>,
    modifiers: BTreeSet<String>,
    form: (String, Option<String>),
    action: String,
    known: String,
}
impl School {
    fn shift(&self, text: &str) -> Option<((String, String), String)> {
        let mut words = tokens(text, '?')?;
        let scope = self.scope(&mut words)??;
        let [a, b] = words.as_slice() else {
            return None;
        };
        Some(((a.clone(), b.clone()), scope))
    }
    fn request(&self, text: &str) -> Option<Request> {
        let mut words = tokens(text, '?')?;
        let scope = self.scope(&mut words)?;
        let mut modifiers = BTreeSet::new();
        if !self.links.is_empty() {
            // Only reduce a description in the participant slot. Its words
            // still have to agree with the same side of the source.
            let end = if words
                .get(1)
                .is_some_and(|w| closed(w) == Some(Part::Helper))
            {
                words.len().checked_sub(1)?
            } else {
                words.len()
            };
            if let Some(m) = words.iter().position(|w| article(w)) {
                if m + 2 < end {
                    for word in words.drain(m + 1..end - 1) {
                        if closed(&word).is_some() || !modifiers.insert(word) {
                            return None;
                        }
                    }
                }
            }
        }
        let (ask, helper, known, past) = match words.as_slice() {
            [ask, past, m, object] if article(m) && self.past.values().any(|v| v == past) => {
                (ask, None, object, past)
            }
            [ask, aux, m, actor, base] if article(m) && closed(aux) == Some(Part::Helper) => {
                (ask, Some(aux.clone()), actor, self.past.get(base)?)
            }
            _ => return None,
        };
        (closed(ask) == Some(Part::Asker) && closed(known).is_none()).then(|| Request {
            scope,
            modifiers,
            form: (ask.clone(), helper),
            action: past.clone(),
            known: known.clone(),
        })
    }
    // A trailing adjunct is eligible only at a learned rotation boundary
    // or a time link. Preserve both the direction and the requested head.
    fn scope(&self, ws: &mut Vec<String>) -> Option<Option<String>> {
        if self.links.is_empty() {
            return Some(None);
        }
        let Some(at) = ws
            .iter()
            .position(|w| self.links.contains(w) || matches!(w.as_str(), "before" | "after"))
        else {
            return Some(None);
        };
        let head = match &ws[at + 1..] {
            [head] => head,
            [m, head] if article(m) => head,
            _ => return None,
        };
        if closed(head).is_some() || self.past.values().any(|v| v == head) {
            return None;
        }
        let link = format!("{}:{}", ws[at], head);
        ws.truncate(at);
        Some(Some(link))
    }
    pub(super) fn report(&self, text: &str, base: &Weights) -> Option<Report> {
        if let Some((k, a, t)) = self.read(text) {
            return Some((k, a, t, Details::default()));
        }
        if self.links.is_empty() {
            return None;
        }
        let words = tokens(text, '.')?;
        if !self.observations.direct.is_empty() && !article(&words[0]) {
            return self.observation(words, base);
        }
        self.analyse(words, base)
    }
    fn analyse(&self, mut ws: Vec<String>, base: &Weights) -> Option<Report> {
        let scope = self.scope(&mut ws)?;
        let mut verbs = ws
            .iter()
            .enumerate()
            .filter(|(_, w)| self.past.values().any(|p| p == *w));
        let (i, action) = verbs.next()?;
        if verbs.next().is_some() {
            return None;
        }
        let mut uncertain = false;
        let mut noun = |span: &[String]| {
            let [m, descriptions @ .., head] = span else {
                return None;
            };
            if !article(m) || closed(head).is_some() {
                return None;
            }
            let mut mods = BTreeSet::new();
            for word in descriptions {
                let evidence = base.kinds.could_be(word);
                let support = evidence
                    .iter()
                    .find(|(part, _)| *part == Part::Describer)
                    .map_or(0, |v| v.1);
                let competing: u64 = evidence
                    .iter()
                    .filter(|(part, _)| *part != Part::Describer)
                    .map(|v| u64::from(v.1))
                    .sum();
                if closed(word).is_some() || !mods.insert(word.clone()) {
                    return None;
                }
                let descriptive = support >= 2 && u64::from(support) > competing;
                if !descriptive && base.voice.modifier_heads(word, &base.kinds) < 2 {
                    // A weak candidate can make another reading ambiguous.
                    // It never supplies a participant.
                    uncertain = true;
                }
            }
            Some((head.clone(), mods))
        };
        let ((actor, a), (object, b)) = if ws.get(i + 1).is_some_and(|w| w == "by") {
            if ws.get(i.checked_sub(1)?)? != "was" {
                return None;
            }
            (noun(&ws[i + 2..])?, noun(&ws[..i - 1])?)
        } else {
            (noun(&ws[..i])?, noun(&ws[i + 1..])?)
        };
        if actor == object {
            return None;
        }
        Some((
            (action.clone(), object),
            actor,
            scope,
            Details {
                uncertain,
                actor: a,
                object: b,
            },
        ))
    }
    pub(super) fn read(&self, text: &str) -> Option<(Key, String, Option<String>)> {
        let (body, when) = if let Some((before, rest)) = text.trim().split_once(',') {
            let mut parts = before.split_whitespace();
            let link = parts.next()?.to_lowercase();
            let head = parts.next()?.to_lowercase();
            if !matches!(link.as_str(), "after" | "before")
                || closed(&head).is_some()
                || parts.next().is_some()
                || !head.chars().all(char::is_alphabetic)
            {
                return None;
            }
            (rest, Some(format!("{link}:{head}")))
        } else {
            (text, None)
        };
        let words = tokens(body.trim(), '.')?;
        let (actor, action, object) = match words.as_slice() {
            [m, a, v, n, b] if article(m) && article(n) => (a, v, b),
            [m, b, was, v, by, n, a] if article(m) && article(n) && was == "was" && by == "by" => {
                (a, v, b)
            }
            _ => return None,
        };
        if actor == object
            || closed(actor).is_some()
            || closed(object).is_some()
            || !self.past.values().any(|v| v == action)
        {
            return None;
        }
        Some(((action.clone(), object.clone()), actor.clone(), when))
    }
    pub(super) fn denial(&self, text: &str, base: &Weights) -> Option<Report> {
        let mut ws = tokens(text, '.')?;
        let i = ws
            .iter()
            .position(|w| matches!(w.as_str(), "never" | "not"))?;
        if ws[i] == "never" || (i > 0 && ws[i - 1] == "was") {
            ws.remove(i);
        } else if i > 0 && ws[i - 1] == "did" {
            let past = self.past.get(ws.get(i + 1)?)?.clone();
            ws.splice(i - 1..=i + 1, [past]);
        } else {
            return None;
        }
        if self.links.is_empty() {
            let (a, v, b) = match ws.as_slice() {
                [m, a, v, n, b] if article(m) && article(n) => (a, v, b),
                [m, b, was, v, by, n, a]
                    if article(m) && article(n) && was == "was" && by == "by" =>
                {
                    (a, v, b)
                }
                _ => return None,
            };
            return Some(((v.clone(), b.clone()), a.clone(), None, Details::default()));
        }
        self.analyse(ws, base)
    }

    fn learn(forms: &str, questions: &str) -> Option<Self> {
        let mut result = Self {
            past: meaning::aligned_past(forms)?,
            ..Self::default()
        };
        for line in questions.lines() {
            let parts: Vec<_> = line.split('\t').collect();
            let [fact, left, right] = parts.as_slice() else {
                return None;
            };
            let ((v, obj), actor, _) = result.read(fact)?;
            for (i, (text, known)) in [(*left, obj), (*right, actor)].into_iter().enumerate() {
                let request = result.request(text)?;
                if request.known != known || request.action != v {
                    return None;
                }
                result.votes.entry(request.form).or_default()[i].insert(v.clone());
            }
        }
        (!result.votes.is_empty()).then_some(result)
    }
}

struct Match<'a> {
    word: &'a str,
    key: &'a Key,
    binding: &'a Binding,
    turn: u64,
    votes: usize,
}
impl Roles {
    fn resolve_request(&self, text: &str) -> Option<Request> {
        let school = self.ordinary.as_ref()?;
        let text = if text.contains('.') {
            school.appraisals.request(text)?
        } else {
            text
        };
        if let Some(q) = school.request(text) {
            return Some(q);
        }
        let mut q = self.question.clone()?;
        let (prefix, scope) = school.shift(text)?;
        if school.shifts.get(&prefix)?.len() < 2 {
            return None;
        }
        q.scope = Some(scope);
        Some(q)
    }
    pub(super) fn next_question(&self, text: &str) -> Option<Request> {
        if self.ordinary.as_ref()?.shifts.is_empty() {
            return None;
        }
        let q = self.resolve_request(text)?;
        q.scope.as_ref()?;
        self.ordinary_answer(text)?;
        Some(q)
    }
    pub(in super::super) fn ordinary_answer(
        &self,
        question: &str,
    ) -> Option<(&str, u64, usize, &str)> {
        let m = self.ordinary_match(question)?;
        Some((m.word, m.turn, m.votes, &m.key.0))
    }
    pub(super) fn ordinary_focus(&self, text: &str) -> Option<Focus> {
        let m = self.ordinary_match(text)?;
        Some((m.key.clone(), m.binding.clone()))
    }
    fn ordinary_match(&self, question: &str) -> Option<Match<'_>> {
        let school = self.ordinary.as_ref()?;
        let q = self.resolve_request(question)?;
        let counts = school.votes.get(&q.form)?;
        let (want_actor, n) = match (counts[0].len(), counts[1].len()) {
            (n, 0) if n >= 2 => (true, n),
            (0, n) if n >= 2 => (false, n),
            _ => return None,
        };
        let mut answer = None;
        for (key @ (verb, object), witnesses) in self.recent.iter().chain(&self.older) {
            if *verb != q.action {
                continue;
            }
            for (binding @ (actor, time, detail), turn) in witnesses {
                let descriptions = if want_actor {
                    &detail.object
                } else {
                    &detail.actor
                };
                if (q.scope.is_some() && q.scope != *time) || !q.modifiers.is_subset(descriptions) {
                    continue;
                }
                let (given, unknown) = if want_actor {
                    (object, actor)
                } else {
                    (actor, object)
                };
                if *given == q.known {
                    if detail.uncertain || answer.is_some() {
                        return None;
                    }
                    answer = Some(Match {
                        word: unknown,
                        key,
                        binding,
                        turn: *turn,
                        votes: n,
                    });
                }
            }
        }
        answer
    }
}

impl Local {
    /// Install reviewed grammatical contrasts before an offline conversation.
    pub fn ordinary_reports(&mut self, forms: &str, questions: &str) -> bool {
        if !self.roles.enabled || self.roles.turn != 0 || !self.frozen {
            return false;
        }
        let Some(school) = School::learn(forms, questions) else {
            return false;
        };
        self.roles.ordinary = Some(school);
        true
    }
    /// Let existing lexical evidence qualify a participant in this trial.
    pub fn report_details(&mut self, rotations: &str) -> bool {
        let Some(school) = self.roles.ordinary.as_mut() else {
            return false;
        };
        let Some(links) = meaning::learned_links(rotations) else {
            return false;
        };
        if links.is_empty() || self.roles.turn != 0 {
            return false;
        }
        school.links = links;
        true
    }
    /// Enable all-or-nothing parsing of a set of direct visitor reports.
    pub fn paragraph_reports(&mut self) -> bool {
        if self.roles.turn != 0 || !self.frozen || self.roles.ordinary.is_none() {
            return false;
        }
        self.roles.paragraphs = true;
        true
    }
    /// Compare an abbreviated question to its full reading. Only a
    /// scope replacement preserving all other slots teaches the cue.
    pub fn scope_questions(&mut self, examples: &str) -> bool {
        let Some(school) = self.roles.ordinary.as_mut() else {
            return false;
        };
        if self.roles.turn != 0 || school.links.is_empty() {
            return false;
        }
        let mut shifts = BTreeMap::<_, BTreeSet<_>>::new();
        for line in examples.lines() {
            let parts: Vec<_> = line.split('\t').collect();
            let [before, short, full] = parts.as_slice() else {
                return false;
            };
            let (Some(mut q), Some((prefix, scope)), Some(goal)) = (
                school.request(before),
                school.shift(short),
                school.request(full),
            ) else {
                return false;
            };
            if !school.votes.contains_key(&q.form) || q.scope.is_none() || q.scope == goal.scope {
                return false;
            }
            q.scope = Some(scope);
            if q != goal {
                return false;
            }
            shifts.entry(prefix).or_default().insert(q.action);
        }
        if shifts.is_empty() {
            return false;
        }
        school.shifts = shifts;
        true
    }
    /// This source is a visitor report, with no implication of verification.
    pub fn ordinary_argument(&self, question: &str) -> Option<(&str, u64, usize)> {
        let (word, turn, votes, _) = self.roles.ordinary_answer(question)?;
        Some((word, turn, votes))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const FORMS: &str = include_str!("../../../../../../tools/event_forms.tsv");
    const SUPPORT: &str = include_str!("../../../../../../tools/action_support.tsv");
    const LESSONS: &str = include_str!("../../../../../../tools/ordinary_questions.tsv");
    const COMMIT: &str = include_str!("../../../../../../tools/source_word_pairs.tsv");
    fn learner() -> Local {
        let mut l = Local::default();
        l.enable_roles();
        assert!(!l.ordinary_reports(SUPPORT, LESSONS));
        l.freeze_weights();
        assert!(l.event_school(FORMS));
        l.follow_reviewed_events();
        assert!(l.commitment_school(COMMIT));
        assert!(l.ordinary_reports(&format!("{}\n{}", FORMS.trim(), SUPPORT), LESSONS));
        l
    }
    fn hear(l: &mut Local, s: &str) {
        l.roles.commit(s, &Weights::default(), l.meanings.as_ref());
    }
    #[test]
    fn both_directions_require_a_unique_user_source() {
        for verb in ["helped", "greeted", "called", "questioned"] {
            let mut l = learner();
            let q = format!("Who {verb} the teacher?");
            let fact = format!("The baker {verb} the teacher.");
            hear(&mut l, &fact);
            assert_eq!(l.ordinary_argument(&q), Some(("baker", 1, 4)));
            assert_eq!(l.reviewed_argument(&q), None);
            assert!(!l.ordinary_reports(SUPPORT, LESSONS));
            assert_eq!(learner().ordinary_argument(&q), None);
            hear(&mut l, &format!("The chef {verb} the teacher."));
            assert_eq!(l.ordinary_argument(&q), None);
            hear(&mut l, &format!("Actually, the pilot {verb} the teacher."));
            assert_eq!(l.ordinary_argument(&q), Some(("pilot", 3, 4)));
            for _ in 0..6 {
                hear(&mut l, "The coffee is warm.")
            }
            assert!(!l.roles.older.is_empty());
            assert_eq!(l.ordinary_argument(&q), Some(("pilot", 3, 4)));
        }
    }
    #[test]
    fn denial_and_doubt_cross_voice_but_do_not_erase_other_speakers() {
        for report in [
            "The baker helped the teacher.",
            "The teacher was helped by the baker.",
        ] {
            for change in [
                "The baker did not help the teacher.",
                "The teacher was not helped by the baker.",
                "The baker never helped the teacher.",
                "I may have reversed the roles.",
            ] {
                let mut l = learner();
                hear(&mut l, report);
                let ask = "Who did the baker help?";
                assert_eq!(l.ordinary_argument(ask), Some(("teacher", 1, 4)));
                hear(&mut l, ask);
                hear(&mut l, change);
                assert_eq!(l.ordinary_argument(ask), None, "{report} {change}");
                assert_eq!(l.ordinary_argument("Who helped the teacher?"), None);
                hear(&mut l, report);
                assert_eq!(l.ordinary_argument(ask), Some(("teacher", 4, 4)));
            }
        }
    }
    #[test]
    fn no_evidence_from_quoted_guessed_incomplete_or_duplicate_lessons() {
        let mut l = learner();
        for text in [
            "The baker helped the teacher",
            "The baker helped the teacher?",
            "The baker might have helped the teacher.",
            "The baker helped the teacher. I was joking.",
            "She said the baker helped the teacher.",
            "The baker helped the teacher and the painter.",
            "“The baker helped the teacher.”",
            "The baker helped the teacher...",
        ] {
            hear(&mut l, text);
            assert_eq!(
                l.ordinary_argument("Who helped the teacher?"),
                None,
                "{text}"
            );
        }
        let repeated = format!("{}\n", LESSONS.lines().next().unwrap()).repeat(4);
        let mut l = learner();
        assert!(l.ordinary_reports(SUPPORT, &repeated));
        hear(&mut l, "The baker guided the teacher.");
        assert_eq!(l.ordinary_argument("Who guided the teacher?"), None);
        assert!(School::learn(
            SUPPORT,
            &LESSONS.replace("Who guided the guest?", "Who guided the painter?")
        )
        .is_none());
    }
    fn detailed() -> Local {
        let mut l = learner();
        assert!(l.report_details(include_str!("../../../../../../tools/event_modifiers.tsv")));
        l
    }
    #[test]
    fn repetition_is_not_diversity_and_an_unknown_can_block_but_never_answer() {
        let mut base = Weights::default();
        for s in ["I saw the pilot.", "I saw the artist."] {
            for _ in 0..3 {
                let parsed = tag(s, &base.kinds);
                base.kinds.learn(&parsed);
            }
        }
        for _ in 0..12 {
            base.voice.read("We saw the mellow pilot.");
        }
        assert_eq!(base.voice.modifier_heads("mellow", &base.kinds), 1);
        base.voice.read("We saw a mellow artist.");
        assert_eq!(base.voice.modifier_heads("mellow", &base.kinds), 2);
        for report in [
            "The baker helped the mellow pilot.",
            "The mellow pilot was helped by the baker.",
        ] {
            let mut l = detailed();
            l.roles.commit(report, &base, l.meanings.as_ref());
            let q = "Who helped the mellow pilot?";
            assert_eq!(l.ordinary_argument(q), Some(("baker", 1, 4)));
            assert_eq!(l.ordinary_argument("Who did the mellow baker help?"), None);
            l.roles.commit(
                "The chef helped the sevia pilot.",
                &base,
                l.meanings.as_ref(),
            );
            assert_eq!(l.ordinary_argument("Who helped the pilot?"), None);
            assert_eq!(l.ordinary_argument("Who helped the sevia pilot?"), None);
            assert_eq!(l.ordinary_argument(q), Some(("baker", 1, 4)));
            l.roles.commit(
                "The baker did not help the sevia pilot.",
                &base,
                l.meanings.as_ref(),
            );
            assert_eq!(l.ordinary_argument(q), Some(("baker", 1, 4)));
            l.roles.commit(
                "The mellow pilot was not helped by the baker.",
                &base,
                l.meanings.as_ref(),
            );
            assert_eq!(l.ordinary_argument(q), None);
        }
    }
    #[test]
    fn time_specific_denials_reach_old_reports_in_both_voices() {
        for denial in [
            "The teacher was not helped by the baker after lunch.",
            "The baker never helped the teacher after lunch.",
            "The baker did not help the teacher after lunch.",
        ] {
            let mut l = detailed();
            hear(&mut l, "The baker helped the teacher after lunch.");
            hear(&mut l, "The teacher was helped by the pilot before lunch.");
            for _ in 0..8 {
                hear(&mut l, "The coffee is warm.");
            }
            assert_eq!(l.ordinary_argument("Who helped the teacher?"), None);
            let q = "Who helped the teacher after lunch?";
            assert_eq!(l.ordinary_argument(q), Some(("baker", 1, 4)));
            hear(&mut l, denial);
            assert_eq!(l.ordinary_argument(q), None, "{denial}");
            assert_eq!(
                l.ordinary_argument("Who helped the teacher before lunch?"),
                Some(("pilot", 2, 4))
            );
        }
    }

    #[test]
    fn correction_does_not_replace_a_different_event_or_settle_its_doubt() {
        for reverse in [false, true] {
            let mut l = detailed();
            hear(&mut l, "The nurse greeted the chef after work.");
            if reverse {
                hear(&mut l, "Actually, the chef greeted the nurse before work.");
            } else {
                hear(&mut l, "Actually, the nurse greeted the pilot before work.");
            }
            let q = "Who greeted the chef after work?";
            assert_eq!(l.ordinary_argument(q), Some(("nurse", 1, 4)));
            hear(&mut l, "The nurse did not greet the chef after work.");
            assert_eq!(l.ordinary_argument(q), None);
            hear(
                &mut l,
                "Actually, the teacher greeted the chef before work.",
            );
            let key = ("greeted".to_string(), "chef".to_string());
            assert_eq!(l.roles.revisions[&key][0].resolved, None);
            hear(&mut l, "Actually, the teacher greeted the chef after work.");
            assert_eq!(l.roles.revisions[&key][0].resolved, Some(5));
            assert_eq!(l.ordinary_argument(q), Some(("teacher", 5, 4)));
        }
    }
    #[test]
    fn scope_cues_need_distinct_actions_and_a_live_unambiguous_question() {
        let shifts = include_str!("../../../../../../tools/scope_questions.tsv");
        let mut l = detailed();
        assert!(!l.scope_questions(&shifts.replace(
            "Who guided the guest inside",
            "Who guided the student inside"
        )));
        let first = "Who welcomed the teacher before lunch?";
        let short = "How about after lunch?";
        for train in [
            shifts.to_string(),
            format!("{}\n", shifts.lines().next().unwrap()).repeat(8),
        ] {
            let mut l = detailed();
            assert!(l.scope_questions(&train));
            hear(
                &mut l,
                "The photographer welcomed the teacher before lunch.",
            );
            hear(&mut l, "The drummer welcomed the teacher after lunch.");
            assert_eq!(l.ordinary_argument(short), None);
            hear(&mut l, first);
            if train != shifts {
                assert_eq!(l.ordinary_argument(short), None);
                continue;
            }
            assert_eq!(l.ordinary_argument(short), Some(("drummer", 2, 4)));
            hear(&mut l, short);
            assert_eq!(
                l.ordinary_argument("What about before lunch?"),
                Some(("photographer", 1, 4))
            );
            hear(&mut l, "What about before breakfast?");
            assert_eq!(l.ordinary_argument(short), None);
            hear(&mut l, first);
            hear(&mut l, "The concert started late.");
            assert_eq!(l.ordinary_argument(short), None);
            assert!(!l.scope_questions(shifts));
        }
    }
    #[test]
    fn only_complete_sets_of_direct_reports_enter_memory() {
        let first = "The teacher greeted the nurse inside the hall.";
        let second = "The baker greeted the nurse outside the hall.";
        let third = "The poet invited the teacher.";
        let q = "Who greeted the nurse inside the hall?";
        let r = "Who greeted the nurse outside the hall?";
        for invalid in [
            "If so, we can go.",
            "I made that up.",
            "The baker did not greet the nurse.",
            "The teacher might have helped the dancer.",
            "The baker helped the",
            "“The gardener thanked the singer.”",
        ] {
            for text in [
                format!("{first} {second} {invalid}"),
                format!("{invalid} {second} {first}"),
                format!("{second} {invalid} {first}"),
            ] {
                let mut l = detailed();
                assert!(l.paragraph_reports());
                hear(&mut l, &text);
                assert!(l.roles.recent.is_empty(), "{text}");
                assert!(l.roles.older.is_empty());
            }
        }
        for text in [
            format!("{first} {second} {third}"),
            format!("{third} {second} {first}"),
        ] {
            let mut l = detailed();
            assert!(l.paragraph_reports());
            hear(&mut l, &text);
            assert!(!l.paragraph_reports());
            assert_eq!(l.ordinary_argument(q), Some(("teacher", 1, 4)));
            assert_eq!(l.ordinary_argument(r), Some(("baker", 1, 4)));
            assert_eq!(l.ordinary_argument("Who greeted the nurse?"), None);
            hear(&mut l, r);
            hear(&mut l, "I may have reversed the roles.");
            assert_eq!(l.ordinary_argument(r), None);
            assert_eq!(l.ordinary_argument(q), Some(("teacher", 1, 4)));
            assert_eq!(
                l.ordinary_argument("Who invited the teacher?"),
                Some(("poet", 1, 4))
            );
        }
    }
    #[test]
    fn alignment_requires_two_actions_and_preserves_place_and_patient() {
        let cues = include_str!("../../../../../../tools/observed_actions.tsv");
        let links = include_str!("../../../../../../tools/linked_locations.tsv");
        let story="I saw a poet greet the usher inside the chapel. Outside, the organist greeted the same usher.";
        let mut l = detailed();
        assert!(!l.observations(cues, links));
        assert!(l.paragraph_reports());
        assert!(!l.observations(
            cues,
            &links.replace("outside the gallery.", "outside the school.")
        ));
        assert!(!l.observations(
            &cues.replace("guided the guest.", "guided the author."),
            links
        ));
        assert!(l.observations(cues, links));
        hear(&mut l, story);
        assert_eq!(
            l.ordinary_argument("Who greeted the usher inside the chapel?"),
            Some(("poet", 1, 4))
        );
        assert_eq!(
            l.ordinary_argument("Who greeted the usher outside the chapel?"),
            Some(("organist", 1, 4))
        );
        assert_eq!(
            l.ordinary_argument("Who greeted the usher outside the museum?"),
            None
        );
        for change in ["I imagined", "She saw", "I could see", "I did not see"] {
            let mut l = detailed();
            l.paragraph_reports();
            assert!(l.observations(cues, links));
            hear(&mut l, &story.replace("I saw", change));
            assert!(l.roles.recent.is_empty());
        }
        let mut l = detailed();
        l.paragraph_reports();
        assert!(l.observations(
            &format!("{}\n", cues.lines().last().unwrap()).repeat(5),
            links
        ));
        hear(&mut l, story);
        assert!(l.roles.recent.is_empty());
    }

    #[test]
    fn comments_require_distinct_support_on_both_sides() {
        let lessons = include_str!("../../../../../../tools/appraisal_questions.tsv");
        let mut l = detailed();
        l.paragraph_reports();
        assert!(!l.appraisals(&lessons.replacen(
            "Who guided the guest?",
            "Who guided the farmer?",
            1
        )));
        assert!(l.appraisals(lessons));
        let source = "The gardener thanked the cook.";
        let q = "Who thanked the cook?";
        hear(&mut l, source);
        for valid in [
            "That was a quiet moment.",
            "It was a difficult gathering.",
            "It was a pleasant evening.",
        ] {
            assert_eq!(
                l.ordinary_argument(&format!("{valid} {q}")),
                Some(("gardener", 1, 4)),
                "{valid}"
            );
        }
        for invalid in [
            "It was a quiet joke.",
            "That was an imaginary gathering.",
            "It was a pleasant evening. I lied.",
            "It was a pleasant evening?",
            "It was no pleasant evening.",
        ] {
            assert_eq!(l.ordinary_argument(&format!("{invalid} {q}")), None);
        }
        let mut l = detailed();
        l.paragraph_reports();
        assert!(l.appraisals(&format!("{}\n", lessons.lines().next().unwrap()).repeat(20)));
        hear(&mut l, source);
        assert_eq!(
            l.ordinary_argument(&format!("It was a friendly visit. {q}")),
            None
        );
    }
}
