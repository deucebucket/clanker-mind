//! A reviewed comment can accompany a request. Keep independent support
//! for words filling each slot, never the comment or a response.
use super::*;

#[derive(Default)]
pub(super) struct Appraisals {
    frames: BTreeMap<(String, String), BTreeSet<String>>,
    modifiers: BTreeMap<String, BTreeSet<String>>,
    heads: BTreeMap<String, BTreeSet<String>>,
}
struct Comment {
    frame: (String, String),
    modifier: String,
    head: String,
}
fn split(text: &str) -> Option<(Comment, &str)> {
    let mut clauses = sentences(text.trim());
    let ws = tokens(clauses.next()?, '.')?;
    let question = clauses.next()?.trim();
    let [subject, copula, m, modifier, head] = ws.as_slice() else {
        return None;
    };
    if clauses.next().is_some()
        || !article(m)
        || !question.ends_with('?')
        || closed(modifier).is_some()
        || closed(head).is_some()
    {
        return None;
    }
    Some((
        Comment {
            frame: (subject.clone(), copula.clone()),
            modifier: modifier.clone(),
            head: head.clone(),
        },
        question,
    ))
}
impl Appraisals {
    pub(super) fn request<'a>(&self, text: &'a str) -> Option<&'a str> {
        let (c, question) = split(text)?;
        (self.frames.get(&c.frame)?.len() >= 2
            && self.modifiers.get(&c.modifier)?.len() >= 2
            && self.heads.get(&c.head)?.len() >= 2)
            .then_some(question)
    }
    fn learn(school: &School, rows: &str) -> Option<Self> {
        let mut out = Self::default();
        for row in rows.lines() {
            let (turn, reference) = row.split_once('\t')?;
            let (c, question) = split(turn)?;
            let q = school.request(question)?;
            if q != school.request(reference)? || !school.votes.contains_key(&q.form) {
                return None;
            }
            out.frames.entry(c.frame).or_default().insert(q.action);
            out.modifiers
                .entry(c.modifier.clone())
                .or_default()
                .insert(c.head.clone());
            out.heads.entry(c.head).or_default().insert(c.modifier);
        }
        (!out.frames.is_empty()).then_some(out)
    }
}
impl Local {
    /// Install supervised examples of a comment that preserves a question.
    pub fn appraisals(&mut self, rows: &str) -> bool {
        if self.roles.turn != 0 || !self.roles.paragraphs {
            return false;
        }
        let Some(school) = self.roles.ordinary.as_mut() else {
            return false;
        };
        let Some(appraisals) = Appraisals::learn(school, rows) else {
            return false;
        };
        school.appraisals = appraisals;
        true
    }
}
