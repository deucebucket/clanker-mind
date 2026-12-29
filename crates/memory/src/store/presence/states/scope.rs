//! Temporary view of a turn for resolving who supplied a state.
//! Hide quoted spans before inspecting sentence boundaries. The placeholder
//! blocks joining words on opposite sides and never enters the word bank.
pub(in crate::store::presence) const OBJECT: char = '\u{fffc}';

pub(in crate::store::presence) fn scan(text: &str) -> Option<(String, Vec<&str>)> {
    let mut quotes = Vec::new();
    let mut start = 0;
    if text.contains(OBJECT) {
        return None;
    }
    let mut visible = String::new();
    let mut stack = Vec::new();
    let mut chars = text.char_indices().peekable();
    let mut prev = ' ';
    let mut terminal = false;
    while let Some((at, c)) = chars.next() {
        let apostrophe = matches!(c, '\'' | '’')
            && prev.is_alphanumeric()
            && chars.peek().is_some_and(|(_, ch)| ch.is_alphanumeric());
        if !apostrophe && stack.last() == Some(&c) {
            stack.pop();
            if stack.is_empty() {
                quotes.push(&text[start..at]);
            }
            if stack.is_empty() && terminal {
                visible.push('.');
            }
        } else if !apostrophe && matches!(c, '”' | '’') {
            // A plural possessive can end in an apostrophe.
            if c != '’' || !prev.is_alphanumeric() {
                return None;
            }
            if stack.is_empty() {
                visible.push('\'');
            }
        } else if matches!(c, '"' | '“' | '‘' | '«') || (c == '\'' && !prev.is_alphanumeric())
        {
            if stack.is_empty() {
                start = at + c.len_utf8();
                visible.push(OBJECT);
            }
            terminal = false;
            stack.push(match c {
                '“' => '”',
                '‘' => '’',
                '«' => '»',
                _ => c,
            });
        } else if c == '»' {
            return None;
        } else if stack.is_empty() {
            visible.push(if c == '’' { '\'' } else { c });
        } else if !c.is_whitespace() {
            terminal = matches!(c, '.' | '?' | '!');
        }
        prev = c;
    }
    stack.is_empty().then_some((visible, quotes))
}

// A quoted first person can be the participant only if the outer
// speech act independently identifies that participant. Do not infer an
// owner from proximity or from the pronoun inside the quotation.
pub(super) fn self_attribution(sentence: &str) -> bool {
    let Some((left, right)) = sentence.split_once(OBJECT) else {
        return false;
    };
    let clean = |c: char| c.is_whitespace() || matches!(c, ',' | '.' | ':' | '!');
    let (left, right) = (left.trim_matches(clean), right.trim_matches(clean));
    let speaker = match (left, right) {
        ("", s) | (s, "") => s,
        _ => return false,
    };
    speech(speaker)
}

// Both a quoted span and a finite complement require an affirmative
// reporting verb and an overt first-person subject. A recipient may be
// attached to the verb but cannot be the source of the reported state.
fn speech(matrix: &str) -> bool {
    let terms = matrix.split_whitespace().collect::<Vec<_>>();
    let ["i", verb, args @ ..] = terms.as_slice() else {
        return false;
    };
    let recipient = |arg: &[&str]| match arg {
        ["the" | "my" | "our" | "a", name] | [name] => {
            name.chars().all(char::is_alphabetic)
                && !matches!(
                    *name,
                    "nobody"
                        | "nothing"
                        | "no"
                        | "not"
                        | "neither"
                        | "none"
                        | "never"
                        | "that"
                        | "only"
                        | "if"
                        | "whether"
                        | "why"
                        | "how"
                        | "what"
                        | "when"
                        | "where"
                        | "fiction"
                        | "lies"
                        | "story"
                        | "joke"
                        | "lie"
                        | "script"
                )
        }
        _ => false,
    };
    match *verb {
        "said" | "replied" | "reported" | "answered" | "wrote" | "explained" | "mentioned" => {
            args.is_empty() || args.strip_prefix(&["to"]).is_some_and(recipient)
        }
        "told" | "texted" | "informed" => recipient(args),
        _ => false,
    }
}

pub(super) fn complement(sentence: &str) -> &str {
    // An attribution following a dash can describe the statement to
    // its left. Never discard a suffix whose relation is unresolved.
    if let Some((left, right)) = sentence.split_once('—') {
        let tail = right.trim().trim_end_matches(['.', '!']);
        if tail
            .strip_prefix("that is what ")
            .or_else(|| tail.strip_prefix("that was what "))
            .is_some_and(speech)
        {
            return left.trim();
        }
    }
    for (at, _) in sentence.match_indices(" i ") {
        let matrix = sentence[..at].trim_end();
        let matrix = matrix.strip_suffix(" that").unwrap_or(matrix);
        if speech(matrix)
            || matches!(
                matrix,
                "i know" | "i knew" | "i am certain" | "i'm certain" | "i can tell you"
            )
        {
            return sentence[at + 1..].trim();
        }
    }
    sentence
}

// An omitted complementizer can still leave a second subject and
// finite verb. Only bind the state before that clause. Never treat the
// content of the clause as an asserted event.
fn finite_tail(terms: &[&str], kinds: &crate::tagger::Kinds) -> bool {
    use crate::tagger::{closed, Part};
    let tail = match terms {
        [actor, tail @ ..]
            if matches!(*actor, "i" | "we" | "you" | "he" | "she" | "they" | "it") =>
        {
            tail
        }
        [det, noun, tail @ ..]
            if closed(det) == Some(Part::Marker)
                && closed(noun).is_none()
                && noun.chars().all(char::is_alphabetic) =>
        {
            tail
        }
        _ => return false,
    };
    let Some((&verb, rest)) = tail.split_first() else {
        return false;
    };
    if !terms.iter().all(|w| w.chars().all(char::is_alphabetic))
        || rest
            .iter()
            .any(|w| matches!(closed(w), Some(Part::Asker | Part::Joiner | Part::Not)))
    {
        return false;
    }
    let action = |w: &str| {
        kinds
            .could_be(w)
            .first()
            .is_some_and(|&(k, n)| k == Part::Action && n >= 2)
    };
    let complete = |tail: &[&str]| {
        !matches!(
            tail.last().and_then(|w| closed(w)),
            Some(Part::Marker | Part::Link | Part::Helper)
        )
    };
    // These linking verbs still need a predicate, even if the tagger
    // has strong evidence that the verb itself is finite.
    if !complete(rest)
        || (rest.is_empty()
            && matches!(
                verb,
                "seem" | "seems" | "seemed" | "become" | "becomes" | "became"
            ))
    {
        return false;
    }
    if closed(verb) == Some(Part::Helper) {
        return rest.first().is_some_and(|w| action(w));
    }
    action(verb) || (verb.len() > 3 && verb.ends_with("ed") && !rest.is_empty())
}

// Extract a bare state only when the remaining words attach as a
// circumstance. Never use a conditional or a list to infer a single state.
// This does not license an answer to an event-specific question.
pub(super) fn predicate<'a>(
    body: &[&'a str],
    kinds: &crate::tagger::Kinds,
) -> Option<(bool, &'a str)> {
    use crate::tagger::{closed, Part};
    let (negative, rest) = match body {
        ["not", rest @ ..] => (true, rest),
        _ => (false, body),
    };
    let (&head, tail) = rest.split_first()?;
    if !head.chars().all(char::is_alphabetic) {
        return None;
    }
    if tail.is_empty()
        || matches!(
            tail,
            [
                "afterward"
                    | "afterwards"
                    | "later"
                    | "earlier"
                    | "today"
                    | "yesterday"
                    | "instead"
            ]
        )
    {
        return Some((negative, head));
    }
    if tail.iter().any(|w| {
        matches!(
            w.trim_matches(','),
            "if" | "unless"
                | "or"
                | "but"
                | "instead"
                | "pretending"
                | "joking"
                | "maybe"
                | "perhaps"
                | "would"
                | "might"
                | "not"
        )
    }) {
        return None;
    }
    let attached = match tail {
        ["when" | "while" | "once" | "because" | "that", _, _, ..] => true,
        [marker, _, ..] if closed(marker) == Some(Part::Link) => *marker != "like",
        [_, _, ..] => finite_tail(tail, kinds),
        _ => false,
    };
    attached.then_some((negative, head))
}

#[cfg(test)]
fn outside(text: &str) -> Option<String> {
    scan(text).map(|(v, _)| v)
}

pub(super) fn attributed(words: &[&str]) -> bool {
    let speech = words.iter().any(|w| {
        matches!(
            *w,
            "said"
                | "says"
                | "wrote"
                | "told"
                | "read"
                | "quoted"
                | "reported"
                | "texted"
                | "replied"
        )
    });
    let presentation = matches!(
        words,
        ["here" | "this" | "that", "is" | "was", ..] | ["here's" | "here’s" | "below", ..]
    );
    let source = words.iter().any(|w| {
        matches!(
            *w,
            "book"
                | "novel"
                | "poem"
                | "story"
                | "play"
                | "diary"
                | "letter"
                | "message"
                | "script"
                | "song"
                | "article"
                | "passage"
                | "fiction"
        )
    });
    let introduced = words.iter().any(|w| {
        matches!(
            *w,
            "following"
                | "next"
                | "excerpt"
                | "line"
                | "sentence"
                | "passage"
                | "quote"
                | "quotation"
                | "from"
        )
    });
    let invention = matches!(
        words,
        ["let", "us", ..]
            | [
                "let's" | "imagine" | "invent" | "write" | "tell" | "read",
                ..
            ]
    );
    // Source and discourse function must agree. Mentioning a novel or a
    // reporting verb alone does not put the speaker inside that narrative.
    (source && (invention || introduced || presentation))
        || (speech && (presentation || matches!(words, [.., "following" | "this"])))
}

pub(super) fn denies_experience(words: &[&str]) -> bool {
    let rest = match words {
        ["i", "never" | "didn't" | "don't", tail @ ..] | ["i", "did" | "do", "not", tail @ ..] => {
            tail
        }
        _ => return false,
    };
    matches!(
        rest,
        ["feel" | "felt", "that" | "this", "way"] | ["feel" | "felt", "like", "that" | "this"]
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn embedded_speech_does_not_splice_the_surrounding_words() {
        for (l, r) in [("“", "”"), ("\"", "\""), ("'", "'"), ("‘", "’"), ("«", "»")] {
            for inside in [
                "I felt sad.",
                "I’m calm. I was not angry!",
                "I'm sorry. Are you?",
                "",
            ] {
                let s = format!("Ana said {l}{inside}{r} I felt relieved.");
                let result = outside(&s).unwrap();
                assert_eq!(result.matches(OBJECT).count(), 1);
                assert_eq!(result.split_whitespace().filter(|w| *w == "I").count(), 1);
                assert!(result.ends_with(" I felt relieved."));
                assert!(outside(&format!("Ana said {l}{inside}")).is_none());
            }
        }
        assert_eq!(
            outside("I’m ‘not’ sad.").unwrap(),
            format!("I'm {OBJECT} sad.")
        );
        assert_eq!(
            outside("“He said ‘I’m not ready.’” I am happy.").unwrap(),
            format!("{OBJECT}. I am happy.")
        );
        assert!(outside("“I felt sad.'").is_none());
    }
}
