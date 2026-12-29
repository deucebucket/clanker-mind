//! Compare generated questions with reordered controls on the same idle paths.
//! No history is replayed. The optional archive is used only for evaluation.
use clanker_memory::{boundary, Boundary, IdleCycle, MemoryStore};
use std::{
    collections::{BTreeMap, HashSet},
    time::{Duration, Instant},
};
fn main() {
    let store = MemoryStore::open(std::env::args().nth(1).unwrap()).unwrap();
    let steps = std::env::args().nth(2).unwrap().parse::<u64>().unwrap();
    let now = Instant::now();
    let index = store.idle_inquiry();
    println!("index {:?}", now.elapsed());
    let mut cycle = IdleCycle::default();
    let mut groups = BTreeMap::<_, Vec<_>>::new();
    let mut corpus = Corpus::default();
    for t in 1..=steps {
        if let Some(out) = cycle.step(&store, t, t * 3000, Duration::from_secs(t * 3)) {
            groups
                .entry((out.dreaming, out.thought.inferred > 0))
                .or_default()
                .push(out.thought);
        }
    }
    for (group, rows) in groups {
        let mut counts = [[0usize; 10]; 7];
        let mut times = vec![];
        let mut matched = [0; 2];
        for (i, row) in rows.iter().enumerate() {
            let [a, b, c] = row.path.as_slice() else {
                unreachable!()
            };
            let other = &rows[(i + rows.len() / 2) % rows.len()].path;
            let mut ok = [false; 7];
            for (mode, route) in [
                [a, b, c],
                [a, b, c],
                [&other[0], b, c],
                [a, c, b],
                [b, a, c],
                [&other[0], c, b],
                [&other[1], a, c],
            ]
            .into_iter()
            .enumerate()
            {
                let path = route.map(Clone::clone);
                let start = Instant::now();
                let result = index.question(&path, mode != 0);
                times.push(start.elapsed().as_micros());
                let Some(w) = result else { continue };
                assert!(w.contains(&path[0]) && w.contains(&path[2]));
                assert!(store.settled_chain(&w));
                assert!(!store.triplet_counts(&w).contains(&0), "{path:?} {w:?}");
                assert!(store.ending_count(&w) > 0);
                let q = format!("{}?", w.join(" "));
                let p = store.parse(&q);
                let repeated = w.iter().collect::<HashSet<_>>().len() < w.len();
                let structural = p.action.is_some()
                    && p.actor.is_some()
                    && p.question
                    && boundary(&q) == Boundary::Closed;
                let windows = index.supported_windows(&w);
                let pass = structural && windows && !repeated;
                ok[mode] = pass;
                let stats = &mut counts[mode];
                for (total, v) in stats.iter_mut().zip([
                    1,
                    usize::from(w.contains(&path[1])),
                    usize::from(structural),
                    usize::from(repeated),
                    w.len(),
                    usize::from(w.len() > 7),
                    usize::from(w.len() > 12),
                    usize::from(windows),
                    usize::from(pass),
                    usize::from(pass && w.len() > 7),
                ]) {
                    *total += v;
                }
                if pass {
                    corpus.add(&w, (group, mode));
                    if stats[8] <= 6 && matches!(mode, 1 | 3 | 4) {
                        println!("probe {group:?} {mode} {path:?} {q}");
                    }
                }
            }
            matched[0] += usize::from(ok[3] && ok[4]);
            matched[1] += usize::from(ok[5] && ok[6]);
        }
        times.sort_unstable();
        println!(
            "summary {group:?} {} {counts:?} both {matched:?} us p50 {} p95 {} max {}",
            rows.len(),
            times[times.len() / 2],
            times[times.len() * 95 / 100],
            times.last().unwrap()
        );
    }
    for (i, path) in std::env::args().skip(3).enumerate() {
        let text = std::fs::read_to_string(path).unwrap().replace("\r\n", "\n");
        for unit in text.split(if i == 0 { "\n" } else { "\n\n" }) {
            corpus.check(unit);
        }
    }
    println!("copies {:?}", corpus.copies);
}

type Group = ((bool, bool), usize);
#[derive(Default)]
struct Corpus {
    next: BTreeMap<String, Corpus>,
    hits: Vec<Group>,
    copies: BTreeMap<Group, usize>,
}
impl Corpus {
    fn add(&mut self, w: &[String], key: Group) {
        let mut n = self;
        for t in w {
            n = n.next.entry(t.clone()).or_default();
        }
        n.hits.push(key);
    }
    fn check(&mut self, line: &str) {
        let words: Vec<_> = line
            .split(|c: char| !c.is_alphanumeric() && c != '\'' && c != '’')
            .map(|w| w.trim_matches(['\'', '’']).to_lowercase().replace('’', "'"))
            .filter(|w| !w.is_empty())
            .collect();
        for i in 0..words.len() {
            let mut next = &mut self.next;
            for word in &words[i..] {
                let Some(n) = next.get_mut(word) else { break };
                for k in n.hits.drain(..) {
                    *self.copies.entry(k).or_default() += 1;
                }
                next = &mut n.next;
            }
        }
    }
}
