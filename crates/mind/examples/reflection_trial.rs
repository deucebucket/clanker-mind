//! Repeated read-only idle trials on a supplied frozen set of weights.
use clanker_memory::MemoryStore;
use std::{collections::HashSet, time::Instant};

fn main() {
    let store = MemoryStore::open(std::env::args().nth(1).expect("weights path")).unwrap();
    let before = (store.ties(), store.talk_ties());
    let mut paths = HashSet::new();
    let mut fragments = HashSet::new();
    let (mut spoken, mut linked, mut inferred) = (0, 0, 0);
    let mut times = Vec::new();
    for tick in 1_800_000_000..1_800_002_000 {
        let start = Instant::now();
        let r = store.reflect(tick);
        times.push(start.elapsed().as_micros());
        assert!(r.checked <= 512 && r.strength.is_finite());
        assert!(r.fragment.len() <= 7);
        if !r.path.is_empty() {
            assert_eq!(r.path.len(), 3);
            linked += 1;
            paths.insert(r.path);
        }
        if !r.fragment.is_empty() {
            spoken += 1;
            fragments.insert(r.fragment);
        }
        inferred += usize::from(r.inferred > 0);
    }
    assert_eq!(before, (store.ties(), store.talk_ties()));
    times.sort_unstable();
    println!("2000 ticks, {linked} paths ({} distinct), {spoken} voiced ({} distinct), {inferred} with indirect support, microseconds p50/p95/max {}/{}/{}",paths.len(),fragments.len(),times[1000],times[1900],times[1999]);
}
