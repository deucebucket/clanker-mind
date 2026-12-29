//! A reviewed contrast can teach a base verb and a finite past form.
//! The two words are retained separately from their teaching context.
use super::*;

/// Evidence for individual base → past links. Human-reviewed paired examples
/// only. This does not infer a tense from an isolated suffix or user claim.
#[derive(Clone, Default)]
pub struct PastForms(BTreeMap<String, BTreeMap<String, BTreeSet<u64>>>);
impl PastForms {
    /// One vote per reviewed source and base. Replace a mislabeled vote by
    /// teaching the corrected contrast with the same source number.
    pub fn contrast(&mut self, source: u64, emphatic: &str, simple: &str) -> bool {
        let complete = |s: &str| {
            crate::boundary(s) == crate::Boundary::Closed
                && s.trim_end().strip_suffix('.').is_some_and(|body| {
                    body.chars().all(|c| c.is_alphabetic() || c.is_whitespace())
                })
        };
        if !complete(emphatic) || !complete(simple) {
            return false;
        }
        let kinds = Kinds::default();
        let (left, right) = (tag(emphatic, &kinds), tag(simple, &kinds));
        let ([a, did, v, m, o], [actor, past, marker, obj]) =
            (left.words.as_slice(), right.words.as_slice())
        else {
            return false;
        };
        if did.word != "did"
            || a.word != actor.word
            || m.word != marker.word
            || o.word != obj.word
            || actor.part != Part::Thing
            || m.part != Part::Marker
            || o.part != Part::Thing
            || v.part != Part::Action
            || past.part != Part::Action
            || left.question
            || right.question
            || denied(&left)
            || denied(&right)
        {
            return false;
        }
        let alternatives = self.0.entry(v.word.clone()).or_default();
        if alternatives
            .get(&past.word)
            .is_some_and(|sources| sources.contains(&source))
        {
            return false;
        }
        for sources in alternatives.values_mut() {
            sources.remove(&source);
        }
        alternatives.retain(|_, s| !s.is_empty());
        alternatives
            .entry(past.word.clone())
            .or_default()
            .insert(source)
    }
    // Do not reverse an ambiguous spelling, even with a majority in
    // one direction. Require a supported forward mapping as well.
    pub(super) fn base_for(&self, past: &str) -> Option<&str> {
        let mut matches = self
            .0
            .iter()
            .filter(|(_, choices)| choices.contains_key(past));
        let (base, _) = matches.next()?;
        (matches.next().is_none() && self.resolve(base) == Some(past)).then_some(base)
    }

    /// A single lesson or tied evidence cannot decide between irregular forms.
    pub fn resolve(&self, base: &str) -> Option<&str> {
        let choices = self.0.get(base)?;
        let total: usize = choices.values().map(|s| s.len()).sum();
        choices
            .iter()
            .find(|(_, support)| support.len() >= 2 && support.len() > total / 2)
            .map(|(w, _)| w.as_str())
    }
}
impl Local {
    /// Install an isolated school snapshot before hearing the first turn.
    pub fn use_forms(&mut self, forms: &PastForms) {
        self.roles.forms = forms.clone();
    }
}

#[cfg(test)]
mod reverse_tests {
    use super::*;

    #[test]
    fn reverse_requires_consensus_and_unique_base() {
        let mut forms = PastForms::default();
        for (base, past) in [("feel", "felt"), ("write", "wrote"), ("buy", "bought")] {
            let teach = |forms: &mut PastForms, source, root: &str, action: &str| {
                forms.contrast(
                    source,
                    &format!("Tara did {root} the object."),
                    &format!("Tara {action} the object."),
                )
            };
            assert!(teach(&mut forms, 1, base, past));
            assert!(!teach(&mut forms, 1, base, past));
            assert_eq!(forms.base_for(past), None);
            assert!(teach(&mut forms, 2, base, past));
            assert_eq!(forms.base_for(past), Some(base));
            // Inject a competing source, then correct the same source.
            assert!(teach(&mut forms, 2, base, "moved"));
            assert_eq!(forms.base_for(past), None);
            assert!(teach(&mut forms, 2, base, past));
            assert_eq!(forms.base_for(past), Some(base));
            assert!(teach(&mut forms, 3, "move", past));
            assert_eq!(forms.base_for(past), None);
            assert!(teach(&mut forms, 3, "move", "moved"));
            assert_eq!(forms.base_for(past), Some(base));
        }
        assert_eq!(forms.base_for("unknown"), None);
    }
}
