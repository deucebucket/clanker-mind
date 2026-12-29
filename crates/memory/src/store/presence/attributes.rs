//! Reviewed paraphrases teach predicate → attribute. Visitor claims stay local.
use super::*;
mod school;
pub use school::AttributeSchool;

/// Predicate and attribute votes from reviewed equivalent declarations.
#[derive(Default, Clone)]
pub struct Attributes {
    votes: BTreeMap<String, BTreeMap<u64, Pair>>,
}

// A single, affirmative, present declaration. Do not shorten a compound
// value or silently drop punctuation, attribution, doubt or a condition.
fn declaration(text: &str) -> Option<(String, String, String)> {
    let body = text.trim().strip_suffix('.')?;
    let words: Vec<_> = body.split_whitespace().collect();
    let [owner, subject, verb, predicate, value] = words.as_slice() else {
        return None;
    };
    if !owner.eq_ignore_ascii_case("my")
        || *verb != "is"
        || ![subject, predicate, value]
            .iter()
            .all(|w| w.chars().all(char::is_alphabetic))
        || crate::boundary(text) != crate::Boundary::Closed
    {
        return None;
    }
    let claims = claims(text, &Names::new());
    let [claim] = claims.as_slice() else {
        return None;
    };
    (claim.owner == Owner::Speaker && claim.value == *value).then(|| {
        (
            claim.thing.clone(),
            predicate.to_lowercase(),
            claim.value.clone(),
        )
    })
}

impl Attributes {
    /// A reviewed source can replace its own vote. Retain no example values.
    pub fn contrast(&mut self, source: u64, statement: &str, equivalent: &str) -> bool {
        let Some((subject, predicate, value)) = declaration(statement) else {
            return false;
        };
        let Some(body) = equivalent.trim().strip_suffix('.') else {
            return false;
        };
        let words: Vec<_> = body.split_whitespace().collect();
        let [owner, relation, attribute, verb, other] = words.as_slice() else {
            return false;
        };
        if !owner.eq_ignore_ascii_case("my")
            || relation.to_lowercase().strip_suffix("'s") != Some(subject.as_str())
            || !attribute.chars().all(char::is_alphabetic)
            || *verb != "is"
            || *other != value
            || crate::boundary(equivalent) != crate::Boundary::Closed
        {
            return false;
        }
        let attribute = attribute.to_lowercase();
        self.votes
            .entry(predicate)
            .or_default()
            .insert(source, (subject.clone(), attribute.clone()))
            != Some((subject, attribute))
    }

    fn resolve(&self, predicate: &str) -> Option<&str> {
        let votes = self.votes.get(predicate)?;
        let (subject, first) = votes.values().next()?;
        (votes.values().any(|(s, _)| s != subject) && votes.values().all(|(_, v)| v == first))
            .then_some(first)
    }
}

#[derive(Default)]
pub(super) struct Bindings {
    school: Attributes,
    values: BTreeMap<Pair, String>,
    recent: Option<Pair>,
}

fn request(text: &str) -> bool {
    let t = text.trim();
    let lower = t.to_lowercase();
    sentences(t).count() == 1
        && t.ends_with('?')
        && (lower.starts_with("what is my ") || lower.starts_with("what's my "))
        && matches!(ask(t), Some(Ask::Value(Owner::Speaker, ref key)) if key.starts_with('@'))
}

impl Local {
    /// Frozen experiments only. A different school starts with empty bindings.
    pub fn use_attributes(&mut self, school: &Attributes) {
        assert!(self.frozen);
        self.attributes = Some(Bindings {
            school: school.clone(),
            ..Default::default()
        });
    }
}
impl MemoryStore {
    /// Only the conversation owns learned attributes, including gaps left by retraction.
    pub fn needs_attribute_source(&self, text: &str) -> bool {
        self.attribute_request(text).is_some()
    }

    pub(in crate::store) fn attribute_request(
        &self,
        text: &str,
    ) -> Option<(String, Option<String>)> {
        let bindings = self.local.as_ref()?.attributes.as_ref()?;
        let Ask::Value(Owner::Speaker, key) = ask(text)? else {
            return None;
        };
        let (subject, attribute) = key.strip_prefix('@')?.split_once('/')?;
        if !bindings.school.covers(attribute) {
            return None;
        }
        // A missing or suspended record must never reopen the old generic fact path.
        let value = if request(text) {
            bindings
                .values
                .get(&(subject.into(), attribute.into()))
                .cloned()
        } else {
            None
        };
        Some((key, value))
    }
}

impl Attributes {
    fn covers(&self, attribute: &str) -> bool {
        self.votes
            .keys()
            .any(|p| self.resolve(p) == Some(attribute))
    }

    fn assignment(&self, sentence: &str) -> Option<(Pair, String)> {
        let normalized = sentence.replace('’', "'");
        let (subject, attribute, value) =
            if let Some((subject, predicate, value)) = declaration(&normalized) {
                (subject, self.resolve(&predicate)?, value)
            } else {
                let body = normalized.strip_suffix('.')?;
                let words: Vec<_> = body.split_whitespace().collect();
                let [owner, relation, attribute, verb, value] = words.as_slice() else {
                    return None;
                };
                let subject = relation.strip_suffix("'s")?;
                if !owner.eq_ignore_ascii_case("my")
                    || *verb != "is"
                    || subject.is_empty()
                    || ![subject, attribute, value]
                        .iter()
                        .all(|w| w.chars().all(char::is_alphabetic))
                    || crate::boundary(sentence) != crate::Boundary::Closed
                    || !self.covers(attribute)
                {
                    return None;
                }
                (subject.to_lowercase(), *attribute, value.to_string())
            };
        // A passive predicate may also describe an event with an adverb.
        // With no independent name evidence, leave lower-case readings open.
        if attribute == NAME && !value.starts_with(char::is_uppercase) {
            return None;
        }
        Some(((subject, attribute.into()), value))
    }

    // An unambiguous independent clause may support a value already present.
    // Never recreate a missing binding from pronouns or quotations.
    fn reaffirms(&self, words: &[&str], attribute: &str, value: &str) -> bool {
        let value = value.to_lowercase();
        let mut parts = words.rsplit(|w| matches!(*w, "but" | "yet" | "though" | "although"));
        let clause = parts.next().unwrap_or_default();
        if parts.any(|part| {
            part.iter()
                .any(|w| *w == value || *w == attribute || self.resolve(w) == Some(attribute))
        }) {
            return false;
        }
        let clause = clause.strip_prefix(&["i", "know"]).unwrap_or(clause);
        let plain: Vec<_> = clause.iter().copied().filter(|w| *w != "still").collect();
        match plain.as_slice() {
            ["its", a, "is" | "remains", v] | [v, "is", "its", a] => *a == attribute && *v == value,
            ["it", "is", p, v] => self.resolve(p) == Some(attribute) && *v == value,
            _ => false,
        }
    }

    // A withdrawal can refer to a value without repeating its owner.
    // Separate the target of that speech act from nearby unrelated descriptions.
    fn qualifies(&self, words: &[&str], key: &Pair, value: &str, only: bool) -> bool {
        let value = value.to_lowercase();
        let subject = key.0.as_str();
        let attribute = key.1.as_str();
        let mentions_value = words.contains(&value.as_str());
        let mentions_slot = words.contains(&attribute);
        if !mentions_value && !mentions_slot {
            return false;
        }
        // Never smear an unresolved attribute reference across several subjects.
        if !mentions_value && !words.contains(&subject) && !only {
            return false;
        }
        // A new explicitly owned assignment is authoritative for its own key.
        if matches!(words, ["my", noun, "is", verb, _] if *noun != subject && self.resolve(verb).is_some())
            || matches!(words, ["my", noun, "s", _, "is", _] if *noun != subject)
        {
            return false;
        }
        if words
            .windows(2)
            .any(|p| p == ["take", "back"] || p == ["took", "back"])
        {
            return true;
        }
        // Local negative polarity or epistemic qualification must concern
        // the attribute itself. A denial about a nearby object is insufficient.
        let refers = |w: &&str| *w == attribute || *w == value;
        let qualifies = |w: &&str| {
            matches!(
                *w,
                "not"
                    | "never"
                    | "no"
                    | "cannot"
                    | "unsure"
                    | "uncertain"
                    | "wrong"
                    | "mistaken"
                    | "withdrew"
                    | "withdraw"
                    | "retract"
                    | "stopped"
                    | "disputed"
                    | "doubt"
                    | "incorrect"
                    | "might"
                    | "may"
                    | "temporary"
                    | "proposed"
                    | "suggested"
                    | "forgot"
                    | "replaced"
                    | "changed"
                    | "removed"
                    | "confused"
                    | "whether"
            )
        };
        words.iter().enumerate().any(|(i, w)| {
            if !refers(w) {
                return false;
            }
            let left = &words[..i];
            let right = &words[i + 1..];
            let disputed_object = left.iter().rposition(qualifies).is_some_and(|j| {
                !left[j + 1..]
                    .iter()
                    .any(|x| matches!(*x, "but" | "although" | "because" | "while" | "and"))
                    && !matches!(
                        &left[j..],
                        ["not", "wrong" | "mistaken" | "unsure" | "uncertain", ..]
                    )
                    && !matches!(&left[..j], [.., "not"])
            });
            let disputed_subject = matches!(right, ["was" | "is" | "may" | "might", ..])
                && right
                    .iter()
                    .take_while(|x| !matches!(**x, "but" | "and" | "because"))
                    .any(qualifies);
            disputed_object || disputed_subject
        })
    }

    fn challenges(&self, words: &[&str], subject: &str, attribute: &str) -> bool {
        if !words.contains(&subject) {
            return false;
        }
        if words
            .iter()
            .any(|word| *word == attribute || self.resolve(word) == Some(attribute))
        {
            return true;
        }
        // An unfamiliar passive with a possible replacement remains unresolved.
        // A separate description or activity supplies no evidence against this slot.
        words.windows(4).any(|w| {
            w[0] == subject
                && matches!(w[1], "is" | "was")
                && w[2].ends_with("ed")
                && !self.votes.contains_key(w[2])
        })
    }
}

impl Bindings {
    pub(super) fn observe(&mut self, text: &str) {
        let mut framed = false;
        for sentence in sentences(text) {
            let sentence = sentence.trim();
            if request(sentence) {
                continue;
            }
            let words: Vec<_> = sentence
                .split(|c: char| !c.is_alphabetic())
                .filter(|s| !s.is_empty())
                .map(str::to_lowercase)
                .collect();
            let tokens: Vec<_> = words.iter().map(String::as_str).collect();
            framed |= states::introduces_other_frame(&tokens);
            if framed {
                continue;
            }
            if let Some(key) = self.recent.take() {
                let body = tokens.strip_suffix(&[key.1.as_str()]).unwrap_or(&tokens);
                if states::withdraws(body) {
                    self.values.remove(&key);
                    // This act has one resolved referent. Never apply it again to the remaining values.
                    continue;
                }
            }
            let only = self.values.len() == 1;
            self.values.retain(|key, value| {
                (only
                    && !sentence.contains(['"', '“', '”', '?'])
                    && self.school.reaffirms(&tokens, &key.1, value))
                    || !self.school.challenges(&tokens, &key.0, &key.1)
                        && !self.school.qualifies(&tokens, key, value, only)
            });
            if let Some((key, value)) = self.school.assignment(sentence) {
                self.values.insert(key.clone(), value);
                self.recent = Some(key);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn school() -> Attributes {
        let mut a = Attributes::default();
        for (id, line) in include_str!("../../../../../tools/attribute_lessons.tsv")
            .lines()
            .enumerate()
        {
            let (x, y) = line.split_once('\t').unwrap();
            assert!(a.contrast(id as u64, x, y));
        }
        a
    }

    #[test]
    fn authority_needs_distinct_subjects_and_agreement_and_can_be_corrected() {
        let mut a = Attributes::default();
        for i in 0..40 {
            assert!(a.contrast(i, "My boat is named Ariel.", "My boat's name is Ariel."));
            assert_eq!(a.resolve("named"), None);
        }
        assert!(!a.contrast(40, "My plane is named Ivy.", "My boat's name is Ivy."));
        assert!(!a.contrast(40, "My plane is named Ivy.", "My plane's name is Jim."));
        assert!(!a.contrast(40, "My plane is named Ivy", "My plane's name is Ivy."));
        assert!(a.contrast(40, "My plane is named Ivy.", "My plane's name is Ivy."));
        assert_eq!(a.resolve("named"), Some("name"));
        assert!(a.contrast(41, "My car is named Vega.", "My car's model is Vega."));
        assert_eq!(a.resolve("named"), None);
        assert!(a.contrast(41, "My car is named Vega.", "My car's name is Vega."));
        assert_eq!(a.resolve("named"), Some("name"));
    }

    #[test]
    fn declarations_are_scoped_and_only_reinstated_by_fresh_evidence() {
        let mut b = Bindings {
            school: school(),
            ..Default::default()
        };
        for s in [
            "canoe",
            "kitten",
            "bear",
            "puppy",
            "ship",
            "telescope",
            "team",
            "club",
        ] {
            let key = (s.to_owned(), "name".into());
            for unsafe_form in [
                "My S is not named Orion.",
                "My S was named Orion.",
                "My S is named Orion?",
                "My S is named Orion",
                "My S is named Orion Junior.",
                "My S is probably named Orion.",
                "If my S is named Orion, I will be glad.",
                "Your S is named Orion.",
                "They think my S is named Orion.",
                "My S is painted Orion.",
                "My S is named Orion or Vega.",
                "My S is named Orion, apparently.",
            ] {
                b.observe(&format!("My {s} is named Nova."));
                b.observe(&format!("What is my {s}'s name?"));
                assert_eq!(b.values[&key], "Nova");
                b.observe(&unsafe_form.replace(" S ", &format!(" {s} ")));
                assert!(!b.values.contains_key(&key), "{unsafe_form}");
                b.observe(&format!("My {s} is named Lyra."));
                assert_eq!(b.values[&key], "Lyra");
            }
        }
        assert_eq!(b.values.len(), 8);
    }

    #[test]
    fn corrections_target_the_adjacent_attribute_and_leave_other_subjects_alone() {
        for withdrawal in [
            "I retract that.",
            "I was wrong about that name.",
            "I was mistaken about it.",
            "Scratch that.",
            "I withdraw that name.",
            "I was only joking.",
        ] {
            let mut b = Bindings {
                school: school(),
                ..Default::default()
            };
            b.observe("My island is named Selene. My boat is named Arielle.");
            b.observe(withdrawal);
            assert_eq!(b.values.len(), 1, "{withdrawal}");
            assert_eq!(b.values[&("island".into(), "name".into())], "Selene");
        }
        for protected in [
            "I was not joking.",
            "I was mistaken about that color.",
            "She said I was joking.",
            "That was fun. I retract that.",
        ] {
            let mut b = Bindings {
                school: school(),
                ..Default::default()
            };
            b.observe("My island is named Selene.");
            b.observe(protected);
            assert_eq!(b.values.len(), 1, "{protected}");
        }
        let mut b = Bindings {
            school: school(),
            ..Default::default()
        };
        b.observe("Here is an example. My island is named Selene.");
        assert!(b.values.is_empty());
    }
}
