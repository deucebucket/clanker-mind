//! Experimental local testimony, never a shared fact. Keep the same
//! role witnesses for both directions of a request.
use super::*;
use crate::tagger::closed;

#[derive(Default)]
pub(super) struct School {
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
struct Request {
    form: (String, Option<String>),
    action: String,
    known: String,
}
impl School {
    fn request(&self, text: &str) -> Option<Request> {
        let words = tokens(text, '?')?;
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
            form: (ask.clone(), helper),
            action: past.clone(),
            known: known.clone(),
        })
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
    fn learn(forms: &str, questions: &str) -> Option<Self> {
        let mut result = Self::default();
        for row in forms.lines() {
            let parts: Vec<_> = row.split('\t').collect();
            let [_, past, _, passive, emphatic] = parts.as_slice() else {
                return None;
            };
            let (p, d, e) = (
                tokens(past, '.')?,
                tokens(passive, '.')?,
                tokens(emphatic, '.')?,
            );
            let ([a, v, b], [other, was, done, by, agent], [actor, did, base, obj]) =
                (p.as_slice(), d.as_slice(), e.as_slice())
            else {
                return None;
            };
            if (a, b) != (agent, other)
                || (a, b) != (actor, obj)
                || a == b
                || was != "was"
                || by != "by"
                || did != "did"
                || v != done
                || closed(base).is_some()
                || closed(v).is_some()
            {
                return None;
            }
            if result
                .past
                .insert(base.clone(), v.clone())
                .is_some_and(|prior| prior != *v)
            {
                return None;
            }
        }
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
            for ((actor, _), turn) in witnesses {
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
    /// This source is a visitor report, with no implication of verification.
    pub fn ordinary_argument(&self, question: &str) -> Option<(&str, u64, usize)> {
        let (word, turn, votes, _) = self.roles.ordinary_answer(question)?;
        Some((word, turn, votes))
    }
}
