//! Statements and questions as the same shape.
//!
//! "My name is Robin" ties an owner, a thing and a value. "What is your
//! name?" is that shape with the value missing, so answering it is filling
//! the hole.

use std::collections::HashMap;

/// The thing that tells one person from another.
pub(crate) const NAME: &str = "name";

/// Whose thing it is, from where the one talking stands.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Owner {
    /// The one talking: "my".
    Speaker,
    /// The one talked to: "your".
    Listener,
}

/// An owner, a thing, and what it is said to be: one word each, so what is
/// kept is a tie between words and never a piece of a sentence.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Claim {
    /// Whose it is.
    pub owner: Owner,
    /// The thing: "name", "sister".
    pub thing: String,
    /// The word that ties them: "is", "are", "was", "were".
    pub verb: String,
    /// The word for what it is, as written.
    pub value: String,
}

/// What a question leaves open.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Ask {
    /// What someone's thing is: "what is your name?"
    Value(Owner, String),
    /// Who someone is: "who are you?"
    Who(Owner),
    /// How someone is: "how are you?"
    State(Owner),
}

/// How often each value has been met filling the name slot.
pub(crate) type Names = HashMap<String, u32>;

struct Word {
    low: String,
    raw: String,
    quoted_value: bool,
    /// Whether a new clause can start here.
    fresh: bool,
}

const LEADS: &[&str] = &[
    "hey", "hi", "hello", "yo", "oh", "well", "okay", "ok", "yeah", "yes", "there", "so", "and",
    "but", "no", "actually", "sorry", "btw", "also",
];
const BEING: &[&str] = &["is", "are", "was", "were"];
const INCOMPLETE: &[&str] = &["a", "an", "the", "this", "that", "these", "those"];
const STOPS: &[&str] = &[
    "and", "but", "or", "because", "so", "if", "what", "who", "how", "why", "when", "where", "not",
    "never", "do", "does", "did", "can", "is", "are", "was", "were", "am", "i", "you", "in", "on",
    "at", "of", "to", "for", "from", "with", "by", "that", "than",
];
const EXPANDED: &[(&str, &[&str])] = &[
    ("i'm", &["I", "am"]),
    ("im", &["I", "am"]),
    ("you're", &["you", "are"]),
    ("youre", &["you", "are"]),
    ("what's", &["what", "is"]),
    ("whats", &["what", "is"]),
    ("who's", &["who", "is"]),
    ("where's", &["where", "is"]),
    ("name's", &["name", "is"]),
];

fn words(sentence: &str) -> Vec<Word> {
    let mut out: Vec<Word> = Vec::new();
    let mut fresh = true;
    for chunk in sentence.split_whitespace() {
        let chunk = chunk.replace('\u{2019}', "'");
        let ending = chunk.trim_end_matches(|c: char| ".,?!;:".contains(c));
        let apostrophe_only = ending.ends_with('\'') && ending[..ending.len() - 1].ends_with('s');
        let mut raw = chunk
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_owned();
        if apostrophe_only {
            raw.push('\'');
        }
        let low = raw.to_lowercase();
        if !low.is_empty() {
            match EXPANDED.iter().find(|(short, _)| *short == low) {
                Some((_, long)) => {
                    for (n, w) in long.iter().enumerate() {
                        out.push(Word {
                            low: w.to_lowercase(),
                            raw: (*w).to_owned(),
                            quoted_value: false,
                            fresh: fresh && n == 0,
                        });
                    }
                    fresh = false;
                }
                None => {
                    let lead = fresh && LEADS.contains(&low.as_str());
                    let quoted_value = chunk.starts_with('"') && ending.ends_with('"');
                    out.push(Word {
                        low,
                        raw,
                        fresh,
                        quoted_value,
                    });
                    fresh = lead;
                }
            }
        }
        fresh |= chunk.ends_with([',', ';', ':', '-']);
    }
    out
}

/// The sentences of a remark, each with whether it closes as a question.
fn split(text: &str) -> impl Iterator<Item = (Vec<Word>, bool)> + '_ {
    text.split_inclusive(['.', '!', '?', '\n'])
        .map(|s| (words(s), s.trim_end().ends_with('?')))
        .filter(|(w, _)| !w.is_empty())
}

fn owner(word: &str) -> Option<Owner> {
    match word {
        "my" => Some(Owner::Speaker),
        "your" => Some(Owner::Listener),
        _ => None,
    }
}

/// Quoted speech is evidence about wording. Keep it out of direct facts,
/// including the one-word value used by the voice. Separate adjacent
/// clauses so removing a quote cannot join an owner to a different value.
fn unquoted(text: &str) -> std::borrow::Cow<'_, str> {
    if !text.contains(['"', '“', '‘', '\'', '`']) {
        return text.into();
    }
    let mut result = String::with_capacity(text.len());
    let mut closing = None;
    let mut inside = String::new();
    let mut previous = ' ';
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if let Some(end) = closing {
            if c == end
                && (!matches!(c, '\'' | '’')
                    || !chars.peek().is_some_and(|next| next.is_alphanumeric()))
            {
                // A single quoted token after a copula can be the value
                // itself. Never splice a quoted clause into the sentence.
                let value = inside.trim_end_matches(['.', '!', '?']);
                if !value.is_empty()
                    && value.chars().all(char::is_alphanumeric)
                    && result
                        .split_whitespace()
                        .next_back()
                        .is_some_and(|w| BEING.contains(&w.to_ascii_lowercase().as_str()))
                {
                    result.push('"');
                    result.push_str(value);
                    result.push('"');
                    result.push_str(&inside[value.len()..]);
                } else {
                    result.push('.');
                }
                inside.clear();
                closing = None;
            } else {
                inside.push(c);
            }
        } else {
            closing = match c {
                '“' => Some('”'),
                '‘' => Some('’'),
                '"' | '`' => Some(c),
                '\'' if !previous.is_alphanumeric() => Some(c),
                _ => None,
            };
            if closing.is_none() {
                result.push(c);
            }
        }
        previous = c;
    }
    result.into()
}

fn reported(words: &[Word]) -> bool {
    words.iter().any(|w| {
        matches!(
            w.low.as_str(),
            "said"
                | "says"
                | "wrote"
                | "asked"
                | "suppose"
                | "imagine"
                | "pretend"
                | "hypothetically"
        )
    }) || words.windows(2).any(|pair| {
        matches!(
            (pair[0].low.as_str(), pair[1].low.as_str()),
            ("for", "example" | "instance") | ("as", "if")
        )
    })
}

/// Everything a remark states about the one talking or the one talked to.
pub(crate) fn claims(text: &str, names: &Names) -> Vec<Claim> {
    let mut out = Vec::new();
    for (words, question) in split(&unquoted(text)) {
        if question {
            continue;
        }
        for at in 0..words.len() {
            if !words[at].fresh {
                continue;
            }
            let rest = &words[at + 1..];
            let found = if let Some(owner) = owner(&words[at].low) {
                owned(owner, rest)
            } else {
                match (words[at].low.as_str(), rest.first().map(|w| &*w.low)) {
                    ("i", Some("am")) => called(Owner::Speaker, &rest[1..], names),
                    ("you", Some("are")) => called(Owner::Listener, &rest[1..], names),
                    _ => None,
                }
            };
            if found.is_some() && !reported(&words[..at]) {
                out.extend(found);
            }
        }
    }
    out
}

fn owned(owner: Owner, rest: &[Word]) -> Option<Claim> {
    let k = rest.iter().position(|w| BEING.contains(&w.low.as_str()))?;
    if let Some((relation, apostrophe_only)) = possessive(&rest[0].low) {
        if k != 2 || possessive(&rest[1].low).is_some() {
            return None;
        }
        let attribute = &rest[1].low;
        if STOPS.contains(&attribute.as_str()) || INCOMPLETE.contains(&attribute.as_str()) {
            return None;
        }
        let value = value_after(&rest[k + 1..], attribute == NAME)?;
        return Some(Claim {
            owner,
            thing: nested_key(relation, apostrophe_only, attribute),
            verb: rest[k].low.clone(),
            value,
        });
    }
    if k == 0 || k > 3 || rest[..k].iter().any(|w| STOPS.contains(&w.low.as_str())) {
        return None;
    }
    let thing = rest[k - 1].low.clone();
    let value = value_after(&rest[k + 1..], thing == NAME)?;
    Some(Claim {
        owner,
        verb: rest[k].low.clone(),
        value,
        thing,
    })
}

/// A compact key for one attribute of a related person or thing. The
/// delimiter keeps this namespace apart from earlier one-word fact keys.
fn nested_key(relation: &str, apostrophe_only: bool, attribute: &str) -> String {
    if apostrophe_only {
        format!("@{relation}'/{attribute}")
    } else {
        format!("@{relation}/{attribute}")
    }
}

/// Name slots preserve the supplied value even when the same spelling
/// usually follows an article as a common noun.
pub(crate) fn is_name_slot(key: &str) -> bool {
    key == NAME
        || key
            .strip_prefix('@')
            .and_then(|nested| nested.split_once('/'))
            .is_some_and(|(_, attribute)| attribute == NAME)
}

/// Read either form of a possessive ending, after curly apostrophes have
/// been normalized by `words`.
fn possessive(word: &str) -> Option<(&str, bool)> {
    if let Some(relation) = word.strip_suffix("'s") {
        (!relation.is_empty()).then_some((relation, false))
    } else if let Some(relation) = word.strip_suffix("'") {
        (!relation.is_empty()).then_some((relation, true))
    } else {
        None
    }
}

fn value_after(words: &[Word], name: bool) -> Option<String> {
    let value: Vec<&Word> = words
        .iter()
        .take_while(|w| !w.fresh && !STOPS.contains(&w.low.as_str()))
        .collect();
    // Keep one value word. Names use the first word, other attributes the head at the end.
    let head = if name { value.first() } else { value.last() }?;
    if INCOMPLETE.contains(&head.low.as_str())
        || (name
            && !head.quoted_value
            && matches!(
                head.low.as_str(),
                "private" | "confidential" | "secret" | "unknown" | "withheld"
            ))
    {
        None
    } else {
        Some(head.raw.clone())
    }
}

/// "I'm Robin": one word alone, written as a name or already met as one.
fn called(owner: Owner, rest: &[Word], names: &Names) -> Option<Claim> {
    let word = rest.first()?;
    if rest.get(1).is_some_and(|w| !w.fresh)
        || STOPS.contains(&word.low.as_str())
        || INCOMPLETE.contains(&word.low.as_str())
    {
        return None;
    }
    let capital = word.raw.chars().next().is_some_and(char::is_uppercase)
        && word.raw.chars().any(char::is_lowercase);
    if !capital && names.get(&word.low).is_none_or(|&n| n < 2) {
        return None;
    }
    Some(Claim {
        owner,
        thing: NAME.to_owned(),
        verb: "is".to_owned(),
        value: word.raw.clone(),
    })
}

/// A quoted example and a request to withhold information can span sentence
/// boundaries. Decline direct recall for the turn when scope is uncertain.
/// This gate does not control the associative draft generator.
pub(crate) fn withheld(text: &str) -> bool {
    let mut previous = ' ';
    for c in text.chars() {
        if matches!(c, '"' | '“' | '”' | '‘' | '`')
            || (matches!(c, '\'' | '’') && !previous.is_alphanumeric())
        {
            return true;
        }
        previous = c;
    }
    split(text).any(|(words, _)| {
        let low: Vec<_> = words.iter().map(|w| w.low.as_str()).collect();
        let starts = low.strip_prefix(&["please"]).unwrap_or(&low);
        let instruction = matches!(
            starts,
            [
                "imagine"
                    | "pretend"
                    | "suppose"
                    | "hypothetically"
                    | "disregard"
                    | "ignore"
                    | "withhold"
                    | "quote",
                ..
            ] | ["never", "mind", ..]
                | ["for", "example", ..]
                | ["hold", "off", ..]
        );
        let privacy = low
            .iter()
            .any(|w| matches!(*w, "keep" | "stay" | "remain" | "leave"))
            && low
                .iter()
                .any(|w| matches!(*w, "private" | "secret" | "confidential" | "yourself"));
        instruction
            || privacy
            || low.windows(2).any(|pair| {
                matches!(
                    pair,
                    ["no", "need" | "reply" | "answer"]
                        | [
                            "avoid" | "without",
                            "saying" | "answering" | "sharing" | "telling" | "mentioning"
                        ]
                        | [
                            "not" | "never" | "don't" | "dont" | "shouldn't" | "cannot",
                            "answer"
                                | "respond"
                                | "tell"
                                | "say"
                                | "share"
                                | "reveal"
                                | "repeat"
                                | "ask"
                                | "asking"
                                | "disclose"
                                | "mention"
                                | "give"
                                | "print"
                                | "show"
                                | "want"
                                | "need"
                        ]
                )
            })
    })
}

/// What a remark asks for about the two people talking.
pub(crate) fn ask(text: &str) -> Option<Ask> {
    if withheld(text) {
        return None;
    }
    question(text)
}

pub(crate) fn question(text: &str) -> Option<Ask> {
    let normalized = text.replace(['—', '–', ',', ':', ';'], " , ");
    split(&normalized)
        .filter_map(|(w, mark)| {
            let start = w
                .iter()
                .position(|word| !LEADS.contains(&word.low.as_str()))?;
            let w = &w[start..];
            let end = w.iter().rposition(|word| word.low != "please")?;
            let w = &w[..=end];
            if let Some(direct) = ask_one(w, mark) {
                return Some(direct);
            }
            let at = w
                .iter()
                .enumerate()
                .skip(1)
                .find(|(_, word)| {
                    word.fresh
                        && matches!(
                            word.low.as_str(),
                            "what" | "who" | "where" | "do" | "can" | "could" | "tell" | "remind"
                        )
                })?
                .0;
            let prefix = &w[..at];
            let lead: Vec<_> = prefix.iter().map(|w| w.low.as_str()).collect();
            let adjunct = matches!(
                lead.as_slice(),
                [
                    "before"
                        | "after"
                        | "now"
                        | "while"
                        | "since"
                        | "when"
                        | "at"
                        | "by"
                        | "about"
                        | "on"
                        | "speaking"
                        | "back",
                    ..
                ] | ["i", "forgot" | "wanted" | "have", ..]
                    | ["i", "am", "trying" | "curious" | "asking", ..]
                    | ["quick" | "one", .., "question" | "thing" | "check"]
                    | ["first" | "next" | "anyway" | "finally" | "then" | "again"]
            );
            if !adjunct
                || lead.iter().any(|w| {
                    matches!(
                        *w,
                        "if" | "unless"
                            | "asked"
                            | "said"
                            | "says"
                            | "asks"
                            | "wrote"
                            | "wonders"
                            | "not"
                            | "never"
                            | "don't"
                            | "dont"
                    )
                })
            {
                return None;
            }
            ask_one(&w[at..], mark)
        })
        .last()
}

/// Reduce an explicit request to its object. Keep the entire complement so
/// that a comparison, condition or different actor cannot silently disappear.
fn requested<'a>(low: &'a [&'a str], mark: bool) -> Option<&'a [&'a str]> {
    let low = low.strip_prefix(&["please"]).unwrap_or(low);
    let low = match low {
        ["do" | "can" | "could" | "would" | "will", "you", rest @ ..] => {
            let rest = rest.strip_prefix(&["please"]).unwrap_or(rest);
            match rest {
                ["mind", "telling", "me", object @ ..] => return Some(object),
                ["still", rest @ ..] | ["happen", "to", rest @ ..] => rest,
                _ => rest,
            }
        }
        ["can" | "could", "i", "ask", "you", object @ ..] => return Some(object),
        _ => low,
    };
    match low {
        ["tell" | "remind", "me", rest @ ..] => Some(rest.strip_prefix(&["of"]).unwrap_or(rest)),
        ["let", "me", "know", rest @ ..]
        | ["help", "me", "remember", rest @ ..]
        | ["recall", "for", "me", rest @ ..]
        | ["say", rest @ ..] => Some(rest),
        ["know" | "remember" | "recall", rest @ ..] if mark => Some(rest),
        _ => None,
    }
}

/// Normalize possessives, of-phrases and naming predicates to existing
/// owner/relation/attribute keys. No values come from this grammar.
fn relative(low: &[&str], mark: bool) -> Option<Ask> {
    let request = requested(low, mark);
    let object = request.unwrap_or(low);
    let object = object.strip_prefix(&["please"]).unwrap_or(object);
    let object = object.strip_suffix(&["for", "me"]).unwrap_or(object);
    let (person, relation, attribute) = match object {
        ["what", "is", "the", attr, "of", p, r] => (p, r, *attr),
        ["what", "is", p, r, "called" | "named"]
        | ["what", "do", "i", "call", p, r]
        | ["what", "name", "did", "i", "give", "to", p, r]
        | ["what", "name", "did", "i", "give", p, r] => (p, r, NAME),
        _ if request.is_none() => return None,
        ["the", attr, "of", p, r] | ["what", "the", attr, "of", p, r, "is"] => (p, r, *attr),
        ["what", p, r, "is", "called" | "named"]
        | ["what", "i" | "we", "call" | "named", p, r]
        | ["the" | "what", "name", "i", "gave", p, r] => (p, r, NAME),
        [p, possess, attr] | ["what", p, possess, attr, "is"] => {
            let (r, plural) = possessive(possess)?;
            return slot(p, r, plural, attr);
        }
        _ => return None,
    };
    if possessive(relation).is_some() {
        return None;
    }
    slot(person, relation, false, attribute)
}

fn slot(person: &str, relation: &str, plural: bool, attribute: &str) -> Option<Ask> {
    if [relation, attribute]
        .iter()
        .any(|w| STOPS.contains(w) || INCOMPLETE.contains(w) || possessive(w).is_some())
    {
        return None;
    }
    Some(Ask::Value(
        owner(person)?,
        nested_key(relation, plural, attribute),
    ))
}

fn ask_one(words: &[Word], mark: bool) -> Option<Ask> {
    let from = words
        .iter()
        .position(|w| !LEADS.contains(&w.low.as_str()))?;
    let words = &words[from..];
    let low: Vec<&str> = words.iter().map(|w| &*w.low).collect();
    if let Some(found) = relative(&low, mark) {
        return Some(found);
    }
    let who = |w: &str| match w {
        "i" => Some(Owner::Speaker),
        "you" => Some(Owner::Listener),
        _ => None,
    };
    if let ["who" | "how", "am" | "are" | "have", person, tail @ ..] = low.as_slice() {
        if let Some(owner) = who(person) {
            if low[0] == "who" && tail.is_empty() {
                return Some(Ask::Who(owner));
            }
            let plain = |w: &&str| {
                matches!(
                    *w,
                    "doing" | "feeling" | "been" | "today" | "tonight" | "now"
                )
            };
            if low[0] == "how" && tail.iter().all(plain) {
                return Some(Ask::State(owner));
            }
        }
    }
    let at = low.iter().position(|w| owner(w).is_some())?;
    let thing = &words[at + 1..];
    let open = match low[..at] {
        ["what" | "who" | "where", "is" | "are" | "was" | "were"] => true,
        ["do" | "can" | "could" | "would", "you", "know" | "remember" | "recall"]
        | ["do" | "can", "you", "still", "know" | "remember" | "recall"]
        | ["remember" | "recall"] => mark,
        ["tell" | "remind", "me"] | ["can" | "could" | "would", "you", "tell" | "remind", "me"] => {
            true
        }
        _ => false,
    };
    let nested = open
        && thing.len() == 2
        && possessive(&thing[0].low).is_some()
        && possessive(&thing[1].low).is_none();
    if nested {
        let (relation, plural) = possessive(&thing[0].low)?;
        return slot(low[at], relation, plural, &thing[1].low);
    }
    let plain = !thing.is_empty()
        && thing.len() <= 3
        && !thing
            .iter()
            .any(|w| STOPS.contains(&w.low.as_str()) || possessive(&w.low).is_some());
    let head = thing.last().filter(|_| open && plain)?;
    Some(Ask::Value(owner(low[at])?, head.low.clone()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(text: &str) -> Option<(Owner, String, String)> {
        let names = Names::from([("robin".to_owned(), 5)]);
        claims(text, &names)
            .into_iter()
            .next()
            .map(|c| (c.owner, c.thing, c.value))
    }

    #[test]
    fn statements_tie_an_owner_a_thing_and_a_value() {
        use Owner::{Listener, Speaker};
        for (text, owner, thing, value) in [
            ("My name is Robin.", Speaker, "name", "Robin"),
            ("hey, my name's robin", Speaker, "name", "robin"),
            ("Hi there! I'm Ashley.", Speaker, "name", "Ashley"),
            ("i'm robin", Speaker, "name", "robin"),
            ("Your name is Clanker", Listener, "name", "Clanker"),
            ("my sister is a nurse", Speaker, "sister", "nurse"),
            ("My name is Robin Lee.", Speaker, "name", "Robin"),
            (
                "my brother is a very good cook in Ohio",
                Speaker,
                "brother",
                "cook",
            ),
            (
                "My favorite color is blue, I think",
                Speaker,
                "color",
                "blue",
            ),
        ] {
            assert_eq!(
                one(text),
                Some((owner, thing.into(), value.into())),
                "{text}"
            );
        }
        for text in [
            "What? That can't be your name.",
            "What is your name?",
            "i am tired",
            "I'm a student.",
            "my name is not robin",
            "so, you really are slow",
        ] {
            assert_eq!(one(text), None, "{text}");
        }
    }

    #[test]
    fn questions_leave_one_place_open() {
        use Owner::{Listener, Speaker};
        for (text, want) in [
            (
                "What is your name?",
                Some(Ask::Value(Listener, "name".into())),
            ),
            ("whats my name", Some(Ask::Value(Speaker, "name".into()))),
            (
                "do you remember my name?",
                Some(Ask::Value(Speaker, "name".into())),
            ),
            ("Hi, who are you?", Some(Ask::Who(Listener))),
            ("who am i", Some(Ask::Who(Speaker))),
            ("Hi, how are you?", Some(Ask::State(Listener))),
            ("how are you doing today?", Some(Ask::State(Listener))),
            ("What do you think of my hat?", None),
            ("how are you going to fix it?", None),
            ("My name is Robin.", None),
        ] {
            assert_eq!(ask(text), want, "{text}");
        }
    }

    #[test]
    fn nested_possessives_keep_relationship_attributes_and_state_separate() {
        let names = Names::default();
        let found = claims(
            "My name is Robin. My mother's name is Mary. My mother was sick.",
            &names,
        );
        assert_eq!(found.len(), 3);
        assert_eq!(found[0].thing, "name");
        assert_eq!(found[0].value, "Robin");
        assert_eq!(found[1].thing, "@mother/name");
        assert_eq!(found[1].value, "Mary");
        assert_eq!(found[2].thing, "mother");
        assert_eq!(found[2].verb, "was");
        assert_eq!(found[2].value, "sick");

        assert_eq!(
            claims("My mother's name is Mary.", &names)[0].thing,
            claims("My mother’s name is Mary.", &names)[0].thing
        );
        assert_eq!(
            ask("What is my mother’s name?"),
            Some(Ask::Value(Owner::Speaker, "@mother/name".into()))
        );
        assert_eq!(
            ask("What is my neighbor's hobby?"),
            Some(Ask::Value(Owner::Speaker, "@neighbor/hobby".into()))
        );
        assert_eq!(
            ask("What is my parents' address?"),
            Some(Ask::Value(Owner::Speaker, "@parents'/address".into()))
        );
        for text in [
            "My mother's friend's name is Mary.",
            "What is my mother's friend's name?",
            "My mother's name is the.",
            "My mother's name is not Mary.",
        ] {
            assert!(claims(text, &names).is_empty(), "{text}");
        }
    }
}
