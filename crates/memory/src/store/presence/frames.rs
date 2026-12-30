//! Shadow analysis only. One scoped proposition per clause, with no write path.
//! The grammar supplies slots. The frozen voice must license the predicate.
use super::{
    states::scope::{scan, OBJECT},
    MemoryStore,
};

#[derive(Debug, Clone, PartialEq, Eq)]
/// A candidate interpretation, with ? for an unresolved participant.
pub struct AffectFrame {
    /// Attributed speaker, possibly the visitor.
    pub source: String,
    /// Explicit addressee of the report.
    pub recipient: Option<String>,
    /// Mention bearing the state.
    pub experiencer: String,
    /// Word licensed by learned linking contexts.
    pub predicate: String,
    /// Whether the state is explicitly negated.
    pub negated: bool,
    /// Whether the local verb has past tense.
    pub past: bool,
    /// Explicit cause, when supplied.
    pub stimulus: Option<String>,
    /// Directed argument, distinct from cause.
    pub target: Option<String>,
    /// Whether the inner clause used a quotation.
    pub quoted: bool,
}

// These are lexical mentions, never confirmations of a person's identity.
// Preserve unresolved deictics separately from an absent argument.
fn mention(word: &str, speaker: &str, listener: Option<&str>) -> Option<String> {
    let lower = word.to_lowercase();
    match lower.as_str() {
        "i" | "me" => Some(speaker.into()),
        "you" => Some(listener.unwrap_or("?").into()),
        "he" | "she" | "they" | "him" | "her" | "them" => Some("?".into()),
        "if" | "maybe" | "someone" | "nobody" | "everyone" | "who" | "what" | "we" | "it"
        | "that" | "this" | "there" | "somebody" | "no" => None,
        _ if word.starts_with(char::is_uppercase)
            && word.chars().skip(1).all(char::is_lowercase)
            && word.chars().count() > 1 =>
        {
            Some(lower)
        }
        _ => None,
    }
}

fn closed(text: &str) -> Option<&str> {
    let text = text.trim();
    let body = text.strip_suffix(['.', '!'])?;
    (!body.contains(['.', '!', '?', ';', ':'])).then_some(body)
}

pub(super) fn parse(text: &str, licensed: impl Fn(&str) -> bool) -> Option<Vec<AffectFrame>> {
    let (visible, quotes) = scan(text)?;
    let body = closed(&visible)?;
    let outer = |w: &str| mention(w, "@speaker", Some("@listener"));
    let mut source = String::from("@speaker");
    let mut recipient = None;
    let quoted = !quotes.is_empty();
    let mut words: Vec<_> = body.split_whitespace().collect();
    if quoted {
        let [quote] = quotes.as_slice() else {
            return None;
        };
        let [intro @ .., mark] = words.as_slice() else {
            return None;
        };
        if !mark.starts_with(OBJECT) || mark.chars().count() != 1 {
            return None;
        }
        let name = match intro {
            [name, "said" | "said,"] => name,
            [name, "told", to] => {
                recipient = Some(outer(to.trim_end_matches(','))?);
                name
            }
            _ => return None,
        };
        source = outer(name)?;
        words = closed(quote)?.split_whitespace().collect();
    } else if let [name, verb @ ("said" | "told"), rest @ ..] = words.as_slice() {
        source = outer(name)?;
        let rest = if *verb == "told" {
            let (to, tail) = rest.split_first()?;
            recipient = Some(outer(to)?);
            tail
        } else {
            rest
        };
        words = rest.strip_prefix(&["that"]).unwrap_or(rest).to_vec();
    }
    if !quoted
        && words.iter().any(|w| matches!(*w, "but" | "and" | "while"))
        && (source != "@speaker"
            || body
                .split_whitespace()
                .nth(1)
                .is_some_and(|w| matches!(w, "said" | "told")))
    {
        // Coordination may close a report or stay inside it.
        return None;
    }
    let bind = |s: &str| {
        if quoted {
            mention(s, &source, recipient.as_deref())
        } else {
            outer(s)
        }
    };
    let mut frames = vec![];
    for chunk in words.split(|w| matches!(*w, "but" | "and" | "while")) {
        let (person, verb, tail, mut stimulus) = match chunk {
            [cause, v @ ("made" | "makes"), who, "feel", tail @ ..] => {
                (*who, *v, tail, Some(bind(cause)?))
            }
            [who, v @ ("am" | "is" | "are" | "was" | "were" | "feel" | "feels" | "felt"), tail @ ..] => {
                (*who, *v, tail, None)
            }
            _ => return None,
        };
        let negated = tail.first() == Some(&"not");
        let tail = tail.strip_prefix(&["not"]).unwrap_or(tail);
        let tail = match tail {
            ["very" | "really" | "so", rest @ ..] => rest,
            _ => tail,
        };
        let (head, rest) = tail.split_first()?;
        let predicate = if rest.is_empty() && frames.is_empty() && chunk.len() < words.len() {
            head.strip_suffix(',').unwrap_or(head)
        } else {
            head
        };
        if !predicate.chars().all(char::is_alphabetic) {
            return None;
        }
        let predicate = predicate.to_lowercase();
        if !licensed(&predicate) {
            return None;
        }
        let experiencer = bind(person)?;
        let target = match rest {
            [] => None,
            ["at" | "toward" | "towards", "myself"] if person.eq_ignore_ascii_case("i") => {
                Some(experiencer.clone())
            }
            ["at" | "toward" | "towards", who] => Some(bind(who)?),
            ["because", "of", cause] if stimulus.is_none() => {
                stimulus = Some(bind(cause)?);
                None
            }
            _ => return None,
        };
        frames.push(AffectFrame {
            source: source.clone(),
            recipient: recipient.clone(),
            experiencer,
            predicate,
            negated,
            past: matches!(verb, "made" | "felt" | "was" | "were"),
            stimulus,
            target,
            quoted,
        });
    }
    Some(frames)
}

impl MemoryStore {
    /// Analyze a complete synthetic turn without changing memory or force coefficients.
    pub fn shadow_affect(&self, text: &str) -> Option<Vec<AffectFrame>> {
        parse(text, |word| self.all.voice.state_candidate(word))
    }
}
