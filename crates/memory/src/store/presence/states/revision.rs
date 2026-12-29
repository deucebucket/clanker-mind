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

// A separate speech act can decline discussion without making a claim
// about the underlying feeling. Only a specific subject can reopen it.
pub(super) fn discussion(words: &[&str], question: bool) -> Option<bool> {
    discussion_target(words, question, topic)
}

pub(super) fn discussion_target<T>(
    words: &[&str],
    question: bool,
    topic: impl Fn(&[&str], bool) -> Option<T>,
) -> Option<T> {
    if words
        .iter()
        .any(|w| matches!(*w, "if" | "unless" | "whether" | "pretend"))
    {
        return None;
    }
    let words = words
        .windows(3)
        .rposition(|w| {
            w[0].ends_with(',')
                && matches!(w[1], "and" | "but")
                && matches!(w[2], "i" | "i'd" | "i'm")
        })
        .map_or(words, |at| &words[at + 2..]);
    let words = words.strip_prefix(&["please"]).unwrap_or(words);
    let mut terms = words.to_vec();
    if matches!(terms.last(), Some(&"okay" | &"please" | &"thanks"))
        && terms.iter().rev().nth(1).is_some_and(|w| w.ends_with(','))
    {
        terms.pop();
        let last = terms.last_mut()?;
        *last = last.trim_end_matches(',');
    }
    let words = terms.as_slice();
    let words = match words {
        [body @ .., "for" | "right", "now"] | [body @ .., "anymore" | "today" | "now"] => body,
        _ => words,
    };
    let (allow, tail) = match words {
        ["can" | "could" | "may", "we", "not", tail @ ..] => (false, tail),
        ["can" | "could" | "may", "we", "leave", object @ ..] => {
            let at = object.windows(2).position(|w| w == ["out", "of"])?;
            return topic(&object[..at], false);
        }
        ["don't", "ask", tail @ ..]
        | ["do", "not", "ask", tail @ ..]
        | ["stop", "asking", tail @ ..] => {
            let tail = tail.strip_prefix(&["me"]).unwrap_or(tail);
            return topic(tail.strip_prefix(&["about"]).unwrap_or(tail), false);
        }
        ["i", "prefer" | "want", "to", "keep", object @ .., "private"]
        | ["i", "would", "like", "to", "keep", object @ .., "private"]
        | ["i", "would", "like", "to", "leave", object @ .., "private" | "unspoken" | "alone"] => {
            return topic(object, false)
        }
        ["i", "would", "rather", "not" | "skip", tail @ ..]
        | ["i'd", "rather", "not" | "skip", tail @ ..]
        | ["i", "prefer" | "choose", "not", "to", tail @ ..]
        | ["i", "don't", "want", "to", tail @ ..]
        | ["i", "do", "not", "want", "to", tail @ ..]
        | ["i", "decline" | "refuse", "to", tail @ ..]
        | ["i'm", "not", "ready", "to", tail @ ..]
        | ["i", "am", "not", "ready", "to", tail @ ..]
        | ["i", "don't", "feel", "like", tail @ ..]
        | ["i", "won't", tail @ ..] => (false, tail),
        ["i", "want", "to", tail @ ..]
        | ["i", "do", "want", "to", tail @ ..]
        | ["i'm", "ready", "to", tail @ ..]
        | ["i", "am", "ready", "to", tail @ ..]
            if !question =>
        {
            (true, tail)
        }
        _ => return None,
    };
    let object = match tail {
        ["talk" | "speak" | "talking" | "speaking", "about", rest @ ..]
        | ["go" | "get", "into", rest @ ..]
        | ["tell", "you", rest @ ..]
        | ["discuss" | "share" | "discussing" | "sharing" | "unpack" | "say" | "describe"
        | "explain" | "revisit", rest @ ..] => rest,
        _ => return None,
    };
    topic(object, allow)
}

fn topic(object: &[&str], allow: bool) -> Option<bool> {
    let tail = match object {
        ["my", "emotions" | "feelings" | "mood", tail @ ..]
        | ["how", "i", "feel" | "felt", tail @ ..]
        | ["how" | "what", "i'm", "feeling", tail @ ..]
        | ["how", "it", "made", "me", "feel", tail @ ..] => tail,
        ["it" | "this" | "that"] if !allow => return Some(false),
        _ => return None,
    };
    match tail {
        [] => Some(allow),
        ["about" | "on" | "after" | "before" | "while" | "when" | "during", _, ..] if !allow => {
            Some(false)
        }
        _ => None,
    }
}

// Restrict the current reply when the speaker declines an explanation.
// An event may concern a feeling without being evidence of a particular
// feeling. These acts do not change later report access on their own.
pub(super) fn declines_disclosure(words: &[&str]) -> bool {
    let words = words.strip_prefix(&["please"]).unwrap_or(words);
    if words
        .iter()
        .any(|w| matches!(*w, "unless" | "if" | "whether"))
    {
        return false;
    }
    let words = match words {
        [_, "i" | "i'm" | "i'd", ..] if words[0].ends_with(',') => &words[1..],
        _ => words,
    };
    let body = words
        .windows(3)
        .rposition(|w| {
            w[0].ends_with(',')
                && matches!(w[1], "and" | "but")
                && matches!(w[2], "i" | "i'd" | "i'm")
        })
        .map_or(words, |at| &words[at + 2..]);
    let target = match body {
        ["do", "not", "ask", rest @ ..]
        | ["don't", "ask", rest @ ..]
        | ["stop", "asking", rest @ ..] => {
            if rest.is_empty() {
                return true;
            }
            rest
        }
        ["leave", rest @ .., "alone"] => rest,
        ["i" | "i'm" | "i'd", rest @ ..] => {
            let Some(at) = rest.iter().position(|word| {
                matches!(
                    *word,
                    "tell"
                        | "discuss"
                        | "discussing"
                        | "explain"
                        | "explaining"
                        | "share"
                        | "say"
                        | "revisit"
                        | "talk"
                        | "talking"
                        | "describe"
                        | "mention"
                )
            }) else {
                return false;
            };
            let predicate = &rest[..at];
            if !predicate.iter().any(|word| {
                matches!(
                    *word,
                    "not" | "don't" | "won't" | "can't" | "cannot" | "decline" | "refuse"
                )
            }) || !predicate.iter().all(|word| {
                matches!(
                    *word,
                    "do" | "not"
                        | "don't"
                        | "won't"
                        | "cannot"
                        | "can't"
                        | "want"
                        | "to"
                        | "ready"
                        | "rather"
                        | "would"
                        | "am"
                        | "going"
                        | "prefer"
                        | "decline"
                        | "refuse"
                )
            }) {
                return false;
            }
            &rest[at + 1..]
        }
        _ => return false,
    };
    // Interrogative complements identify the information being withheld.
    // Plain objects about other people or unrelated tasks do not suffice.
    let target = target.strip_prefix(&["me"]).unwrap_or(target);
    let target = target.strip_prefix(&["about"]).unwrap_or(target);
    matches!(
        target,
        ["what" | "why" | "how" | "when" | "where" | "who", _, ..]
    ) || target
        .windows(2)
        .any(|w| matches!(w, ["my", "feelings" | "mood" | "reaction" | "emotions"]))
        || target
            .windows(2)
            .any(|w| matches!(w, ["or" | "and", "why" | "how" | "what"]))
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
        .position(|w| {
            w[0] == "and"
                && matches!(
                    w[1],
                    "have" | "am" | "feel" | "will" | "i" | "cannot" | "can't" | "do"
                )
        })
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

// Resolve a rejection against the exact predicate of the immediately
// preceding self-report. A rejected description licenses no substitute.
pub(super) fn rejects_predicate(
    words: &[&str],
    predicate: &str,
    past: bool,
    negated: bool,
) -> bool {
    if words.iter().any(|w| {
        matches!(
            *w,
            "if" | "whether" | "unless" | "pretend" | "might" | "maybe"
        )
    }) {
        return false;
    }
    if let Some((head, rest)) = words.split_first() {
        if *head == predicate && !negated {
            let mut judgment = vec!["that"];
            judgment.extend_from_slice(rest);
            if repudiates(&judgment) {
                return true;
            }
            if let ["is" | "was", "the", "wrong", "word" | "description" | "term", tail @ ..] = rest
            {
                return matches!(
                    tail,
                    [] | ["for", "it" | "that" | "this"] | ["for", "that" | "this", _]
                );
            }
        }
    }
    let words = words.strip_suffix(&["after", "all"]).unwrap_or(words);
    if !negated
        && matches!(words,
        ["i","wasn't",head] | ["i","was","not",head] if past && *head==predicate)
    {
        return true;
    }
    // The object must refer to the prior account. An intention to edit
    // a schedule, a quote or a third person's words carries no evidence.
    let Some(verb) = words.strip_prefix(&["i"]) else {
        return false;
    };
    let verb = match verb {
        ["need" | "want" | "have", "to", tail @ ..] | ["should" | "must", tail @ ..] => tail,
        tail => tail,
    };
    match verb {
        ["correct" | "revise" | "amend", object @ ..] => {
            reference(object) || matches!(object, ["my", "wording" | "description" | "account"])
        }
        ["said" | "explained" | "described", object @ .., "incorrectly" | "poorly" | "inaccurately"] => {
            reference(object)
        }
        _ => false,
    }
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
