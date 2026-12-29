//! Word-role retrieval probe for #56 and #62. Use tools/check_bindings.py.
//! Each report is produced before its evaluation label is read by the harness.
//! No answer strings or ordered observations are stored in the learner.
use clanker_memory::{boundary, Boundary, MemoryStore, Parsed, Part};
use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, BufRead, Write};

#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
struct Role {
    part: &'static str,
    actor: bool,
    action: bool,
    link: Option<String>,
}
fn role(p: &Parsed, i: usize) -> Role {
    let t = &p.words[i];
    let link = p
        .things
        .iter()
        .find(|ph| ph.words.contains(&t.word))
        .and_then(|ph| ph.via.clone());
    Role {
        part: t.part.name(),
        actor: p.actor.as_ref() == Some(&t.word),
        action: p.action.as_ref() == Some(&t.word),
        link,
    }
}
fn content(p: &Parsed) -> impl Iterator<Item = (usize, &String)> {
    p.words
        .iter()
        .enumerate()
        .filter(|(_, t)| {
            matches!(
                t.part,
                Part::Thing | Part::Describer | Part::When | Part::Action
            )
        })
        .map(|(i, t)| (i, &t.word))
}

// Only distinct directed word links, keyed by the other word's grammatical
// function. One observation cannot count the same clue twice.
#[derive(Default)]
struct Web(BTreeMap<String, BTreeMap<(String, Role), u32>>);
impl Web {
    fn add(&mut self, p: &Parsed) {
        if p.question
            || p.words
                .iter()
                .any(|w| w.part == Part::Not || w.word.ends_with("n't"))
        {
            return;
        }
        let cues: BTreeSet<_> = content(p).map(|(_, w)| w).collect();
        let values: BTreeSet<_> = content(p).map(|(i, w)| (w, role(p, i))).collect();
        for cue in cues {
            for (word, slot) in &values {
                if cue != *word {
                    *self
                        .0
                        .entry(cue.clone())
                        .or_default()
                        .entry(((*word).clone(), slot.clone()))
                        .or_default() += 1;
                }
            }
        }
    }

    fn evidence(&self, query: &Parsed) -> BTreeMap<(String, Role), usize> {
        let mut out = BTreeMap::new();
        if !query.question {
            return out;
        }
        let asked: BTreeSet<_> = content(query).map(|(_, w)| w).collect();
        for cue in &asked {
            if let Some(edges) = self.0.get(*cue) {
                for key in edges.keys() {
                    if !asked.contains(&key.0) {
                        *out.entry(key.clone()).or_default() += 1;
                    }
                }
            }
        }
        out
    }
}

// The transferable weights are asker → existing grammatical feature counts.
// Every positive and competing value contributes once per question.
#[derive(Default)]
struct Lessons(BTreeMap<(String, String), [u32; 2]>);
fn features(p: &Parsed, r: &Role) -> BTreeSet<(String, String)> {
    let mut signals = vec![
        format!("part/{}", r.part),
        format!("actor/{}", r.actor),
        format!("action/{}", r.action),
        format!("linked/{}", r.link.is_some()),
    ];
    if let Some(link) = &r.link {
        signals.push(format!("via/{link}"))
    }
    p.words
        .iter()
        .filter(|t| t.part == Part::Asker)
        .flat_map(|t| signals.iter().map(move |s| (t.word.clone(), s.clone())))
        .collect()
}
impl Lessons {
    fn teach(&mut self, web: &Web, p: &Parsed, targets: &BTreeSet<&str>) {
        let seen = web.evidence(p);
        if !seen.keys().any(|(w, _)| targets.contains(w.as_str())) {
            return;
        }
        for (word, r) in seen.keys() {
            for key in features(p, r) {
                self.0.entry(key).or_default()[usize::from(targets.contains(word.as_str()))] += 1;
            }
        }
    }
    fn predict(&self, web: &Web, p: &Parsed) -> Vec<(String, f64)> {
        let mut scores = BTreeMap::<String, f64>::new();
        for ((word, r), support) in web.evidence(p) {
            let f = features(p, &r);
            let evidence: f64 = f
                .iter()
                .filter_map(|key| self.0.get(key))
                .map(|[no, yes]| ((f64::from(*yes) + 1.) / (f64::from(*no) + 1.)).ln())
                .sum();
            let score = (support as f64).ln() + evidence / f.len().max(1) as f64;
            scores
                .entry(word)
                .and_modify(|s| *s = s.max(score))
                .or_insert(score);
        }
        let mut out: Vec<_> = scores.into_iter().collect();
        out.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        out
    }
}
fn report(ranked: &[(String, f64)]) -> String {
    ranked
        .iter()
        .map(|(word, score)| format!("{word}:{score:.8}"))
        .collect::<Vec<_>>()
        .join(" ")
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args().nth(1).ok_or("missing frozen weights")?;
    let store = MemoryStore::open(path).map_err(|e| format!("{e:?}"))?;
    let mut lessons = Lessons::default();
    let mut web = Web::default();
    let mut frozen = false;
    for line in io::stdin().lock().lines() {
        let line = line?;
        let mut fields = line.split('\t');
        match fields.next().unwrap() {
            "new" => web = Web::default(),
            "freeze" => {
                frozen = true;
                web = Web::default()
            }
            "turn" => {
                let text = fields.next().unwrap();
                if boundary(text) == Boundary::Closed {
                    for sentence in text.split_inclusive(['.', '?', '!', ';']) {
                        web.add(&store.parse(sentence))
                    }
                }
            }
            "teach" if !frozen => {
                let p = store.parse(fields.next().unwrap());
                let labels = fields.next().unwrap().split_whitespace().collect();
                lessons.teach(&web, &p, &labels);
            }
            "ask" if frozen => {
                let p = store.parse(fields.next().unwrap());
                assert!(fields.next().is_none());
                println!(
                    "{}\t{}",
                    report(&Lessons::default().predict(&web, &p)),
                    report(&lessons.predict(&web, &p))
                );
                io::stdout().flush()?;
            }
            _ => return Err("bad experiment command".into()),
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    use clanker_memory::{tag, Kinds};
    #[test]
    fn mappings_generalize_and_negations_never_add_positive_claims() {
        let parse = |s| tag(s, &Kinds::default());
        let mut examples = Web::default();
        examples.add(&parse("Mira painted the narrow doorway."));
        let mut lessons = Lessons::default();
        lessons.teach(
            &examples,
            &parse("Who painted the doorway?"),
            &BTreeSet::from(["mira"]),
        );
        let mut unseen = Web::default();
        unseen.add(&parse("Ravi repaired the silver engine."));
        unseen.add(&parse("Juno did not repair the engine."));
        unseen.add(&parse("Who repaired the engine?"));
        let q = parse("Who repaired the engine?");
        let predicted = lessons.predict(&unseen, &q);
        assert_eq!(predicted[0].0, "ravi");
        assert!(predicted[0].1 > predicted[1].1);
        assert!(!predicted.iter().any(|(w, _)| w == "juno"));
        assert!(lessons
            .predict(&unseen, &parse("Who painted the doorway?"))
            .is_empty());
    }
}
