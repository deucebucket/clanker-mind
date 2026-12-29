//! Conservative structural checks. A closed boundary does not certify meaning.
use crate::tagger::{closed, Part};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Evidence for a missing part of an utterance.
pub enum Boundary {
    /// No usable words.
    Empty,
    /// Cut marker, open delimiter or unfinished clause.
    Cut,
    /// A grammatical dependency lacks its complement.
    Missing(&'static str),
    /// No terminal evidence. This can be ordinary informal writing.
    Open,
    /// The speaker supplied a terminal mark.
    Closed,
}

impl Boundary {
    /// Machine-readable evidence for the trace.
    pub fn code(self) -> &'static str {
        match self {
            Self::Empty => "empty",
            Self::Cut => "cut",
            Self::Missing(role) => role,
            Self::Open => "open",
            Self::Closed => "closed",
        }
    }
}

/// Inspect the entire turn, including unfinished clauses before later sentences.
pub fn boundary(text: &str) -> Boundary {
    let text = text.trim();
    if !text.chars().any(char::is_alphanumeric) {
        return Boundary::Empty;
    }
    let mut stack = Vec::new();
    let mut quote = false;
    for ch in text.chars() {
        match ch {
            '(' => stack.push(')'),
            '[' => stack.push(']'),
            '{' => stack.push('}'),
            '“' => stack.push('”'),
            '"' => quote = !quote,
            ')' | ']' | '}' | '”' if stack.pop() != Some(ch) => return Boundary::Cut,
            _ => {}
        }
    }
    if quote || !stack.is_empty() {
        return Boundary::Cut;
    }
    let end = text
        .trim_end_matches(['"', '\'', '”', '’', ')', ']', '}'])
        .trim_end();
    if end.ends_with(['…', '—', '-', ',', ':', ';']) || end.contains("..") || end.contains('…')
    {
        return Boundary::Cut;
    }
    for part in text.split_inclusive(['.', '!', '?']) {
        let mut words = part
            .split(|c: char| !c.is_alphanumeric() && c != '\'' && c != '’')
            .filter(|s| !s.is_empty());
        let Some(first) = words.next() else { continue };
        let last = words.next_back().unwrap_or(first).to_lowercase();
        if part.trim() == "A." && text.len() > part.len() {
            continue;
        }
        let role = closed(&last);
        if last == "of"
            && part
                .to_lowercase()
                .split_whitespace()
                .any(|s| matches!(s, "root" | "sum" | "product" | "average"))
        {
            return Boundary::Missing("operand");
        }
        if role == Some(Part::Joiner) && !matches!(last.as_str(), "so" | "then") {
            return Boundary::Missing("clause");
        }
        if matches!(
            last.as_str(),
            "the" | "a" | "an" | "my" | "our" | "your" | "their" | "its" | "every"
        ) {
            return Boundary::Missing("noun");
        }
        if matches!(
            last.as_str(),
            "of" | "into" | "between" | "during" | "with" | "from" | "to" | "for"
        ) && !part.ends_with('?')
        {
            return Boundary::Missing("object");
        }
        if matches!(last.as_str(), "is" | "are" | "was" | "were" | "am")
            && !part.ends_with('?')
            && part.split_whitespace().count() >= 3
            && !part
                .to_lowercase()
                .split_whitespace()
                .any(|s| matches!(s, "what" | "where" | "who" | "how"))
        {
            return Boundary::Missing("value");
        }
    }
    if end.ends_with(['.', '!', '?']) {
        Boundary::Closed
    } else {
        Boundary::Open
    }
}
