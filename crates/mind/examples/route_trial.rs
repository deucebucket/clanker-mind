//! Compare actual idle scheduling before and after fresh data. Discard wording.
use clanker_memory::{IdleCycle, Origin, RouteTrial};
use std::time::Duration;

#[derive(PartialEq)]
struct Route {
    path: Vec<String>,
    origin: Origin,
    links: [u32; 2],
    strength: u64,
    inferred: usize,
    checked: usize,
}

fn run(store: &RouteTrial, recent: bool, isolated: bool) -> Vec<Option<Route>> {
    let mut cycle = IdleCycle::default();
    (1..=9600)
        .map(|t| {
            let out = store.step(&mut cycle, t, Duration::from_secs(t * 3), recent, isolated)?;
            assert!(!out.links.contains(&0));
            let r = out.thought;
            assert!(!r
                .path
                .iter()
                .chain(&r.fragment)
                .any(|w| w.starts_with("quorvexprivate")));
            Some(Route {
                path: r.path,
                origin: out.origin,
                links: out.links,
                strength: r.strength.to_bits(),
                inferred: r.inferred,
                checked: r.checked,
            })
        })
        .collect()
}

fn compare(label: &str, a: &[Option<Route>], b: &[Option<Route>]) {
    assert_eq!(a.len(), b.len());
    let mut counts = [[0usize; 7]; 2];
    for (i, (x, y)) in a.iter().zip(b).enumerate() {
        let nap = IdleCycle::dreaming(Duration::from_secs((i as u64 + 1) * 3));
        let c = &mut counts[nap as usize];
        c[0] += 1;
        c[1] += usize::from(x.is_some());
        c[2] += usize::from(y.is_some());
        c[3] += usize::from(y.as_ref().is_some_and(|r| r.origin == Origin::Recent));
        c[4] += usize::from(x.as_ref().map(|r| &r.path) != y.as_ref().map(|r| &r.path));
        c[5] += usize::from(x != y);
        c[6] += usize::from(
            matches!((x,y),(Some(l),Some(r)) if l.path==r.path && l.strength!=r.strength),
        );
    }
    println!("{label} awake/dream ticks, base, other, recent, path changes, any changes, same path new strength {counts:?}");
}

fn main() {
    let args: Vec<_> = std::env::args().collect();
    let mut settled = RouteTrial::open(&args[1]).unwrap();
    let baseline = run(&settled, true, false);
    for i in 0..64 {
        // No writes. Each private marker is new and unconnected.
        settled.observe(&format!(
            "quorvexprivate{}{}.",
            (b'a' + i / 26) as char,
            (b'a' + i % 26) as char
        ));
    }
    compare("unrelated", &baseline, &run(&settled, false, false));
    let clean = run(&settled, false, true);
    compare("isolated unrelated", &baseline, &clean);
    assert!(clean == baseline);
    drop(settled);
    let overlay = RouteTrial::open(&args[2]).unwrap();
    let without = run(&overlay, false, false);
    let with = run(&overlay, true, false);
    compare("overlay without recent seeds", &baseline, &without);
    compare("overlay with recent seeds", &baseline, &with);
    compare("seed effect only", &without, &with);
    let isolated = run(&overlay, false, true);
    compare("isolated overlay", &baseline, &isolated);
    assert!(isolated == baseline);
    compare(
        "isolated deliberate dreams",
        &baseline,
        &run(&overlay, true, true),
    );
}
