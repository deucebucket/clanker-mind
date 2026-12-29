//! Read public cue paths only, emit comparison data for a disposable pipe.
//! No rating, training or production calls.
use clanker_memory::MemoryStore;
use std::{
    io::{self, BufRead},
    time::Instant,
};
fn main() {
    let store = MemoryStore::open(std::env::args().nth(1).unwrap()).unwrap();
    if std::env::var_os("PROBE_OPENINGS").is_some() {
        eprintln!("crossed, alphabetic, attempts, walks, voiced, all triples, actor+action, productive tokens: {:?}", store.probe_openings(32));
        return;
    }
    if std::env::var_os("OPENING_AUDIT").is_some() {
        eprintln!("opening audit {:?}", store.opening_audit());
        return;
    }
    let audit = std::env::var_os("CHECK_WALKS").is_some();
    let budget = std::env::var("WORK_BUDGET")
        .ok()
        .map(|s| s.parse::<usize>().unwrap());
    assert!(!audit || budget.is_none());
    let position = std::env::var_os("POSITION_TRIAL").map(|_| {
        assert!(!audit && budget.is_none());
        eprintln!(
            "slots {} audit {:?}",
            store.idle_slots(),
            store.opening_audit()
        );
        [false, true].map(|openings| store.position_trial(openings, 4096))
    });
    let mut timing = [vec![], vec![]];
    for (idx, line) in io::stdin().lock().lines().enumerate() {
        let row = line.unwrap();
        let Some(cues) = row.split('\t').nth(3) else {
            continue;
        };
        let path: Vec<_> = cues.split_whitespace().map(str::to_owned).collect();
        if path.len() != 3 {
            continue;
        }
        for rep in 0..4 {
            let index = (idx * 4 + rep) as u64;
            let tick = if audit {
                index.wrapping_mul(0x9e37_79b9_7f4a_7c15)
            } else {
                index
            };
            for arm in [rep % 2, 1 - rep % 2] {
                let start = Instant::now();
                let mut untrimmed = None;
                let w = if let Some(ref trial) = position {
                    let (w, raw) = trial[arm](&path, tick);
                    untrimmed = Some(raw);
                    w
                } else if let Some(limit) = budget {
                    if arm == 0 {
                        store.local_winner(&path, tick)
                    } else {
                        store.budget_winner(&path, tick, limit)
                    }
                } else if arm == 0 {
                    store.idle_winner(&path, tick)
                } else {
                    store.local_winner(&path, tick)
                };
                timing[arm].push(start.elapsed().as_micros());
                let gap = store.triplet_counts(&w).contains(&0);
                let ends = store.ending_count(&w) >= 2;
                let both = w.contains(&path[0]) && w.contains(&path[2]);
                if audit || untrimmed.is_some() {
                    let walks =
                        untrimmed.unwrap_or_else(|| store.raw_idle_walks(&path, tick, arm == 1));
                    let raw = walks.map(|v| v.join(" ")).join("|");
                    println!(
                        "{index}\t{arm}\t{gap}\t{ends}\t{both}\t{}\t{raw}",
                        w.join(" ")
                    );
                } else {
                    println!("{index}\t{arm}\t{gap}\t{ends}\t{both}\t{}", w.join(" "));
                }
            }
        }
    }
    for mut t in timing {
        t.sort_unstable();
        eprintln!(
            "n {} median {} p99 {} max {} us",
            t.len(),
            t[t.len() / 2],
            t[t.len() * 99 / 100],
            t.last().unwrap()
        );
    }
}
