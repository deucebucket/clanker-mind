//! Upper bounds for literal overlap. This never changes the selected line.
use clanker_memory::{IdleCycle, MemoryStore};
use std::{collections::BTreeMap, time::Duration};

fn main() {
    let store = MemoryStore::open(std::env::args().nth(1).expect("weights")).unwrap();
    let mut cycle = IdleCycle::default();
    let mut groups = BTreeMap::new();
    let mut samples = BTreeMap::<_, Vec<_>>::new();
    for tick in 1..=9600 {
        let Some(out) = cycle.step(&store, tick, tick * 3000, Duration::from_secs(tick * 3)) else {
            continue;
        };
        samples
            .entry((out.dreaming, out.thought.inferred > 0))
            .or_default()
            .push((tick, out.thought));
    }
    for (group, rows) in &samples {
        for (index, (tick, thought)) in rows.iter().enumerate() {
            let tick = *tick;
            let mut path = thought.path.clone();
            let [a, b, c] = path.as_slice() else {
                unreachable!()
            };
            let endpoints = [a.clone(), c.clone()];
            let route = [a.clone(), b.clone(), c.clone()];
            let mut seen = [false; 12];
            // Rotate sources within the same stratum, preserving the whole
            // frequency distribution. Keep each draft and endpoint unchanged.
            let control = &rows[(index + rows.len() / 2) % rows.len()].1.path[0];
            let mut mark = |i: usize, line: &[String]| {
                if line.len() < 2 {
                    return;
                }
                seen[i] |= route.iter().filter(|w| line.contains(*w)).count() >= 2;
                seen[i + 1] |= endpoints.iter().all(|w| line.contains(w));
            };
            mark(0, &thought.fragment);
            for j in 0..3 {
                let mut chosen = false;
                for (raw, prefix) in store.idle_probes(&path, tick) {
                    chosen |= prefix == thought.fragment;
                    if j == 0 {
                        mark(2, &prefix);
                        mark(4, &raw);
                    }
                    mark(6, &prefix);
                    if store.ending_count(&prefix) > 0 {
                        mark(8, &prefix);
                    }
                }
                if j == 0 {
                    assert!(chosen || thought.fragment.is_empty());
                }
                path.rotate_left(1);
            }
            let control_hit = |line: &[String]| {
                control != &endpoints[1] && line.contains(control) && line.contains(&endpoints[1])
            };
            seen[10] = control_hit(&thought.fragment);
            seen[11] = store
                .idle_probes(&path, tick)
                .iter()
                .any(|(_, line)| control_hit(line));
            let counts = groups.entry(*group).or_insert([0u32; 13]);
            counts[0] += 1;
            for (counter, hit) in counts[1..].iter_mut().zip(seen) {
                *counter += u32::from(hit);
            }
        }
    }
    println!(
        "paths {} of 9600",
        samples.values().map(Vec::len).sum::<usize>()
    );
    println!("dream inferred paths then pairs (two words, both ends) selected, best of three, before stops, all rotations, rotations with ending, then shifted source both ends selected and best of three");
    for ((dream, inferred), values) in groups {
        println!("{dream} {inferred} {values:?}");
    }
}
