//! Frozen-bank structural experiment for #85. Directional types and coordination
//! follow Joachim Lambek, "The Mathematics of Sentence Structure", American
//! Mathematical Monthly 65(3), 154–170 (1958), §§2–3 and 5, pp. 155–158, 160–161.
//! https://doi.org/10.1080/00029890.1958.11989160
//! This is a restricted application fragment, not a complete Lambek calculus.
//! The observation counts, typed index bindings and abstention are our trial.
//! No generated wording, parser output or quote becomes a factual assertion.
#[path = "equations/school.rs"]
mod school;
use clanker_memory::{boundary, Boundary, MemoryStore, Parsed, Part};
use std::collections::BTreeMap;
use std::io::{self, BufRead, Write};

// Only single words and role counts survive a lesson.
type Counts = BTreeMap<String, [usize; 2]>;
#[derive(Default)]
struct Lexicon(Counts, Counts, Counts);
impl Lexicon {
    fn learn(&mut self, text: &str, p: &Parsed) {
        if boundary(text) != Boundary::Closed
            || p.question
            || p.actor.is_none()
            || text
                .trim_end()
                .trim_end_matches(['.', '!'])
                .contains(['.', '?', '!', ',', ';', ':'])
            || p.words.iter().any(|t| {
                matches!(t.part, Part::Not | Part::Joiner | Part::Link | Part::Helper)
                    || t.word.ends_with("n't")
            })
        {
            return;
        }
        let actions: Vec<_> = p
            .words
            .iter()
            .enumerate()
            .filter(|(_, t)| t.part == Part::Action)
            .collect();
        let [(at, verb)] = actions.as_slice() else {
            return;
        };
        let tail = &p.words[at + 1..];
        // Observe a complete simple predicate only. Unknown material is held.
        if !tail.is_empty()
            && (!matches!(
                tail.last().unwrap().part,
                Part::Thing | Part::Other | Part::Speaker | Part::Listener
            ) || tail[..tail.len() - 1]
                .iter()
                .any(|t| !matches!(t.part, Part::Marker | Part::Describer)))
        {
            return;
        }
        self.0.entry(verb.word.clone()).or_default()[usize::from(!tail.is_empty())] += 1;
    }
}

// Only token positions are retained during reduction. An appositive
// describes the existing actor. A conjunction instead extends the actor set.
type Frame = (usize, usize, Option<usize>, Option<usize>);
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Form {
    N(Vec<usize>), // n
    Comma,
    AfterComma(usize),
    Apposition(usize),
    Named(usize, usize),
    PredicateModifier,
    Modify,                              // n/n
    TakesObject(Vec<usize>),             // (n\s)/n
    Predicate(Vec<(usize, Vec<usize>)>), // n\s
    Clause(Vec<Frame>),                  // s
    Join,                                // (x\x)/x
}
use Form::*;
fn apply(a: &Form, b: &Form) -> Option<Form> {
    match (a, b) {
        (Comma, N(heads)) if heads.len() == 1 => Some(AfterComma(heads[0])),
        (AfterComma(head), Comma) => Some(Apposition(*head)),
        (N(heads), Apposition(alias)) if heads.len() == 1 => Some(Named(heads[0], *alias)),
        (Named(head, alias), Predicate(_)) => {
            let Clause(mut frames) = apply(&N(vec![*head]), b)? else {
                return None;
            };
            for frame in &mut frames {
                frame.3 = Some(*alias);
            }
            Some(Clause(frames))
        }
        (PredicateModifier, Predicate(_)) => Some(b.clone()),
        (Modify, N(_)) => Some(b.clone()),
        (TakesObject(v), N(objects)) => Some(Predicate(
            v.iter().map(|&id| (id, objects.clone())).collect(),
        )),
        (N(subjects), Predicate(verbs)) => {
            let mut out = vec![];
            for &s in subjects {
                for (v, objects) in verbs {
                    if objects.is_empty() {
                        out.push((s, *v, None, None))
                    }
                    for &o in objects {
                        out.push((s, *v, Some(o), None))
                    }
                }
            }
            Some(Clause(out))
        }
        _ => None,
    }
}
fn join(x: &Form, y: &Form) -> Option<Form> {
    match (x, y) {
        (TakesObject(a), TakesObject(b)) => Some(TakesObject([a.as_slice(), b].concat())),
        (N(a), N(b)) => Some(N([a.as_slice(), b].concat())),
        (Predicate(a), Predicate(b)) => Some(Predicate([a.as_slice(), b].concat())),
        (Clause(a), Clause(b)) => Some(Clause([a.as_slice(), b].concat())),
        _ => None,
    }
}
type Cell = BTreeMap<Form, f64>;
fn offer(cell: &mut Cell, f: Form, score: f64) {
    let n = cell.entry(f).or_insert(score);
    *n = n.max(score);
}
fn combine(cell: &mut Cell, a: &Cell, b: &Cell, coordinate: bool, work: &mut usize) -> Option<()> {
    for (l, left) in a {
        for (r, right) in b {
            *work = work.checked_sub(1)?;
            let form = if coordinate { join(l, r) } else { apply(l, r) };
            if let Some(f) = form {
                offer(cell, f, left + right)
            }
        }
    }
    Some(())
}
fn chart(initial: Vec<Cell>) -> Option<Cell> {
    // Sparse chart, driven by adjacent nonempty constituents. Exhausting the
    // work allowance holds the whole input, never accepting a partial prefix.
    let n = initial.len();
    let mut work = 200_000usize;
    let mut ends: Vec<BTreeMap<usize, Cell>> = vec![BTreeMap::new(); n + 1];
    for (i, lex) in initial.into_iter().enumerate() {
        let mut pending = BTreeMap::from([(i, lex)]);
        while let Some((k, right)) = pending.pop_last() {
            if right.is_empty() {
                continue;
            }
            for (&j, left) in &ends[k] {
                combine(
                    pending.entry(j).or_default(),
                    left,
                    &right,
                    false,
                    &mut work,
                )?;
            }
            if k > 0 && ends[k].get(&(k - 1)).is_some_and(|v| v.contains_key(&Join)) {
                for (&j, left) in &ends[k - 1] {
                    combine(pending.entry(j).or_default(), left, &right, true, &mut work)?;
                }
            }
            ends[i + 1].insert(k, right);
        }
    }
    Some(ends[n].remove(&0).unwrap_or_default())
}
struct ResultSet {
    status: &'static str,
    frames: Vec<Frame>,
    alternatives: usize,
}
fn none(status: &'static str) -> ResultSet {
    ResultSet {
        status,
        frames: vec![],
        alternatives: 0,
    }
}
fn analyze(lex: &Lexicon, text: &str, p: &Parsed) -> ResultSet {
    if boundary(text) != Boundary::Closed {
        return none("held");
    }
    let body = text.trim_end().trim_end_matches(['.', '!', '?']);
    if body.contains([
        '.', '!', '?', ':', ';', '—', '(', ')', '“', '”', '"', '/', '-',
    ]) {
        return none("unsupported");
    }
    let chunks: Vec<_> = body.split(',').collect();
    let mut cells = Vec::new();
    let mut i = 0;
    let mut has_verb = false;
    for (j, chunk) in chunks.iter().enumerate() {
        if chunk.trim().is_empty() {
            return none("held");
        }
        if j > 0 && p.words.get(i).is_some_and(|w| w.part != Part::Joiner) {
            // A comma alone cannot license a list without a later join.
            let mut punctuation = Cell::from([(Comma, 0.)]);
            if p.words[i..].iter().any(|w| w.part == Part::Joiner) {
                punctuation.insert(Join, 0.);
            }
            cells.push(punctuation);
        }
        for raw in chunk
            .split(|c: char| !(c.is_alphanumeric() || c == '\'' || c == '’'))
            .filter(|w| !w.is_empty())
        {
            let Some(t) = p.words.get(i) else {
                return none("held");
            };
            if raw.replace('’', "'").to_lowercase() != t.word {
                return none("held");
            }
            let mut cell = Cell::new();
            if let Some(&[yes, no]) = lex.2.get(&t.word).filter(|n| n[0] > n[1]) {
                offer(
                    &mut cell,
                    Modify,
                    ((1. + yes as f64) / (1. + no as f64)).ln(),
                );
            }
            let learned = lex.1.get(&t.word).filter(|counts| counts[0] > counts[1]);
            if let Some(&[yes, no]) = learned {
                offer(
                    &mut cell,
                    PredicateModifier,
                    ((1. + yes as f64) / (1. + no as f64)).ln(),
                );
            }
            if let Some(&[bare, obj]) = lex.0.get(&t.word) {
                has_verb = true;
                let total = (bare + obj) as f64;
                if bare > 0 {
                    offer(
                        &mut cell,
                        Predicate(vec![(i, vec![])]),
                        (bare as f64 / total).ln(),
                    )
                }
                if obj > 0 {
                    offer(&mut cell, TakesObject(vec![i]), (obj as f64 / total).ln())
                }
            } else {
                match t.part {
                    _ if t.possessive() => offer(&mut cell, Modify, 0.),
                    Part::Joiner => offer(&mut cell, Join, 0.),
                    Part::Marker => offer(&mut cell, Modify, 0.),
                    Part::Describer => offer(&mut cell, Modify, 0.),
                    Part::Speaker | Part::Other | Part::Listener | Part::Thing => {
                        offer(&mut cell, N(vec![i]), 0.)
                    }
                    Part::Action if !t.sure || learned.is_some() || !cell.is_empty() => {}
                    Part::Action
                        if i > 0
                            && (lex.2.contains_key(&p.words[i - 1].word)
                                || lex.0.contains_key(&p.words[i - 1].word)) =>
                    {
                        offer(&mut cell, N(vec![i]), 0.)
                    }
                    _ => return none("unsupported"),
                }
                // A tentative tag can reflect the first action guessed by the
                // older parser. Keep the noun reading available while the
                // chart checks both neighbours, including a later argument.
                if !t.sure
                    && (raw.starts_with(char::is_uppercase)
                        || matches!(t.part, Part::Thing | Part::Describer)
                        || p.words
                            .get(i + 1)
                            .is_some_and(|next| lex.0.contains_key(&next.word)))
                {
                    offer(&mut cell, N(vec![i]), 0.)
                }
            }
            cells.push(cell);
            i += 1;
        }
    }
    if !has_verb || i != p.words.len() {
        return none("unsupported");
    }
    let Some(result) = chart(cells) else {
        return none("held");
    };
    let unfinished = result
        .keys()
        .any(|f| matches!(f, Predicate(_) | TakesObject(_)));
    let mut complete: Vec<_> = result
        .into_iter()
        .filter_map(|(f, s)| {
            if let Clause(v) = f {
                Some((v, s))
            } else {
                None
            }
        })
        .collect();
    complete.sort_by(|a, b| b.1.total_cmp(&a.1));
    match complete.len() {
        0 => none(
            if unfinished
                || p.words
                    .last()
                    .is_some_and(|t| lex.0.get(&t.word).is_some_and(|n| n[0] == 0))
            {
                "open"
            } else {
                "unsupported"
            },
        ),
        n if n == 1 || complete[0].1 > complete[1].1 => ResultSet {
            status: "complete",
            frames: std::mem::take(&mut complete[0].0),
            alternatives: n,
        },
        n => ResultSet {
            alternatives: n,
            ..none("ambiguous")
        },
    }
}

fn main() -> io::Result<()> {
    let store = MemoryStore::open(std::env::args().nth(1).expect("frozen.words")).expect("weights");
    let (mut lex, save) = school::options()?;
    for line in io::stdin().lock().lines() {
        let line = line?;
        if line == "=" {
            lex = Lexicon::default();
            continue;
        }
        let (mode, rest) = line
            .split_at_checked(1)
            .ok_or(io::ErrorKind::InvalidInput)?;
        let text = rest.trim();
        let p = store.parse(text);
        match mode {
            "+" => lex.learn(text, &p),
            "~" | "!" => {
                let (base, extended) = text.split_once('\t').ok_or(io::ErrorKind::InvalidInput)?;
                lex.contrast(&store, base, extended, mode == "~");
            }
            "?" => {
                let r = analyze(&lex, text, &p);
                let word = |i: usize| p.words[i].word.as_str();
                let frames: Vec<_> = r
                    .frames
                    .iter()
                    .map(|&(a, v, o, _)| [word(a), word(v), o.map(word).unwrap_or("")])
                    .collect();
                let mut aliases: Vec<_> = r
                    .frames
                    .iter()
                    .filter_map(|&(a, _, _, extra)| extra.map(|id| [a, id]))
                    .collect();
                aliases.sort();
                aliases.dedup();
                let mut actions: Vec<_> = r.frames.iter().map(|f| f.1).collect();
                actions.sort();
                actions.dedup();
                let baseline = [
                    p.actor.as_deref().unwrap_or(""),
                    p.action.as_deref().unwrap_or(""),
                ];
                println!(
                    r#"{{"status":"{}","frames":{:?},"baseline":{:?},"alternatives":{},"question":{},"actions":{:?},"aliases":{:?}}}"#,
                    r.status, frames, baseline, r.alternatives, p.question, actions, aliases
                );
                io::stdout().flush()?;
            }
            _ => return Err(io::ErrorKind::InvalidInput.into()),
        }
    }
    if let Some(path) = save {
        lex.save(&path)?;
    }
    Ok(())
}
