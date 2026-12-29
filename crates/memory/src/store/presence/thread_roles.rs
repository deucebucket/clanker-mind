//! A visitor's earlier use can disambiguate a later occurrence only with
//! another shared content cue. This is evidence of grammar, never a fact.
use super::{states::scope, *};

const NOUN: u8 = 1;
const VERB: u8 = 2;
type Roles = BTreeMap<String, u8>;

#[derive(Default)]
pub(super) struct ThreadRoles {
    // Word -> companion -> observed roles. Conflicting observations remain open.
    prior: BTreeMap<String, Roles>,
}

fn content(p: Part) -> bool {
    matches!(p, Part::Thing | Part::Action | Part::Describer)
}

enum Mode {
    Observe,
    Request,
    Draft,
}

impl ThreadRoles {
    fn inspect(
        &self,
        text: &str,
        base: &Weights,
        mode: Mode,
    ) -> (Roles, Vec<(String, String, u8)>) {
        let mut found = Roles::new();
        let mut links = Vec::new();
        let Some((visible, _)) = scope::scan(text) else {
            return (found, links);
        };
        let slots = base.voice.slot_evidence(&base.kinds);
        for s in sentences(&visible) {
            if s.contains(scope::OBJECT) {
                continue;
            }
            let p = tag(s, &base.kinds);
            let words = &p.words;
            let neighbors = |j: usize| words.get(j).map(|t| t.word.as_str());
            for (i, t) in words.iter().enumerate() {
                if !content(t.part) {
                    continue;
                }
                let counts = base.kinds.could_be(&t.word);
                if ![Part::Thing, Part::Action]
                    .iter()
                    .all(|r| counts.iter().any(|(part, _)| part == r))
                {
                    continue;
                }
                let [a, b] = slots.odds(
                    &t.word,
                    i.checked_sub(1).and_then(neighbors),
                    neighbors(i + 1),
                );
                let score = a + b / 4.;
                let local = if score.abs() < std::f64::consts::LN_2 {
                    0
                } else if score > 0. {
                    NOUN
                } else {
                    VERB
                };
                let direct = match t.part {
                    Part::Thing => NOUN,
                    Part::Action => VERB,
                    _ => 0,
                };
                let confirmed = direct != 0 && direct == local;
                let explicit = t.sure && direct != 0;
                let role = if explicit { direct } else { local };
                let entry = found.entry(t.word.clone()).or_default();
                match mode {
                    Mode::Observe if confirmed => {
                        // Keep adjacent ties only, never the sentence or its order.
                        for neighbor in [
                            i.checked_sub(1).and_then(|j| words.get(j)),
                            words.get(i + 1),
                        ]
                        .into_iter()
                        .flatten()
                        {
                            if content(neighbor.part) && neighbor.word != t.word {
                                links.push((t.word.clone(), neighbor.word.clone(), role));
                            }
                        }
                    }
                    Mode::Request => {
                        let Some(prior) = self.prior.get(&t.word) else {
                            continue;
                        };
                        let witness = words
                            .iter()
                            .filter_map(|w| prior.get(&w.word))
                            .fold(0, |m, n| m | *n);
                        // Do not force an old interpretation on a clear new role.
                        if witness == NOUN || witness == VERB {
                            *entry |= if explicit || confirmed { role } else { witness };
                        }
                    }
                    Mode::Draft => *entry |= role,
                    _ => {}
                }
            }
        }
        (found, links)
    }

    pub(super) fn observe(&mut self, text: &str, base: &Weights) {
        for (word, other, role) in self.inspect(text, base, Mode::Observe).1 {
            *self
                .prior
                .entry(word)
                .or_default()
                .entry(other)
                .or_default() |= role;
        }
    }
}

impl Local {
    /// Frozen experimental checks only.
    pub fn track_thread_roles(&mut self) {
        assert!(self.frozen);
        self.thread_roles = Some(ThreadRoles::default());
    }
}

impl MemoryStore {
    /// Return a mask for an alternative matching every conflicting occurrence.
    /// An empty mask leaves the original choice in place.
    pub fn role_repairs<'a>(
        &self,
        text: &str,
        original: &str,
        drafts: impl Iterator<Item = &'a str>,
    ) -> Vec<bool> {
        let Some(roles) = self.local.as_ref().and_then(|l| l.thread_roles.as_ref()) else {
            return vec![];
        };
        let (mut wanted, _) = roles.inspect(text, &self.all, Mode::Request);
        wanted.retain(|_, m| matches!(*m, NOUN | VERB));
        if wanted.is_empty() {
            return vec![];
        }
        let read = |s: &str| roles.inspect(s, &self.all, Mode::Draft).0;
        let first = read(original);
        let mut conflicts = wanted.clone();
        conflicts.retain(|w, r| {
            first
                .get(w)
                .is_some_and(|v| matches!(*v, NOUN | VERB) && v != r)
        });
        if conflicts.is_empty() {
            return vec![];
        }
        drafts
            .map(|s| {
                let candidate = read(s);
                conflicts.iter().all(|(w, r)| candidate.get(w) == Some(r))
                    && wanted
                        .iter()
                        .all(|(w, r)| candidate.get(w).is_none_or(|v| v == r))
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn learn(base: &mut Weights, text: &str) {
        base.voice.read(text);
        let parsed = tag(text, &base.kinds);
        base.kinds.learn(&parsed);
    }

    #[test]
    fn roles_need_an_independent_cue_and_follow_a_clear_change() {
        let mut base = Weights::default();
        for word in [
            "bell", "ring", "spring", "watch", "mill", "brush", "stone", "book", "call", "seal",
            "dance", "plant",
        ] {
            for _ in 0..6 {
                learn(&mut base, &format!("I see the {word}."));
                learn(&mut base, &format!("They {word} the door."));
                learn(&mut base, &format!("The blue {word} is here."));
            }
        }
        // The original lessons used every neighbor equally often in both
        // jobs. They supplied no independent evidence for this position.
        let mut uncertain = ThreadRoles::default();
        uncertain.observe("The blue ring is here.", &base);
        assert!(!uncertain.prior.contains_key("ring"));
        for word in [
            "vase", "folder", "jacket", "bicycle", "cup", "kitten", "envelope", "marble", "pencil",
            "bag", "carpet", "lamp",
        ] {
            for _ in 0..8 {
                learn(&mut base, &format!("I see the {word}."));
                learn(&mut base, &format!("The blue {word} is here."));
            }
        }
        for word in [
            "open", "close", "repair", "clean", "paint", "move", "carry", "replace", "find",
            "spot", "buy", "measure",
        ] {
            for _ in 0..8 {
                learn(&mut base, &format!("They {word} the door."));
            }
        }
        for word in [
            "ring", "watch", "brush", "book", "call", "seal", "dance", "plant",
        ] {
            let mut chat = ThreadRoles::default();
            let report = format!("The blue {word} is here.");
            let prompt = format!("Where is the blue {word}?");
            let changed = format!("Can they {word} the blue door?");
            let current = |r: &ThreadRoles, text: &str| {
                r.inspect(text, &base, Mode::Request)
                    .0
                    .get(word)
                    .copied()
                    .unwrap_or(0)
            };
            assert_eq!(current(&chat, &prompt), 0);
            chat.observe(&format!("He asked, “{report}”"), &base);
            assert_eq!(current(&chat, &prompt), 0);
            chat.observe(&report, &base);
            assert_eq!(current(&chat, &prompt), NOUN, "{word}");
            assert_eq!(current(&chat, &changed), VERB, "{word}");
            assert_eq!(current(&chat, &format!("Where is the other {word}?")), 0);
            assert_eq!(current(&ThreadRoles::default(), &prompt), 0);
            let mixed = format!("They {word} the {word}.");
            assert_eq!(
                chat.inspect(&mixed, &base, Mode::Draft).0[word],
                NOUN | VERB
            );
            let before = chat.prior.clone();
            let _ = chat.inspect(&changed, &base, Mode::Draft);
            assert_eq!(before, chat.prior);
        }
    }

    #[test]
    fn a_word_alone_cannot_vote_for_its_own_neighbors() {
        let mut base = Weights::default();
        for count in [1, 5, 30, 100] {
            for _ in 0..count {
                learn(&mut base, "They stone the road.");
            }
            let slots = base.voice.slot_evidence(&base.kinds);
            for x in slots.odds("stone", Some("they"), Some("the")) {
                assert!(x.abs() < 1e-10, "{count} {x}");
            }
            assert_eq!(slots.odds("cloud", None, None), [0., 0.]);
        }
    }
}
