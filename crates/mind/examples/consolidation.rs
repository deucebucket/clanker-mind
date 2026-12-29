//! Isolated #76 experiment. No archive, thought log or writes to the mind.
//! Run with a frozen store, broad.tsv, matching broad output and step count.
//! An optional final "wall" argument spaces checks three seconds apart.
#[path = "consolidation/evidence.rs"]
mod evidence;
use clanker_memory::{IdleCycle, MemoryStore};
use evidence::{Bank, Pair};
use std::collections::BTreeSet;
use std::time::{Duration, Instant};

fn words(text: &str) -> BTreeSet<String> {
    text.split(|c: char| !(c.is_alphanumeric() || c == '\'' || c == '\u{2019}'))
        .map(|w| w.replace('\u{2019}', "'").trim_matches('\'').to_lowercase())
        .filter(|w| !w.is_empty())
        .collect()
}

// Degree-preserving negative control. Never apply corrections to this bank.
fn shuffled(bank: &Bank) -> Bank {
    let mut out = bank.clone();
    let keys: Vec<_> = bank.links.keys().cloned().collect();
    let mut seed = 7877_u64;
    for _ in 0..keys.len() * 4 {
        let mut draw = || {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            &keys[(seed >> 20) as usize % keys.len()]
        };
        let (a, b) = (draw(), draw());
        if !out.links.contains_key(a) || !out.links.contains_key(b) || a.0 == b.1 || b.0 == a.1 {
            continue;
        }
        let one = Pair(a.0.clone(), b.1.clone());
        let two = Pair(b.0.clone(), a.1.clone());
        if out.links.contains_key(&one) || out.links.contains_key(&two) {
            continue;
        }
        let x = out.links.remove(a).unwrap();
        let y = out.links.remove(b).unwrap();
        out.links.insert(one, x);
        out.links.insert(two, y);
    }
    assert_eq!(bank.links.len(), out.links.len());
    out
}

fn choice(scores: &[f64]) -> usize {
    scores
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.total_cmp(b.1))
        .unwrap()
        .0
}

#[derive(Default)]
struct Comparison {
    acted: usize,
    changed: usize,
    gained: usize,
    lost: usize,
    words: i64,
    rows: usize,
    copies_before: usize,
    copies_after: usize,
}
impl Comparison {
    fn count(&mut self, base: &[f64], bonus: &[f64], options: &[&str], prompt: &str) {
        let old = choice(base);
        let next: Vec<_> = base.iter().zip(bonus).map(|(x, y)| x + y).collect();
        let new = choice(&next);
        self.rows += 1;
        self.copies_before += usize::from(options[old].trim() == prompt.trim());
        self.copies_after += usize::from(options[new].trim() == prompt.trim());
        self.acted += usize::from(bonus.iter().any(|x| *x > 0.));
        if old == new {
            return;
        }
        self.changed += 1;
        self.gained += usize::from(new == 0);
        self.lost += usize::from(old == 0);
        self.words += options[new].split_whitespace().count() as i64
            - options[old].split_whitespace().count() as i64;
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().collect();
    if !matches!(args.len(), 5 | 6) {
        return Err("consolidation store broad.tsv matching_scores steps [wall]".into());
    }
    let store = MemoryStore::open(&args[1]).map_err(|e| format!("{e:?}"))?;
    let before = (store.ties(), store.talk_ties());
    let steps: u64 = args[4].parse()?;
    let wall = args.get(5).is_some_and(|x| x == "wall");
    let start = Instant::now();
    let mut cycle = IdleCycle::default();
    let mut control = IdleCycle::default();
    let (mut awake, mut dreams, mut both, mut always) = (
        Bank::default(),
        Bank::default(),
        Bank::default(),
        Bank::default(),
    );
    for tick in 1..=steps {
        let quiet = Duration::from_secs(3 * tick);
        if wall {
            std::thread::sleep(quiet.saturating_sub(start.elapsed()));
        }
        if let Some(out) = cycle.step(&store, tick, 3000 * tick, quiet) {
            if out.dreaming {
                dreams.consider(&out);
            } else {
                awake.consider(&out);
            }
            both.consider(&out);
        }
        if let Some(out) = control.step(&store, tick, 3000 * tick, Duration::ZERO) {
            always.consider(&out);
        }
        if wall && tick % 100 == 0 {
            println!(
                "elapsed={} ticks={tick} associations={} dreams={}",
                start.elapsed().as_secs(),
                both.links.len(),
                dreams.links.len()
            );
        }
    }
    assert_eq!(before, (store.ties(), store.talk_ties()));
    let shuffled = shuffled(&both);
    let banks = [
        ("awake", &awake),
        ("dream", &dreams),
        ("mixed", &both),
        ("no_nap", &always),
        ("shuffled", &shuffled),
    ];
    let mut counts = banks.map(|_| Comparison::default());
    let mut by_length: [[Comparison; 5]; 2] = Default::default();
    let set = std::fs::read_to_string(&args[2])?;
    let base = std::fs::read_to_string(&args[3])?;
    assert_eq!(set.lines().count(), base.lines().count());
    let mut baseline = 0;
    for (row, line) in set.lines().zip(base.lines()) {
        let row: Vec<_> = row.split('\t').collect();
        let scores: Vec<f64> = line
            .split('\t')
            .skip(1)
            .map(|v| v.split_once(';').unwrap().0.parse().unwrap())
            .collect();
        assert_eq!((row.len(), scores.len()), (14, 10));
        baseline += usize::from(choice(&scores) == 0);
        let cue = words(row[3]);
        let options: Vec<_> = row[4..].iter().map(|t| words(t)).collect();
        let length = usize::from(row[3].split_whitespace().count() > 12);
        for (i, ((_, bank), count)) in banks.iter().zip(counts.iter_mut()).enumerate() {
            let bonus: Vec<_> = options
                .iter()
                .map(|opt| bank.influence(&bank.matches(&cue, opt)))
                .collect();
            count.count(&scores, &bonus, &row[4..], row[3]);
            by_length[length][i].count(&scores, &bonus, &row[4..], row[3]);
        }
    }
    println!(
        "ticks={steps} rows={} baseline={baseline} seconds={:.2}",
        set.lines().count(),
        start.elapsed().as_secs_f64()
    );
    for ((name, bank), c) in banks.iter().zip(counts) {
        println!(
            "{name} links={} active={} changed={} gains={} losses={} word_delta={}",
            bank.links.len(),
            c.acted,
            c.changed,
            c.gained,
            c.lost,
            c.words
        );
    }
    for ((name, _), [short, long]) in banks
        .iter()
        .zip((0..5).map(|i| [&by_length[0][i], &by_length[1][i]]))
    {
        for (band, c) in [("up_to_12", short), ("over_12", long)] {
            println!("{name} {band} rows={} active={} changed={} gains={} losses={} word_delta={} exact_input_before={} exact_input_after={}",
                c.rows,c.acted,c.changed,c.gained,c.lost,c.words,c.copies_before,c.copies_after);
        }
    }
    // The correction drill uses controlled labels only, AFTER scoring. Never
    // use a recorded reply as a verdict on the alternatives.
    let original = both.clone();
    let mut corrected = 0;
    for (n, pair) in original.links.keys().take(256).enumerate() {
        let on = BTreeSet::from([pair.clone()]);
        let off = BTreeSet::new();
        let before = both.influence(&on);
        let id = n as u64 + 1;
        let miss = both.review(id, &off, &on).unwrap();
        assert!(miss.after < before && both.review(id, &off, &on).is_none());
        let fix = both.review(id, &on, &off).unwrap();
        assert!(fix.after > before && fix.before == miss.after);
        corrected += 1;
    }
    println!("synthetic_preference_corrections={corrected} (excluded from evaluation)");
    Ok(())
}
