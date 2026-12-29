//! Recreate an idle worker at every boundary of eight simulated hours.
use clanker_memory::{IdleCycle, MemoryStore};
use std::time::Duration;

fn main() {
    let bank = MemoryStore::open(std::env::args().nth(1).expect("weights")).unwrap();
    let mut reference = IdleCycle::default();
    let mut restored = IdleCycle::default();
    let mut changed = [0; 2];
    let mut totals = [0; 2];
    let mut max_size = 0;
    for tick in 1..=9600 {
        let at = tick * 3000;
        let quiet = Duration::from_secs(tick * 3);
        let phase = usize::from(IdleCycle::dreaming(quiet));
        let data = restored.attention(&bank).unwrap();
        max_size = max_size.max(data.len() * 8);
        let bytes: Vec<_> = data.iter().flat_map(|v| v.to_le_bytes()).collect();
        let decoded: Vec<_> = bytes
            .as_chunks::<8>()
            .0
            .iter()
            .map(|b| u64::from_le_bytes(*b))
            .collect();
        restored = IdleCycle::resume_attention(&bank, &decoded, at).unwrap();
        if tick <= 156 {
            for end in 0..data.len() {
                assert!(IdleCycle::resume_attention(&bank, &data[..end], at).is_none());
            }
            let mut bad = data.clone();
            bad.push(0);
            assert!(IdleCycle::resume_attention(&bank, &bad, at).is_none());
            for i in 0..data.len() {
                let mut bad = data.clone();
                bad[i] = u64::MAX;
                assert!(IdleCycle::resume_attention(&bank, &bad, at).is_none());
            }
        }
        let expected = reference.step(&bank, tick, at, quiet);
        assert_eq!(
            restored.step(&bank, tick, at, quiet),
            expected,
            "tick {tick}"
        );
        assert_eq!(restored.attention(&bank), reference.attention(&bank));
        let cold = IdleCycle::default().step(&bank, tick, at, quiet);
        totals[phase] += 1;
        changed[phase] += usize::from(cold != expected);
    }
    assert!(changed.iter().all(|n| *n > 0));
    println!("idle/dream {totals:?}, position-only mismatches {changed:?}, restored mismatches 0, max bytes {max_size}");
}
