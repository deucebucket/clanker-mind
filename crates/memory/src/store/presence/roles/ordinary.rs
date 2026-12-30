//! Experimental local testimony, never a shared fact. Keep the same
//! role witnesses for both directions of a request.
use super::*;
use crate::tagger::closed;

#[derive(Default)]
pub(super) struct School {
    links: BTreeSet<String>,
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
    actor: BTreeSet<String>,
    object: BTreeSet<String>,
}
type Report = (Key, String, Option<String>, Details);
struct Request {
    scope: Option<String>,
    modifiers: BTreeSet<String>,
    form: (String, Option<String>),
    action: String,
    known: String,
}
impl School {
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
    pub(super) fn report(&self, text: &str, kinds: &Kinds) -> Option<Report> {
        if let Some((k, a, t)) = self.read(text) {
            return Some((k, a, t, Details::default()));
        }
        if self.links.is_empty() {
            return None;
        }
        let mut ws = tokens(text, '.')?;
        let scope = self.scope(&mut ws)?;
        let mut verbs = ws
            .iter()
            .enumerate()
            .filter(|(_, w)| self.past.values().any(|p| p == *w));
        let (i, action) = verbs.next()?;
        if verbs.next().is_some() {
            return None;
        }
        let noun = |span: &[String]| {
            let [m, descriptions @ .., head] = span else {
                return None;
            };
            if !article(m) || closed(head).is_some() {
                return None;
            }
            let mut mods = BTreeSet::new();
            for word in descriptions {
                let evidence = kinds.could_be(word);
                let support = evidence
                    .iter()
                    .find(|(part, _)| *part == Part::Describer)
                    .map_or(0, |v| v.1);
                let competing: u64 = evidence
                    .iter()
                    .filter(|(part, _)| *part != Part::Describer)
                    .map(|v| u64::from(v.1))
                    .sum();
                if closed(word).is_some()
                    || support < 2
                    || u64::from(support) <= competing
                    || !mods.insert(word.clone())
                {
                    return None;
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
    pub(super) fn denial(&self, text: &str) -> Option<(Key, String)> {
        let ws = tokens(text, '.')?;
        let (actor, past, object) = match ws.as_slice() {
            [m, a, did, not, base, n, b]
                if article(m) && article(n) && did == "did" && not == "not" =>
            {
                (a, self.past.get(base)?, b)
            }
            [m, a, never, past, n, b] if article(m) && article(n) && never == "never" => {
                (a, past, b)
            }
            [m, b, was, not, past, by, n, a]
                if article(m) && article(n) && was == "was" && not == "not" && by == "by" =>
            {
                (a, past, b)
            }
            _ => return None,
        };
        Some(((past.clone(), object.clone()), actor.clone()))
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

impl Roles {
    pub(in super::super) fn ordinary_answer(
        &self,
        question: &str,
    ) -> Option<(&str, u64, usize, &str)> {
        let school = self.ordinary.as_ref()?;
        let q = school.request(question)?;
        let counts = school.votes.get(&q.form)?;
        let (want_actor, n) = match (counts[0].len(), counts[1].len()) {
            (n, 0) if n >= 2 => (true, n),
            (0, n) if n >= 2 => (false, n),
            _ => return None,
        };
        let mut answer = None;
        for ((verb, object), witnesses) in self.recent.iter().chain(&self.older) {
            if *verb != q.action {
                continue;
            }
            for ((actor, time, detail), turn) in witnesses {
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
                    if answer.is_some() {
                        return None;
                    }
                    answer = Some((unknown.as_str(), *turn, n, verb.as_str()));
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
}
