//! Eight simulated hours per condition. No transcripts or weight updates.
use clanker_memory::{IdleCycle, MemoryStore};
use std::{collections::HashSet, time::Duration};

fn run(bank: &MemoryStore, resume: bool) -> (usize, usize, usize, usize) {
    let mut cursor = 0;
    let mut voiced = 0;
    let mut dreams = 0;
    let mut fresh = HashSet::new();
    let mut repeat = 0;
    for _ in 0..32 {
        let mut cycle = IdleCycle::default();
        let mut tick = if resume { cursor } else { 0 };
        let mut within = HashSet::new();
        for n in 1..=300 {
            tick += 1;
            let Some(out) = cycle.step(bank, tick, tick * 3000, Duration::from_secs(n * 3)) else {
                continue;
            };
            cursor = tick;
            dreams += usize::from(out.dreaming);
            let fragment = out.thought.fragment;
            if !fragment.is_empty() {
                voiced += 1;
                repeat += usize::from(!within.insert(fragment.clone()));
                fresh.insert(fragment);
            }
        }
    }
    (voiced, fresh.len(), repeat, dreams)
}

fn main() {
    let bank = MemoryStore::open(std::env::args().nth(1).expect("weights")).unwrap();
    let before = (bank.ties(), bank.talk_ties());
    for resume in [false, true] {
        let (voiced, distinct, repeat, dreams) = run(&bank, resume);
        println!("resume {resume} voiced {voiced} distinct {distinct} repeats_within_sessions {repeat} dream_paths {dreams}");
        assert!(dreams > 0 && voiced > 0);
        assert_eq!(before, (bank.ties(), bank.talk_ties()));
    }
}
