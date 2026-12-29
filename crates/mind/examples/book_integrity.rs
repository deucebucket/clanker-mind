//! Conservative, audit-only paragraph integrity check for one stdin section.
//!
//! Usage: `book_integrity [--ids] [--weights frozen.words] < section.txt`
//! Paragraphs remain intact; wrapped lines are normalized to spaces only.
//! Nothing is written or trained. The optional frozen weights only provide
//! the parser's existing action counts.

use clanker_memory::{boundary, passages, tag, Boundary, Kinds, MemoryStore};
use std::collections::BTreeMap;
use std::io::{self, Read};

#[derive(Default)]
struct Audit {
    paragraphs: usize,
    accepted_paragraphs: usize,
    accepted_sentences: usize,
    accepted_words: usize,
    accepted_ids: Vec<usize>,
    reasons: BTreeMap<&'static str, usize>,
}

struct Parser {
    kinds: Kinds,
    weights: Option<MemoryStore>,
}

impl Parser {
    fn default_only() -> Self {
        Self {
            kinds: Kinds::default(),
            weights: None,
        }
    }

    fn has_action(&self, sentence: &str) -> bool {
        self.weights.as_ref().map_or_else(
            || tag(sentence, &self.kinds).action.is_some(),
            |store| store.parse(sentence).action.is_some(),
        )
    }
}

fn normalize(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn paragraphs(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut lines = Vec::new();
    for line in text.lines() {
        if line.trim().is_empty() {
            if !lines.is_empty() {
                out.push(normalize(&lines.join(" ")));
                lines.clear();
            }
        } else {
            lines.push(line);
        }
    }
    if !lines.is_empty() {
        out.push(normalize(&lines.join(" ")));
    }
    out
}

fn has_terminal(text: &str) -> bool {
    let mut end = text.trim_end();
    loop {
        let Some((at, last)) = end.char_indices().next_back() else {
            return false;
        };
        if matches!(last, '"' | '\'' | '”' | '’' | ')' | ']' | '}') {
            end = &end[..at];
        } else {
            return matches!(last, '.' | '!' | '?');
        }
    }
}

fn starts_lowercase(text: &str) -> bool {
    text.chars()
        .find(|c| c.is_alphabetic())
        .is_some_and(char::is_lowercase)
}

fn ends_quote(text: &str) -> bool {
    text.trim_end()
        .chars()
        .last()
        .is_some_and(|c| matches!(c, '"' | '\'' | '”' | '’'))
}

fn add_reason(reasons: &mut BTreeMap<&'static str, usize>, reason: &'static str) {
    *reasons.entry(reason).or_default() += 1;
}

fn audit_paragraph(paragraph: &str, parser: &Parser) -> BTreeMap<&'static str, usize> {
    let flat = normalize(paragraph);
    let sentences = passages(&flat);
    let mut reasons = BTreeMap::new();

    if sentences.is_empty() || normalize(&sentences.join(" ")) != flat {
        add_reason(&mut reasons, "unmatched_material");
    }
    if !has_terminal(&flat) {
        add_reason(&mut reasons, "truncated");
    }
    if flat.contains("…") || flat.contains("..") {
        add_reason(&mut reasons, "orphan_ellipsis");
    }

    for (index, sentence) in sentences.iter().enumerate() {
        if boundary(sentence) != Boundary::Closed {
            add_reason(&mut reasons, "boundary");
        }
        if !parser.has_action(sentence) {
            add_reason(&mut reasons, "missing_action");
        }
        if starts_lowercase(sentence) {
            add_reason(&mut reasons, "lowercase_dangling");
        }
        if index > 0 && ends_quote(&sentences[index - 1]) && starts_lowercase(sentence) {
            add_reason(&mut reasons, "quote_continuation");
        }
    }
    reasons
}

fn word_count(text: &str) -> usize {
    text.split(|c: char| !(c.is_alphanumeric() || c == '\'' || c == '\u{2019}'))
        .filter(|word| !word.is_empty())
        .count()
}

fn audit_text(text: &str, parser: &Parser) -> Audit {
    let mut audit = Audit::default();
    for (id, paragraph) in paragraphs(text).iter().enumerate() {
        audit.paragraphs += 1;
        let reasons = audit_paragraph(paragraph, parser);
        if reasons.is_empty() {
            let sentences = passages(paragraph);
            audit.accepted_paragraphs += 1;
            audit.accepted_sentences += sentences.len();
            audit.accepted_words += sentences
                .iter()
                .map(|sentence| word_count(sentence))
                .sum::<usize>();
            audit.accepted_ids.push(id);
        } else {
            for (reason, count) in reasons {
                *audit.reasons.entry(reason).or_default() += count;
            }
        }
    }
    audit
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let (mut ids, mut weights_path) = (false, None);
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--ids" => ids = true,
            "--weights" => {
                index += 1;
                let Some(path) = args.get(index) else {
                    return Err("--weights requires a frozen weights path".into());
                };
                weights_path = Some(path.clone());
            }
            other => return Err(format!("unknown argument: {other}").into()),
        }
        index += 1;
    }

    let mut input = String::new();
    io::stdin().read_to_string(&mut input)?;
    let parser = if let Some(path) = weights_path {
        Parser {
            kinds: Kinds::default(),
            weights: Some(MemoryStore::open(path).map_err(|error| format!("{error:?}"))?),
        }
    } else {
        Parser::default_only()
    };
    let audit = audit_text(&input, &parser);
    let reason_fields = audit
        .reasons
        .iter()
        .map(|(reason, count)| format!("\"{reason}\":{count}"))
        .collect::<Vec<_>>()
        .join(",");
    let id_field = if ids {
        format!(
            ",\"accepted_ids\":[{}]",
            audit
                .accepted_ids
                .iter()
                .map(usize::to_string)
                .collect::<Vec<_>>()
                .join(",")
        )
    } else {
        String::new()
    };
    println!(
        "{{\"paragraphs\":{},\"accepted_paragraphs\":{},\"held_paragraphs\":{},\"accepted_sentences\":{},\"accepted_words\":{},\"reasons\":{{{}}}{}}}",
        audit.paragraphs,
        audit.accepted_paragraphs,
        audit.paragraphs - audit.accepted_paragraphs,
        audit.accepted_sentences,
        audit.accepted_words,
        reason_fields,
        id_field,
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrapped_lines_round_trip_as_one_intact_paragraph() {
        let parser = Parser::default_only();
        let audit = audit_text("The café opened in spring.\nThe birds returned.\n", &parser);
        assert_eq!(audit.paragraphs, 1);
        assert_eq!(audit.accepted_paragraphs, 1);
        assert_eq!(audit.accepted_sentences, 2);
        assert_eq!(audit.accepted_words, 8);
    }

    #[test]
    fn complete_multisentence_paragraphs_with_unicode_quotes_are_accepted() {
        let parser = Parser::default_only();
        let audit = audit_text("“The café opened.”\nIt closed later.\n", &parser);
        assert_eq!(audit.accepted_paragraphs, 1);
        assert_eq!(audit.accepted_sentences, 2);
        assert!(audit.reasons.is_empty());
    }

    #[test]
    fn fragments_lowercase_quote_tails_and_ellipses_are_held() {
        let parser = Parser::default_only();
        let audit = audit_text(
            "The cat slept\n\n“Go.” she left.\n\nThe dog slept…\n",
            &parser,
        );
        assert_eq!(audit.paragraphs, 3);
        assert_eq!(audit.accepted_paragraphs, 0);
        assert!(audit.reasons.contains_key("truncated"));
        assert!(audit.reasons.contains_key("lowercase_dangling"));
        assert!(audit.reasons.contains_key("quote_continuation"));
        assert!(audit.reasons.contains_key("orphan_ellipsis"));
    }

    #[test]
    fn missing_actions_and_unmatched_tails_hold_the_whole_paragraph() {
        let parser = Parser::default_only();
        let audit = audit_text(
            "The very blue bird.\n\nThe cat slept. loose tail\n",
            &parser,
        );
        assert_eq!(audit.accepted_paragraphs, 0);
        assert!(audit.reasons.contains_key("missing_action"));
        assert!(audit.reasons.contains_key("unmatched_material"));
    }
}
