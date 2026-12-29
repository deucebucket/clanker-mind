//! Count explicit collections and learn words for operations from equations.
//! Each symbol votes for the operations consistent with its demonstrations.
//! Roles are before, between or after the operands. No equations are saved.
use std::collections::{BTreeMap, BTreeSet};

const OPS: [char; 6] = ['+', '-', '×', '÷', '√', '²'];
type Weights = [u32; 6];
#[derive(Clone, Default, Debug, PartialEq)]
pub(crate) struct Numbers(pub BTreeMap<(u8, String), Weights>);

#[derive(Debug, PartialEq)]
pub(crate) struct Calculation {
    pub value: Option<String>,
    pub trace: String,
}

fn exact(op: char, a: i64, b: Option<i64>) -> Option<i64> {
    match (op, b) {
        ('+', Some(b)) => a.checked_add(b),
        ('-', Some(b)) => a.checked_sub(b),
        ('×', Some(b)) => a.checked_mul(b),
        ('÷', Some(b)) if a.checked_rem(b) == Some(0) => a.checked_div(b),
        ('√', None) if a >= 0 => {
            let root = a.isqrt();
            (root * root == a).then_some(root)
        }
        ('²', None) => a.checked_mul(a),
        _ => None,
    }
}

fn result(op: char, a: i64, b: Option<i64>) -> Option<String> {
    if let Some(value) = exact(op, a, b) {
        return Some(value.to_string());
    }
    match (op, b) {
        ('√', None) if a >= 0 => Some(format!("≈ {:.8}", (a as f64).sqrt())),
        ('÷', Some(b)) if b != 0 && a.checked_rem(b)? != 0 => {
            let (mut x, mut y) = (a.unsigned_abs(), b.unsigned_abs());
            while y != 0 {
                (x, y) = (y, x % y);
            }
            let sign = if (a < 0) != (b < 0) { "-" } else { "" };
            Some(format!(
                "{sign}{}/{}",
                a.unsigned_abs() / x,
                b.unsigned_abs() / x
            ))
        }
        _ => None,
    }
}

impl Numbers {
    fn count(items: &str) -> Option<Calculation> {
        if items.contains(['[', ']']) {
            return None;
        }
        let n = items
            .split(|c: char| c.is_whitespace() || c == ',')
            .filter(|s| !s.is_empty())
            .count();
        Some(Calculation {
            value: Some(n.to_string()),
            trace: "count".into(),
        })
    }
    pub fn resolve(&mut self, line: &str) -> Option<Calculation> {
        let line = line.trim().trim_end_matches(['?', '!', '.']).trim();
        if let Some(items) = line.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            return Self::count(items);
        }
        if !line.bytes().any(|c| c.is_ascii_digit()) {
            return None;
        }
        let (expr, expected) = match line.split_once('=') {
            Some((expr, rhs)) => (expr.trim(), Some(rhs.trim().parse::<i64>().ok()?)),
            None => (line, None),
        };
        let mut values = Vec::new();
        let mut cues = BTreeSet::new();
        let mut sign = None;
        let mut text = expr;
        while let Some(ch) = text.chars().next() {
            if ch.is_whitespace() {
                text = text.trim_start();
                continue;
            }
            if ch.is_ascii_digit() {
                let n = text.bytes().take_while(u8::is_ascii_digit).count();
                values.push(text[..n].parse::<i64>().ok()?);
                if text[n..].starts_with(char::is_alphabetic) || values.len() > 2 {
                    return None;
                }
                text = &text[n..];
            } else if ch.is_alphabetic() && ch != '²' {
                let n = text
                    .find(|c: char| !c.is_alphabetic())
                    .unwrap_or(text.len());
                if text[n..].starts_with(char::is_alphanumeric) || n > 64 {
                    return None;
                }
                cues.insert((values.len() as u8, text[..n].to_lowercase()));
                text = &text[n..];
            } else {
                let op = match ch {
                    '*' => '×',
                    '/' => '÷',
                    '−' => '-',
                    x if OPS.contains(&x) => x,
                    _ => return None,
                };
                if sign.is_some() || values.len() != usize::from(op != '√') {
                    return None;
                }
                sign = Some(op);
                text = &text[ch.len_utf8()..];
            }
        }
        let a = *values.first()?;
        let b = values.get(1).copied();
        // Keep word order relative to the operands, without recording
        // the phrase. A prefix by itself is not the complete question.
        if cues.len() > 16 {
            return None;
        }
        let role = (cues.len() as u8) * 8 + if b.is_some() { 4 } else { 0 };
        let terms: Vec<_> = cues.into_iter().map(|(p, w)| (p + role, w)).collect();
        let pending = |reason: &str| {
            Some(Calculation {
                value: None,
                trace: reason.into(),
            })
        };
        let op = if let Some(op) = sign {
            if !terms.is_empty() || (b.is_some() != matches!(op, '+' | '-' | '×' | '÷')) {
                return None;
            }
            op
        } else {
            if terms.is_empty() || terms.len() > 16 {
                return None;
            }
            if let Some(y) = expected {
                let matches = OPS.map(|op| exact(op, a, b) == Some(y));
                if !matches.contains(&true) {
                    return pending("inconsistent");
                }
                for key in &terms {
                    let weights = self.0.entry(key.clone()).or_default();
                    for (w, yes) in weights.iter_mut().zip(matches) {
                        *w = w.saturating_add(u32::from(yes));
                    }
                }
            }
            let mut scores = [0u64; 6];
            for key in &terms {
                let w = self.0.get(key)?;
                for (s, &v) in scores.iter_mut().zip(w) {
                    *s += u64::from(v);
                }
            }
            for (i, s) in scores.iter_mut().enumerate() {
                if terms.iter().any(|k| self.0[k][i] == 0) {
                    *s = 0;
                }
            }
            let best = *scores.iter().max()?;
            let mut possible = OPS
                .into_iter()
                .enumerate()
                .filter(|(i, _)| scores[*i] == best && terms.iter().all(|k| self.0[k][*i] > 0));
            let Some((_, op)) = possible.next() else {
                return pending("conflicting evidence");
            };
            if possible.next().is_some() {
                return pending("ambiguous");
            }
            op
        };
        if expected.is_some() && exact(op, a, b) != expected {
            return pending("inconsistent");
        }
        let trace = match b {
            Some(b) => format!("{a} {op} {b}"),
            None if op == '²' => format!("{a}²"),
            None => format!("{op}{a}"),
        };
        Some(Calculation {
            value: result(op, a, b),
            trace,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ask(m: &mut Numbers, text: &str) -> Option<String> {
        m.resolve(text).and_then(|r| r.value)
    }
    #[test]
    fn ambiguous_conflicting_and_unrelated_evidence() {
        let mut n = Numbers::default();
        assert_eq!(ask(&mut n, "2 zorb 2 = 4"), None);
        assert_eq!(ask(&mut n, "3 zorb 9"), None);
        assert_eq!(ask(&mut n, "2 zorb 3 = 5"), Some("5".into()));
        assert_eq!(ask(&mut n, "3 zorb 9"), Some("12".into()));
        assert_eq!(ask(&mut n, "2 zorb 3 = 6"), None);
        assert_eq!(ask(&mut n, "3 zorb 9"), None);
        let before = n.clone();
        assert_eq!(ask(&mut n, "2 zorb 3 = 72"), None);
        assert_eq!(before, n);
        n.resolve("what is the square root of 81 = 9");
        assert_eq!(
            ask(&mut n, "What is the square root of 69?"),
            Some("≈ 8.30662386".into())
        );
        for s in [
            "What is 81?",
            "version 1.0",
            "12 apples",
            "in 2026",
            "what is the cube root of 81?",
            "69 root",
            "18/12/2026",
            "[] []",
            "2+3*4",
            "5-",
            "3√",
            "3²4",
        ] {
            assert_eq!(ask(&mut n, s), None, "{s}");
        }
        for s in [
            "9/0",
            "9223372036854775807+1",
            "9223372036854775807²",
            "99999999999999999999+1",
        ] {
            assert_eq!(ask(&mut n, s), None, "{s}");
        }
    }

    #[test]
    fn novel_operands_and_collections() {
        let mut n = Numbers::default();
        for ex in [
            "3 zul 5 = 8",
            "3 ket 5 = -2",
            "3 tor 5 = 15",
            "15 rav 3 = 5",
            "zem 16 = 4",
            "lok 5 = 25",
        ] {
            assert!(ask(&mut n, ex).is_some(), "{ex}");
        }
        for a in 0..=128i64 {
            assert_eq!(ask(&mut n, &format!("zem {}", a * a)), Some(a.to_string()));
            assert_eq!(ask(&mut n, &format!("lok {a}")), Some((a * a).to_string()));
            let items = (0..a)
                .map(|i| format!("token{}", i % 5))
                .collect::<Vec<_>>()
                .join(", ");
            assert_eq!(ask(&mut n, &format!("[{items}]")), Some(a.to_string()));
            for b in 0..=128i64 {
                for (word, symbol, answer) in [
                    ("zul", "+", a + b),
                    ("ket", "-", a - b),
                    ("tor", "*", a * b),
                ] {
                    for s in [format!("{a} {word} {b}?"), format!("{a}{symbol}{b}")] {
                        assert_eq!(ask(&mut n, &s), Some(answer.to_string()), "{s}");
                    }
                }
                if b > 0 {
                    assert_eq!(
                        ask(&mut n, &format!("{} rav {b}", a * b)),
                        Some(a.to_string())
                    );
                }
            }
        }
        assert_eq!(ask(&mut n, "14/21"), Some("2/3".into()));
    }
}
