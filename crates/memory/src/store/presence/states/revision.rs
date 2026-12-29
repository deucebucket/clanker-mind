//! Read discourse acts over the source and object of an adjacent claim.
//! No input text or quoted span survives this pass.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Effect {
    Withdraw,
    Uncertain,
    ExternalSource,
    RepeatNext,
}

fn reference(words: &[&str]) -> bool {
    matches!(
        words,
        ["that" | "this" | "it"]
            | [
                "my" | "the" | "that",
                "statement" | "claim" | "answer" | "report"
            ]
            | ["what", "i", "said" | "wrote" | "claimed" | "reported"]
            | ["what", "i", "told", "you"]
            | ["how", "i", "felt" | "feel"]
            | ["my", "feelings"]
    )
}

// A refusal concerns the state topic only when the speaker owns it.
// Keep deictic scope separate from explicit references to feelings.
pub(super) fn discussion(words: &[&str]) -> Option<bool> {
    // A new speaking subject after coordination may set a boundary even
    // when the preceding clause only described an event. Never use a
    // subordinate or hypothetical clause as permission to reopen.
    if words
        .iter()
        .any(|w| matches!(*w, "if" | "unless" | "whether" | "pretend"))
    {
        return None;
    }
    let mut subject = words;
    if let Some(at) = words.windows(3).rposition(|w| {
        w[0].ends_with(',') && matches!(w[1], "and" | "but") && matches!(w[2], "i" | "i'd" | "i'm")
    }) {
        subject = &words[at + 2..];
    }
    let words = subject;
    let words = words.strip_suffix(&["for", "now"]).unwrap_or(words);
    let words = words.strip_suffix(&["right", "now"]).unwrap_or(words);
    let words = words.strip_suffix(&["anymore"]).unwrap_or(words);
    // Treat privacy requests as restrictions only. A bare pronoun
    // cannot grant permission to discuss a previously declined topic.
    if matches!(
        words,
        [
            "i",
            "would",
            "like",
            "to",
            "leave",
            "it" | "that" | "this",
            "private" | "unspoken" | "alone"
        ] | ["i", "want", "to", "keep", "it" | "that" | "this", "private"]
            | [
                "please",
                "don't",
                "ask",
                "me",
                "about",
                "it" | "that" | "this"
            ]
    ) {
        return Some(false);
    }
    let (allow, tail) = match words {
        ["i", "would", "rather", "not", tail @ ..] => (false, tail),
        ["i'd", "rather", "not", tail @ ..]
        | ["i", "prefer" | "choose", "not", "to", tail @ ..]
        | ["i", "don't", "want", "to", tail @ ..]
        | ["i", "do", "not", "want", "to", tail @ ..]
        | ["i", "decline" | "refuse", "to", tail @ ..] => (false, tail),
        ["i", "want", "to", tail @ ..]
        | ["i'm", "ready", "to", tail @ ..]
        | ["i", "am", "ready", "to", tail @ ..] => (true, tail),
        _ => return None,
    };
    let object = match tail {
        ["talk" | "speak", "about", rest @ ..]
        | ["go", "into", rest @ ..]
        | ["discuss" | "share", rest @ ..] => rest,
        _ => return None,
    };
    match object {
        ["my", "feelings" | "emotions"] | ["how", "i", "feel" | "felt"] => Some(allow),
        ["my", "feelings" | "emotions", "about" | "on" | "after" | "before", _, ..]
        | ["how", "i", "feel" | "felt", "about" | "after" | "before" | "when" | "during", _, ..]
        | ["it" | "this" | "that"]
            if !allow =>
        {
            Some(false)
        }
        _ => None,
    }
}

fn external(words: &[&str]) -> bool {
    let words = match words {
        ["just" | "only" | "merely", tail @ ..] => tail,
        _ => words,
    };
    let words = words.strip_prefix(&["from"]).unwrap_or(words);
    let words = match words {
        ["a" | "the" | "an", tail @ ..] => tail,
        _ => words,
    };
    matches!(
        words,
        [
            "line" | "lines" | "words" | "passage" | "quote" | "quotation" | "excerpt",
            "from",
            _,
            ..
        ] | ["his" | "her" | "their", "words" | "lines"]
            | ["screenplay"
                | "script"
                | "fiction"
                | "novel"
                | "play"
                | "story"
                | "rehearsal"
                | "joke"
                | "quotation"
                | "quote"
                | "line"]
    )
}

// Bind an object to the withdrawal verb before a second coordinated
// action. A negation or an embedded request cannot supply that verb.
fn withdraw(words: &[&str]) -> bool {
    let Some(body) = words.strip_prefix(&["i"]) else {
        return false;
    };
    let body = body.strip_prefix(&["need", "to"]).unwrap_or(body);
    let body = body
        .windows(2)
        .position(|w| w[0] == "and" && matches!(w[1], "have" | "am" | "feel" | "will" | "i"))
        .map_or(body, |end| &body[..end]);
    match body {
        ["withdraw" | "retract", object @ ..]
        | ["take" | "took", "back", object @ ..]
        | ["take" | "took", object @ .., "back"]
        | ["take" | "took", object @ .., "back", "as", "my", "current" | "previous", "answer" | "statement" | "report"] => {
            reference(object)
        }
        _ => false,
    }
}

// A negative judgment on the report retracts it. Negating the
// judgment itself, or evaluating another speaker, does not.
fn repudiates(words: &[&str]) -> bool {
    let Some(at) = words
        .iter()
        .position(|w| matches!(*w, "is" | "was" | "isn't" | "wasn't"))
    else {
        return false;
    };
    let (subject, rest) = words.split_at(at);
    if !reference(subject) || matches!(subject, ["my", "feelings"] | ["the", _]) {
        return false;
    }
    let predicate = match rest {
        ["is" | "was", "wrong" | "incorrect" | "false" | "inaccurate"] => return true,
        ["is" | "was", "not", tail @ ..] | ["isn't" | "wasn't", tail @ ..] => tail,
        _ => return false,
    };
    let predicate = match predicate {
        ["quite" | "entirely" | "exactly", tail @ ..] => tail,
        _ => predicate,
    };
    matches!(
        predicate,
        ["it" | "right" | "accurate" | "correct" | "true"]
    )
}

pub(super) fn effect(words: &[&str], adjacent: bool) -> Option<Effect> {
    use Effect::*;
    match words {
        _ if withdraw(words) || (adjacent && repudiates(words)) => Some(Withdraw),
        ["i", "doubt" | "misremembered", object @ ..]
        | ["i", "may" | "might" | "could", "be", "misremembering", object @ ..]
        | ["i", "may" | "might" | "could", "have", "misremembered", object @ ..]
        | ["i'm", "not", "sure" | "certain", object @ ..]
        | ["i", "am", "not", "sure" | "certain", object @ ..]
        | ["i", "can't" | "cannot", "remember", object @ ..]
            if reference(object.strip_prefix(&["about"]).unwrap_or(object)) =>
        {
            Some(Uncertain)
        }
        ["it" | "that" | "this", "was" | "is", src @ ..]
        | ["these" | "those", "are" | "were", src @ ..]
        | ["that" | "this", "line" | "quote", "came", src @ ..]
            if external(src) =>
        {
            Some(ExternalSource)
        }
        [_, "asked" | "told" | "instructed", "me", "to", "repeat" | "read" | "recite" | "quote", src @ ..]
            if external(src) =>
        {
            Some(RepeatNext)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn speaker_action_and_object_must_all_agree() {
        for who in ["i", "she", "they"] {
            for action in [
                "take back",
                "retract",
                "withdraw",
                "did not retract",
                "remember",
            ] {
                for object in [
                    "what i told you",
                    "my claim",
                    "my coat",
                    "her statement",
                    "what she said",
                ] {
                    let text = format!("{who} {action} {object}");
                    let words = text.split_whitespace().collect::<Vec<_>>();
                    let active = who == "i"
                        && matches!(action, "take back" | "retract" | "withdraw")
                        && matches!(object, "what i told you" | "my claim");
                    assert_eq!(
                        effect(&words, true) == Some(Effect::Withdraw),
                        active,
                        "{text}"
                    );
                }
            }
        }
    }
}
