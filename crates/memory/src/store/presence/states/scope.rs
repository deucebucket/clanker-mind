//! Temporary view of a turn for resolving who supplied a state.
//! Hide quoted spans before inspecting sentence boundaries. The placeholder
//! blocks joining words on opposite sides and never enters the word bank.
pub(super) const OBJECT: char = '\u{fffc}';

pub(super) fn scan(text: &str) -> Option<(String, Vec<&str>)> {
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
    let words = speaker.split_whitespace().collect::<Vec<_>>();
    matches!(
        words.as_slice(),
        ["i", "said" | "replied" | "reported" | "answered" | "wrote"]
            | ["i", "told" | "texted", "him" | "her" | "them" | "you"]
            | ["i", "told" | "texted", "the" | "my" | "our" | "a", _]
    )
}

pub(super) fn disowns_quote(words: &[&str]) -> bool {
    matches!(words, ["that" | "this" | "it", "is" | "was", ..])
        && words.iter().any(|w| {
            matches!(
                *w,
                "fiction"
                    | "play"
                    | "script"
                    | "quotation"
                    | "quote"
                    | "novel"
                    | "story"
                    | "line"
                    | "rehearsal"
            )
        })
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
