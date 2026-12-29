//! Diagnostic only. Retain numeric word spans in this turn and the source
//! turn of an unfinished request. No phrase text or preference is stored.
use super::{action, disallowed, label, scope};

#[derive(Clone, Default)]
pub(super) struct Frame {
    pending: Option<u64>,
    pub(super) spans: Option<([usize; 4], u64)>,
}

fn noun(group: &[&str]) -> bool {
    !group.is_empty()
        && group.iter().all(|w| {
            label(w)
                && !matches!(
                    *w,
                    "if" | "in"
                        | "of"
                        | "for"
                        | "from"
                        | "with"
                        | "is"
                        | "was"
                        | "are"
                        | "can"
                        | "should"
                        | "will"
                        | "but"
                        | "then"
                        | "because"
                )
        })
}

fn article(words: &[&str]) -> usize {
    usize::from(matches!(words.first(), Some(&"the" | &"a" | &"an")))
}

fn advice(word: &str) -> bool {
    action(word) || matches!(word, "recommend" | "suggest")
}

/// The subject and verb distinguish requests directed at the listener,
/// advice about a speaker's action and a comparison between two options.
fn explicit(words: &[&str]) -> Option<(usize, usize)> {
    match words {
        ["would" | "do" | "could" | "will" | "can", "you", verb, ..]
            if advice(verb) || matches!(*verb, "try" | "visit" | "like") =>
        {
            Some((3, 0))
        }
        ["should", "i" | "we", verb, ..]
            if action(verb)
                || matches!(
                    *verb,
                    "get" | "make" | "watch" | "have" | "order" | "buy" | "use"
                ) =>
        {
            Some((3, 0))
        }
        ["would", .., "be" | "work", "better"] => Some((1, 2)),
        ["would", .., "be", "your", "pick" | "choice"] => Some((1, 3)),
        _ => None,
    }
}

fn prompt(words: &[&str]) -> bool {
    matches!(words,
        ["what" | "which", "would" | "could" | "do", "you", verb]
        | ["which", _, "would" | "could" | "do", "you", verb]
        if advice(verb))
}

impl Frame {
    pub(super) fn observe(&mut self, text: &str, turn: u64) {
        self.spans = None;
        let previous = self.pending.take();
        let Some((visible, _)) = scope::scan(text) else {
            return;
        };
        let lower = visible.to_lowercase();
        let Some(body) = lower.trim_end().strip_suffix('?') else {
            return;
        };
        let words = body.split_whitespace().collect::<Vec<_>>();
        if body.contains(scope::OBJECT) || disallowed(&words) {
            return;
        }
        if prompt(&words) {
            self.pending = Some(turn);
            return;
        }
        let mut start = 0;
        let mut current = words.as_slice();
        let mut source = previous;
        if let Some((prefix, pair)) = body.split_once([',', ':']) {
            let lead = prefix.split_whitespace().collect::<Vec<_>>();
            if !prompt(&lead) || pair.contains([',', ':']) {
                return;
            }
            start = lead.len();
            if !words
                .get(start - 1)
                .is_some_and(|w| w.ends_with([',', ':']))
            {
                return;
            }
            current = &words[start..];
            source = Some(turn);
        } else if let Some((prefix, suffix)) = explicit(&words) {
            start = prefix;
            current = &words[start..words.len() - suffix];
            source = Some(turn);
        } else if let Some((lead, _)) = body.split_once('?') {
            let lead = lead.split_whitespace().collect::<Vec<_>>();
            let adjective = match lead.as_slice() {
                ["are", "you", word] | [word, "about", "where" | "what" | "which"] => *word,
                _ => return,
            };
            if !matches!(
                adjective,
                "sure" | "certain" | "confident" | "undecided" | "unsure"
            ) {
                return;
            }
            start = lead.len();
            current = &words[start..];
        }
        let Some(source) = source else {
            return;
        };
        let Some(at) = current.iter().position(|w| *w == "or") else {
            return;
        };
        let (a, b) = (&current[..at], &current[at + 1..]);
        let left = article(a);
        let right = article(b);
        let (a, b) = (&a[left..], &b[right..]);
        if noun(a) && noun(b) && a != b {
            self.spans = Some((
                [
                    start + left,
                    start + at,
                    start + at + 1 + right,
                    start + current.len(),
                ],
                source,
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Frame;

    #[test]
    fn spans_preserve_modifiers_and_expire_with_the_request() {
        for (first, second) in [
            ("the narrow path", "a bridge"),
            ("a bridge", "the narrow path"),
            ("a blue vase", "a green vase"),
            ("the left front wheel", "the rear wheel"),
            ("an amber lantern", "a tessel"),
            ("the frel", "a vesk"),
        ] {
            for prompt in [
                "What do you suggest?",
                "Which would you pick?",
                "What could you recommend?",
            ] {
                for lead in ["", "Are you certain? ", "Confident about what? "] {
                    let mut frame = Frame::default();
                    frame.observe(prompt, 1);
                    let question = format!("{lead}{first} or {second}?");
                    frame.observe(&question, 2);
                    let ([i, j, k, l], source) = frame.spans.unwrap();
                    let words = question
                        .trim_end_matches('?')
                        .split_whitespace()
                        .collect::<Vec<_>>();
                    assert_eq!(source, 1);
                    assert_eq!(words[i..j].join(" "), first.split_once(' ').unwrap().1);
                    assert_eq!(words[k..l].join(" "), second.split_once(' ').unwrap().1);
                    frame.observe(&question, 3);
                    assert!(frame.spans.is_none());
                }
            }
        }
    }

    #[test]
    fn interrupted_reported_and_incomplete_options_do_not_bind() {
        for turn in [
            "The ship or the plane",
            "A train or a train?",
            "A dog or the cat or a rabbit?",
            "If possible, a car or the bus?",
            "She asked: the boat or the train?",
            "‘The boat or a plane?’",
            "Not a ship or a boat?",
            "A ship or the train for her?",
            "The ship is sinking or the train is late?",
            "A friend or a relative. Which one?",
            "Nora, a car or a bike?",
            "Take the bus or the train?",
            "The new topic is lunch.",
            "I picked a car.",
            "The ship or a boat? Never mind.",
        ] {
            let mut frame = Frame::default();
            frame.observe("Which would you prefer?", 1);
            frame.observe(turn, 2);
            assert_eq!(frame.spans, None, "{turn}");
            frame.observe("A river or the open sea?", 3);
            assert_eq!(frame.spans, None, "{turn}");
        }
    }
}

#[cfg(test)]
mod direct {
    use super::Frame;
    #[test]
    fn explicit_subject_overrides_old_request_without_losing_modifiers() {
        let mut frame = Frame::default();
        for verb in ["suggest", "recommend", "prefer", "select", "choose"] {
            for first in ["brown rice", "barley", "the last train"] {
                for second in ["the red lentils", "green tea", "an apple"] {
                    frame.observe("What would you recommend?", 1);
                    let text = format!("Would you {verb} {first} or {second}?");
                    frame.observe(&text, 2);
                    let ([i, j, k, l], turn) = frame.spans.unwrap();
                    let tokens: Vec<_> = text.trim_end_matches('?').split_whitespace().collect();
                    assert_eq!(turn, 2);
                    assert_eq!(tokens[i..j].join(" "), first.trim_start_matches("the "));
                    assert_eq!(
                        tokens[k..l].join(" "),
                        second.trim_start_matches("the ").trim_start_matches("an ")
                    );
                }
            }
        }
        for text in [
            "Would you fly or drive for my sister?",
            "Would he recommend tea or coffee?",
            "Would you prefer the boat or the boat?",
            "Would you prefer rice or soup or pasta?",
            "Would you recommend that I go or stay?",
            "Would you recommend tea or coffee, Sam?",
            "Would you not recommend soup or salad?",
            "Should they take a plane or a car?",
        ] {
            frame.observe(text, 1);
            assert_eq!(frame.spans, None, "{text}");
        }
    }
}
