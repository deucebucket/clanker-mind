//! Offline ingestion. Preserve the boundaries of each supplied exchange.
use crate::{Lesson, Marked};
use clanker_memory::{boundary, Boundary};

/// Do not splice around a bad turn. Whitespace-only separators also end a group.
pub fn groups(text: &str) -> impl Iterator<Item = Vec<&str>> {
    let mut lines = text.lines().map(str::trim).peekable();
    std::iter::from_fn(move || {
        while lines.next_if(|s| s.is_empty()).is_some() {}
        let first = lines.next()?;
        let mut group = vec![first];
        while let Some(line) = lines.next_if(|s| !s.is_empty()) {
            group.push(line)
        }
        Some(group)
    })
}

/// Every line must be closed, including very short replies.
pub fn conversations(text: &str) -> Vec<Vec<&str>> {
    groups(text)
        .filter(|g| g.len() >= 2 && g.iter().all(|s| boundary(s) == Boundary::Closed))
        .collect()
}

/// A malformed or clipped example disqualifies the entire comparison, even a negative.
pub fn lessons(text: &str) -> Vec<Lesson> {
    groups(text)
        .filter_map(|group| {
            let (&remark, lines) = group.split_first()?;
            if boundary(remark) != Boundary::Closed {
                return None;
            }
            let mut drafts = Vec::new();
            for line in lines {
                let (mark, rest) = line.split_once(' ')?;
                let (good, best) = match mark {
                    "*" => (true, true),
                    "+" => (true, false),
                    "-" => (false, false),
                    _ => return None,
                };
                let (text, wrong) = rest.split_once('\t').unwrap_or((rest, ""));
                if boundary(text) != Boundary::Closed {
                    return None;
                }
                drafts.push(Marked {
                    text: text.to_owned(),
                    good,
                    best,
                    wrong: wrong.split_whitespace().map(str::to_owned).collect(),
                });
            }
            let good = drafts.iter().filter(|d| d.good).count();
            let best = drafts.iter().filter(|d| d.best).count();
            (good > 0 && (good < drafts.len() || (best > 0 && best < good))).then(|| Lesson {
                remark: remark.to_owned(),
                drafts,
            })
        })
        .collect()
}
