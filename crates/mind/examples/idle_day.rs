//! Compare the old sampler to a simulated day of connected thought. Read only.
//! Reports aggregates, never saves a thought or any transcript.
use clanker_memory::{IdleCycle, MemoryStore, Origin};
use std::{
    collections::HashSet,
    time::{Duration, Instant},
};
fn main() {
    let mut store = MemoryStore::open(std::env::args().nth(1).expect("weights")).unwrap();
    if std::env::args().nth(2).as_deref() == Some("reinforced") {
        // Identical evidence in RAM across runs. The unusual token must
        // never reach the public output, even after dozens of repetitions.
        for _ in 0..50 {
            store.follow_talk(
                &mut clanker_memory::Subject::default(),
                "azqprivatezq weather family garden school library music",
            );
        }
    }
    let before = (store.ties(), store.talk_ties());
    let mut cycle = IdleCycle::default();
    let mut replay = IdleCycle::default();
    let mut seen = HashSet::new();
    let mut trail = std::collections::VecDeque::<(u64, String)>::new();
    let mut prev = None;
    let mut times = Vec::new();
    let (
        mut paths,
        mut voiced,
        mut threads,
        mut dreams,
        mut recent,
        mut grounded,
        mut base_grounded,
        mut base_voiced,
        mut base_on_path,
        mut base_chain,
    ) = (0, 0, 0, 0, 0, 0, 0, 0, 0, 0);
    let mut repeats = 0;
    let mut stops = 0;
    let mut triples = 0;
    let mut sizes = [0; 8];
    let mut started = 0;
    let mut max_run = 0;
    let mut current_run = 0;
    let mut total_checks = 0;
    let mut sleep_checks = 0;
    let mut sleep_ticks = 0;
    for n in 1..=28_800 {
        let tick = n;
        let at = n * 3000;
        let quiet = Duration::from_millis(at);
        sleep_ticks += usize::from(IdleCycle::dreaming(quiet));
        if n <= 2000 {
            let base = store.reflect(tick);
            let on_path = base.fragment.iter().any(|w| base.path.contains(w));
            let chain = base.fragment.len() >= 2 && store.settled_chain(&base.fragment);
            base_voiced += usize::from(!base.fragment.is_empty());
            base_on_path += usize::from(on_path);
            base_chain += usize::from(chain);
            base_grounded += usize::from(chain && on_path);
        }
        let start = Instant::now();
        let step = cycle.step(&store, tick, at, quiet);
        times.push(start.elapsed().as_micros());
        assert_eq!(
            step,
            replay.step(&store, tick, at, quiet),
            "determinism at tick {tick}"
        );
        let Some(out) = step else { continue };
        let r = &out.thought;
        paths += 1;
        assert!(r
            .path
            .iter()
            .chain(&r.fragment)
            .all(|w| w != "azqprivatezq"));
        assert_eq!(r.path.len(), 3);
        assert!(r.checked <= 512 && r.checked > 0 && r.strength.is_finite());
        assert!(out.links.iter().all(|n| *n > 0));
        assert!(r.path.iter().collect::<HashSet<_>>().len() == 3);
        assert_eq!(out.dreaming, IdleCycle::dreaming(quiet));
        assert_eq!(
            out.dreaming,
            matches!(out.origin, Origin::Recent | Origin::Revisit)
        );
        total_checks += r.checked;
        if out.dreaming {
            dreams += 1;
            assert!(r.checked <= 64);
            sleep_checks += r.checked;
        }
        match out.origin {
            Origin::Thread => {
                threads += 1;
                assert_eq!(prev, Some((out.prior_at, r.path[0].clone())));
                current_run += 1;
            }
            Origin::Revisit => assert!(trail.contains(&(out.prior_at, r.path[0].clone()))),
            Origin::Recent => recent += 1,
            Origin::Explore => {
                started += 1;
                current_run = 1;
            }
        }
        max_run = max_run.max(current_run);
        if !out.dreaming {
            trail.push_back((at, r.path[1].clone()));
            if trail.len() > 16 {
                trail.pop_front();
            }
        }
        prev = Some((at, r.path[2].clone()));
        sizes[r.fragment.len()] += 1;
        if !r.fragment.is_empty() {
            voiced += 1;
            triples += usize::from(store.supported_triplets(&r.fragment));
            stops += usize::from(store.ending_count(&r.fragment) >= 2);
            assert!(out.grounded() && store.settled_chain(&r.fragment));
            assert!(r.fragment.windows(2).all(|pair| pair[0] != pair[1]));
            repeats += usize::from(!seen.insert(r.fragment.clone()));
            if n <= 2000 {
                grounded += 1;
            }
        }
    }
    assert_eq!(before, (store.ties(), store.talk_ties()));
    times.sort_unstable();
    println!("first 2000 baseline voiced {base_voiced}, path overlap {base_on_path}, pair chain {base_chain}, both {base_grounded}; new both {grounded}");
    println!("28800 checks, {paths} paths, {voiced} voiced, {repeats} duplicate fragments, stops {stops}, all triples {triples}, sizes {sizes:?}, {started} new, {threads} continued, longest {max_run}, {dreams} dreams ({recent} recent) from {sleep_ticks} nap checks");
    println!("edges {total_checks} of which {sleep_checks} in naps, p50/p95/p99/max {} {} {} {} us, total {} us",times[14400],times[27360],times[28512],times[28799],times.iter().sum::<u128>());
}
