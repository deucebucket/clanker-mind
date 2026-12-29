//! Reviewed paraphrases teach predicate → attribute. Visitor claims stay local.
use super::*;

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

    pub(in crate::store) fn bound_value(&self, text: &str, thing: &str) -> Option<String> {
        let bindings = self.attributes.as_ref()?;
        let (subject, attribute) = thing.strip_prefix('@')?.split_once('/')?;
        // Multi-clause questions may contain a new correction or another request.
        if !request(text) {
            return None;
        }
        bindings
            .values
            .get(&(subject.into(), attribute.into()))
            .cloned()
    }
}

impl MemoryStore {
    /// A learned attribute request without a fact cannot be answered by free association.
    pub fn needs_attribute_source(&self, text: &str) -> bool {
        let Some(bindings) = self.local.as_ref().and_then(|l| l.attributes.as_ref()) else {
            return false;
        };
        let Some(Ask::Value(Owner::Speaker, key)) = ask(text) else {
            return false;
        };
        let Some((_, attribute)) = key.split_once('/') else {
            return false;
        };
        request(text)
            && bindings
                .school
                .votes
                .keys()
                .any(|p| bindings.school.resolve(p) == Some(attribute))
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
                }
            }
            // Suspend stale values even when the new wording cannot be parsed.
            self.values
                .retain(|(subject, _), _| !words.contains(subject));
            if let Some((subject, predicate, value)) = declaration(sentence) {
                if let Some(attribute) = self.school.resolve(&predicate) {
                    let key = (subject, attribute.into());
                    self.values.insert(key.clone(), value);
                    self.recent = Some(key);
                }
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
