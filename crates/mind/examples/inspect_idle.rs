//! Reproduce the three walks of a supplied public path and tick on a frozen
//! development store. Optional public log comparison uses wording only for scoring.
use clanker_memory::MemoryStore;
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if let [file, first, start_ms] = args.as_slice() {
        return audit(
            &MemoryStore::open(file).unwrap(),
            first.parse().unwrap(),
            start_ms.parse().unwrap(),
        );
    }
    let [file, tick, a, b, c] = args.as_slice() else {
        panic!("weights tick source via end")
    };
    let store = MemoryStore::open(file).unwrap();
    let path = [a.clone(), b.clone(), c.clone()];
    for (raw, prefix) in store.idle_probes(&path, tick.parse().unwrap()) {
        println!(
            "walk {raw:?} chosen stopping point {prefix:?} triples {:?} endings {}",
            store.triplet_counts(&prefix),
            store.ending_count(&prefix)
        );
    }
}

// Compare identical public cues in separate runs. No feedback or writes.
// Journal rows are used for scoring only, never as a source of candidates.
fn audit(store: &MemoryStore, first: u64, start_ms: u64) {
    use std::io::{self, BufRead};
    eprintln!("{}", store.idle_slots());
    let slots = std::env::var("CONTROL_SLOTS")
        .ok()
        .map(|x| x.parse::<usize>().unwrap())
        .unwrap_or(store.idle_slots());
    for row in io::stdin().lock().lines() {
        let row = row.unwrap();
        let fields = row.split('\t').collect::<Vec<_>>();
        if fields.len() < 14 || fields[4].is_empty() {
            continue;
        }
        let at: u64 = fields[0].parse().unwrap();
        let elapsed = at.checked_sub(start_ms).unwrap();
        let tick = first + (elapsed + 1500) / 3000;
        let path = fields[3]
            .split_whitespace()
            .map(str::to_owned)
            .collect::<Vec<_>>();
        if path.len() != 3 {
            continue;
        }
        let probes = store.idle_probes(&path, tick);
        let winner = store.idle_winner(&path, tick);
        let matched = winner.join(" ") == fields[4];
        let gap = store.triplet_counts(&winner).contains(&0);
        let alternative = probes.iter().any(|(_, w)| {
            w.len() >= 3 && store.ending_count(w) >= 2 && !store.triplet_counts(w).contains(&0)
        });
        let control = store.span_control(&path, tick, slots);
        if slots == store.idle_slots() {
            assert_eq!(control, winner);
        }
        println!(
            "{at} {tick} {matched} {gap} {alternative} {} {}",
            control.join(" ") == fields[4],
            control == winner
        );
    }
}
