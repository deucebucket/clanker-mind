//! Frozen diagnostic for unsupported possessions. A topic association,
//! quantity in the visitor's turn or a previous draft cannot supply a fact.
use super::{ask, states::scope, Ask, Local, MemoryStore, Owner};

fn terms(text: &str) -> Vec<&str> {
    text.split(|c: char| !c.is_alphanumeric() && c != '\'')
        .filter(|s| !s.is_empty())
        .collect()
}

fn possession(verb: &str, rest: &[&str]) -> bool {
    match verb {
        "own" | "owns" | "owned" | "possess" | "possessed" => true,
        "have" | "has" | "had" => !matches!(
            rest.first(),
            Some(
                &"to"
                    | &"been"
                    | &"seen"
                    | &"heard"
                    | &"done"
                    | &"ever"
                    | &"tried"
                    | &"read"
                    | &"visited"
                    | &"learned"
                    | &"made"
            )
        ),
        _ => false,
    }
}

fn request(words: &[&str]) -> bool {
    if words.iter().any(|w| {
        matches!(
            *w,
            "if" | "suppose" | "imagine" | "asked" | "said" | "whether" | "pretend"
        )
    }) {
        return false;
    }
    for (i, w) in words.iter().enumerate() {
        let rest = &words[i + 1..];
        match (*w, rest) {
            ("do" | "did" | "don't" | "didn't", ["you", tail @ ..]) => {
                let tail = tail.strip_prefix(&["currently"]).unwrap_or(tail);
                if let Some((verb, object)) = tail.split_first() {
                    if possession(verb, object)
                        && (!object.is_empty()
                            || words[..i].contains(&"many")
                            || words[..i].contains(&"what"))
                    {
                        return true;
                    }
                }
            }
            ("have", ["you", "got", _, ..]) => return true,
            _ => {}
        }
    }
    false
}

/// A per-turn check, never a learned preference or an assertion of absence.
#[derive(Default, Clone, Copy)]
pub struct OwnershipGuard(bool);

impl OwnershipGuard {
    /// Is this an actual question about possessions of the addressee?
    pub fn active(self) -> bool {
        self.0
    }

    /// Reject unsupported answers in any clause of an ungrounded draft.
    pub fn permits(self, draft: &str) -> bool {
        if !self.0 {
            return true;
        }
        let Some((visible, _)) = scope::scan(draft) else {
            return false;
        };
        let lower = visible.to_lowercase();
        for sentence in lower.split_inclusive(['.', '!', '?', ';', '\n']) {
            let words = terms(sentence);
            if words.is_empty() {
                continue;
            }
            let question = sentence.ends_with('?');
            let first = words
                .iter()
                .find(|w| !matches!(**w, "oh" | "well" | "hmm" | "um" | "actually"));
            if !question
                && first.is_some_and(|w| {
                    matches!(
                        *w,
                        "yes"
                            | "yeah"
                            | "yep"
                            | "sure"
                            | "absolutely"
                            | "no"
                            | "nope"
                            | "none"
                            | "neither"
                            | "definitely"
                    )
                })
            {
                return false;
            }
            if !question
                && words.iter().any(|w| {
                    w.parse::<u64>().is_ok()
                        || matches!(
                            *w,
                            "zero"
                                | "one"
                                | "two"
                                | "three"
                                | "four"
                                | "five"
                                | "six"
                                | "seven"
                                | "eight"
                                | "nine"
                                | "ten"
                                | "several"
                                | "both"
                        )
                })
            {
                return false;
            }
            for (i, word) in words.iter().enumerate() {
                if matches!(*word, "my" | "mine" | "our" | "ours") {
                    return false;
                }
                if matches!(*word, "i" | "we" | "i've" | "we've" | "i'd" | "we'd") {
                    let tail = &words[i + 1..];
                    if word.ends_with("'ve") && tail.first() == Some(&"got") {
                        return false;
                    }
                    for (j, verb) in tail.iter().enumerate() {
                        if matches!(*verb, "you" | "they" | "she" | "he") {
                            break;
                        }
                        if possession(verb, &tail[j + 1..])
                            || (*verb == "got" && !tail[j + 1..].starts_with(&["to"]))
                        {
                            return false;
                        }
                    }
                    if matches!(
                        tail,
                        ["do" | "don't" | "did" | "didn't" | "haven't" | "hadn't"]
                    ) {
                        return false;
                    }
                }
            }
        }
        true
    }
}

impl Local {
    /// Enable only in a frozen, disposable presence.
    pub fn guard_possessions(&mut self) {
        self.ownership = self.frozen;
    }
    /// Inspect the current turn only. Earlier mentions do not establish ownership.
    pub fn ownership_guard(&self, text: &str) -> OwnershipGuard {
        if !self.frozen || !self.ownership {
            return OwnershipGuard::default();
        }
        if matches!(
            ask(text),
            Some(Ask::Value(Owner::Listener, _) | Ask::Who(Owner::Listener))
        ) {
            return OwnershipGuard(true);
        }
        let Some((visible, _)) = scope::scan(text) else {
            return OwnershipGuard::default();
        };
        let visible = visible.to_lowercase();
        let last = visible
            .trim_end()
            .split_inclusive(['.', '?', '!', ';'])
            .next_back()
            .unwrap_or("")
            .trim();
        if !last.ends_with('?') || last.contains(scope::OBJECT) {
            return OwnershipGuard::default();
        }
        if let Some((head, _)) = last.split_once(',') {
            if head.split_whitespace().count() == 1
                && !matches!(head, "clanker" | "hey" | "well" | "so" | "okay")
            {
                return OwnershipGuard::default();
            }
        }
        OwnershipGuard(request(&terms(last)))
    }
}

impl MemoryStore {
    pub(in crate::store) fn needs_self_source(&self) -> bool {
        self.local.as_ref().is_some_and(|l| l.frozen && l.ownership)
    }

    /// Selection constraint for ordinary voice drafts on a frozen test copy.
    pub fn ownership_guard(&self, text: &str) -> OwnershipGuard {
        self.local
            .as_ref()
            .map_or_else(OwnershipGuard::default, |l| l.ownership_guard(text))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_frozen_explicit_trials_constrain_drafts() {
        let mut local = Local::default();
        let q = "Do you own a violin?";
        local.guard_possessions();
        assert!(!local.ownership_guard(q).active());
        local.freeze_weights();
        assert!(!local.ownership_guard(q).active());
        local.guard_possessions();
        for text in [
            q,
            "I have three. How many violins do you have?",
            "Have you got a violin?",
            "Did you possess a violin?",
        ] {
            let guard = local.ownership_guard(text);
            assert!(guard.active(), "{text}");
            for claim in [
                "I own it.",
                "I don't have any.",
                "No.",
                "Two.",
                "Sure!",
                "I do.",
                "Interesting. I've got a violin.",
                "We have some.",
                "My violin.",
                "I have 93.",
                "I don’t.",
            ] {
                assert!(!guard.permits(claim), "{text} / {claim}");
            }
            for other in [
                "Why do you ask?",
                "I have to check.",
                "I have heard music.",
                "I don't know.",
                "Who owns the violin?",
            ] {
                assert!(guard.permits(other), "{text} / {other}");
            }
        }
        for text in [
            "Have you heard a violin?",
            "Do you have to practice?",
            "If you had a violin, would you practice?",
            "Do I own it?",
            "He asked, “Do you have a violin?”",
            "Mara, do you own a violin?",
            "I have a violin.",
        ] {
            let guard = local.ownership_guard(text);
            assert!(!guard.active(), "{text}");
            assert!(guard.permits("I do."));
        }
    }

    #[test]
    fn word_substitution_and_lookup_obey_the_same_source_after_reload() {
        use crate::store::presence::DreamBank;
        use crate::store::{fresh_path, Cue, Subject, Vadugwi};
        let dir = std::env::temp_dir().join(format!(
            "self-source-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&dir).unwrap();
        let file = dir.join("test.words");
        let mut seed = MemoryStore::open(&file).unwrap();
        for weights in [&mut seed.all, &mut seed.fresh] {
            weights.told("a", None, "Your name is Rowan.", Vadugwi::NEUTRAL);
        }
        seed.save_fresh().unwrap();
        let subject = Subject::default();
        let cue = Cue {
            text: "Who are you?",
            earlier: None,
            subject: &subject,
            felt: Vadugwi::NEUTRAL,
            state: Vadugwi::NEUTRAL,
            target: Vadugwi::NEUTRAL,
        };
        let pull = Default::default();
        for expected in [None, Some("Emery"), Some("Ash")] {
            if let Some(value) = expected {
                seed.know_self("name", value).unwrap();
            }
            for settled in [false, true] {
                if settled {
                    seed.settle().unwrap();
                }
                let snapshot = || {
                    [
                        std::fs::read(&file).ok(),
                        std::fs::read(fresh_path(&file)).ok(),
                    ]
                };
                let before = snapshot();
                let mut db = MemoryStore::open(&file).unwrap();
                let mut session = Local::default();
                session.freeze_weights();
                session.guard_possessions();
                let mut local = Some(Box::new(session));
                for active in [false, true, false, true] {
                    if active != db.is_local() {
                        db.exchange_local(&mut local, &DreamBank::default());
                    }
                    let permitted = if active {
                        expected
                    } else {
                        expected.or(Some("Rowan"))
                    };
                    assert_eq!(db.moment(&cue, &pull).own_name, permitted);
                    let answer = db.fill("b", cue.text);
                    assert_eq!(answer.is_some(), permitted.is_some());
                    if let Some(name) = permitted {
                        assert!(answer.unwrap().text.contains(name));
                    }
                }
                assert_eq!(before, snapshot());
            }
        }
        std::fs::remove_dir_all(dir).unwrap();
    }
}
