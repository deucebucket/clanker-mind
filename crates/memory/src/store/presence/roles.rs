//! Volatile role bindings. Only user reports can supply an actor. No sentence,
//! generated candidate, or shared association counts as a witness.
use super::*;

type Key = (String, String);
type Witnesses = BTreeMap<String, u64>;

#[derive(Default)]
pub(super) struct Roles {
    pub enabled: bool,
    turn: u64,
    touched: BTreeMap<Key, u64>,
    recent: BTreeMap<Key, Witnesses>,
    older: BTreeMap<Key, Witnesses>,
    pub receipt: Option<RoleReceipt>,
    differences: Vec<Disagreement>,
    retired: BTreeMap<Key, Witnesses>,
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
    /// Whether the current subject index missed and required older context.
    pub older: bool,
    /// Actors explicitly withdrawn and their withdrawal turns.
    pub withdrawn: Vec<(String, u64)>,
}

// Accept only a single unqualified relation with an unambiguous object.
// Wider clauses stay unresolved until the structural chart can bind them.
fn relation(text: &str, p: &Parsed) -> Option<Key> {
    if crate::boundary(text) != crate::Boundary::Closed
        || text
            .trim()
            .trim_end_matches(['.', '!', '?'])
            .contains(['.', ',', '!', '?', ':', ';', '“', '”', '"'])
    {
        return None;
    }
    let [head, action, marker, object] = p.words.as_slice() else {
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
    Some((action.word.clone(), object.word.clone()))
}
impl Roles {
    pub(super) fn lookup(&self, text: &str, p: &Parsed) -> Option<RoleReceipt> {
        if !self.enabled || !p.question {
            return None;
        }
        let key = relation(text, p)?;
        let older = !self.recent.contains_key(&key);
        let found = self.recent.get(&key).or_else(|| self.older.get(&key))?;
        Some(RoleReceipt {
            withdrawn: self
                .retired
                .get(&key)
                .into_iter()
                .flatten()
                .map(|(a, n)| (a.clone(), *n))
                .collect(),
            action: key.0,
            object: key.1,
            older,
            witnesses: found.iter().map(|(actor, n)| (actor.clone(), *n)).collect(),
        })
    }
    fn retract(&mut self, text: &str, p: &Parsed) {
        if text.contains(['"', '“', '”', ',', ':', ';', '?']) {
            return;
        }
        let (head, verb, marker, object) = match p.words.as_slice() {
            [head, aux, neg, v, m, o] if aux.word == "did" && neg.word == "not" => (head, v, m, o),
            [head, aux, v, m, o] if aux.word == "didn't" => (head, v, m, o),
            _ => return,
        };
        if marker.part != Part::Marker || object.part != Part::Thing {
            return;
        }
        // Exact regular morphology only. Never erase a nearby prefix match.
        let stem = &verb.word;
        for past in [format!("{stem}ed"), format!("{stem}d")] {
            let key = (past, object.word.clone());
            if let Some(w) = self
                .recent
                .get_mut(&key)
                .or_else(|| self.older.get_mut(&key))
            {
                if w.remove(&head.word).is_some() {
                    self.retired
                        .entry(key)
                        .or_default()
                        .insert(head.word.clone(), self.turn);
                }
            }
        }
    }
    pub(super) fn commit(&mut self, text: &str, base: &Weights) {
        if !self.enabled {
            return;
        }
        self.turn += 1;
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
        if p.question || crate::boundary(text) != crate::Boundary::Closed {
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
            if denied(&p) {
                self.retract(body, &p);
                continue;
            }
            if let Some(key) = relation(body, &p) {
                self.touched.insert(key.clone(), self.turn);
                let prior = self.older.remove(&key).unwrap_or_default();
                let active = self.recent.entry(key.clone()).or_insert(prior);
                let actor = p.words[0].word.clone();
                if repair.is_some() {
                    for name in active.keys().filter(|n| **n != actor) {
                        self.retired
                            .entry(key.clone())
                            .or_default()
                            .insert(name.clone(), self.turn);
                    }
                    active.clear();
                }
                if let Some(old) = self.retired.get_mut(&key) {
                    old.remove(&actor);
                }
                active.insert(actor, self.turn);
            }
        }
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
        let receipt = self.local.as_ref()?.roles.lookup(text, &self.parse(text))?;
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
