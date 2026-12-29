//! What is learned survives restarts, crashes and damage, exactly.

use std::fs;
use std::path::{Path, PathBuf};

use clanker_dynamics::Params;
use clanker_memory::{Cue, MemoryStore, OpenError, Subject};
use clanker_testkit::SplitMix64;
use clanker_vadugwi::{Class, Phase, Reading, Sorted, Vadugwi};

const WORDS: [&str; 24] = [
    "wood", "statue", "shop", "river", "boat", "storm", "garden", "rose", "winter", "stove",
    "letter", "sister", "train", "city", "music", "guitar", "bread", "oven", "horse", "field",
    "doctor", "fever", "window", "rain",
];

fn fresh(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir.join("mind.words")
}

fn open(path: &Path) -> MemoryStore {
    let mut store = MemoryStore::open(path).unwrap();
    store.flush_each_write(false);
    store
}

/// A made-up sentence with a reading for every word.
fn sentence(rng: &mut SplitMix64) -> (String, Reading) {
    let n = 3 + rng.below(6) as usize;
    let words: Vec<&str> = (0..n)
        .map(|_| WORDS[rng.below(WORDS.len() as u64) as usize])
        .collect();
    let sorted = words
        .iter()
        .map(|w| Sorted {
            word: (*w).to_owned(),
            class: Class::ALL[rng.below(27) as usize],
            phase: Phase::ALL[w.len() % 3],
        })
        .collect();
    let reading = Reading {
        felt: Vadugwi::from_bytes(rng.next_bytes7()),
        words: sorted,
    };
    (format!("the {}.", words.join(" ")), reading)
}

/// Everything the store will tell about what it holds.
fn told(store: &MemoryStore) -> String {
    let mut out = format!(
        "{} {:?} {}\n",
        store.len(),
        store.ties(),
        store.understood()
    );
    for word in WORDS {
        out += &format!(
            "{:?}\n{:?}\n",
            store.entry(word),
            store.links(word, None, 30)
        );
    }
    for who in store.people() {
        out += &format!(
            "{who} {} {:?}\n",
            store.remarks_by(who),
            store.about(who, 9)
        );
        for text in ["the wood and the river", "is it a letter?", "rain"] {
            let cue = Cue {
                text,
                felt: Vadugwi::NEUTRAL,
                earlier: None,
                subject: &Subject::default(),
                state: Vadugwi::NEUTRAL,
                target: Vadugwi::NEUTRAL,
            };
            let recalled = store.recall(who, &cue, 9, &Params::default());
            out += &format!("{recalled:?}\n{:?}\n", store.speak(&cue, &recalled, 5));
        }
    }
    out
}

/// The same with every fraction cut to nine places. Saving numbers the
/// words anew, and sums taken in another order can differ in the last digit.
fn rounded(told: &str) -> String {
    let number = |c: char| c.is_ascii_digit() || matches!(c, '.' | '-' | 'e');
    let mut out = String::new();
    for part in told.split_inclusive(|c| !number(c)) {
        let digits = part.trim_end_matches(|c| !number(c));
        match digits.parse::<f64>() {
            Ok(x) if digits.contains('.') => out += &format!("{x:.9}{}", &part[digits.len()..]),
            _ => out += part,
        }
    }
    out
}

/// Teach `turns` turns of three people, reopening whenever `reopen` says to
/// and settling whenever `settle` does.
fn teach(
    path: &Path,
    turns: u64,
    reopen: impl Fn(u64) -> bool,
    settle: impl Fn(u64) -> bool,
) -> MemoryStore {
    let mut rng = SplitMix64::new(0x570);
    let mut store = open(path);
    for n in 0..turns {
        let who = ["ana", "brian", "chidi"][(n % 3) as usize];
        let (before, felt) = sentence(&mut rng);
        let (text, reading) = sentence(&mut rng);
        let after = Vadugwi::from_bytes(rng.next_bytes7());
        let said = (before.as_str(), felt.felt);
        store
            .hear(who, Some(&before), Some(said), &text, &reading, after)
            .unwrap();
        if settle(n) {
            store.settle().unwrap();
        }
        if reopen(n) {
            drop(store);
            store = open(path);
        }
    }
    store
}

/// 1,500 turns learned in one sitting, or with a restart after every 37th,
/// or settled every 101st and restarted every 53rd, leave the same mind.
#[test]
fn restarts_and_settling_change_nothing() {
    let whole = teach(&fresh("whole"), 1500, |_| false, |_| false);
    let expected = told(&whole);
    assert!(expected.len() > 20_000);
    let restarted = teach(&fresh("restarted"), 1500, |n| n % 37 == 0, |_| false);
    assert_eq!(rounded(&told(&restarted)), rounded(&expected));
    let settled = teach(&fresh("settled"), 1500, |n| n % 53 == 0, |n| n % 101 == 0);
    assert_eq!(rounded(&told(&settled)), rounded(&expected));
}

/// The machine dies after the settled file is written but before the fresh
/// one is cleared. Nothing is counted twice.
#[test]
fn a_crash_while_settling_counts_nothing_twice() {
    let path = fresh("crash");
    let mut store = teach(&path, 300, |_| false, |n| n == 150);
    let expected = told(&store);
    let left = path.with_extension("fresh");
    let before = fs::read(&left).unwrap();
    store.settle().unwrap();
    drop(store);
    fs::write(&left, before).unwrap();
    assert_eq!(told(&open(&path)), expected);
}

/// Any single flipped bit and any cut in either file is refused, never
/// read as something else and never a panic.
#[test]
fn damage_is_refused() {
    let path = fresh("damage");
    drop(teach(&path, 60, |_| false, |n| n == 30));
    let mut rng = SplitMix64::new(0xDA);
    for file in [path.clone(), path.with_extension("fresh")] {
        let good = fs::read(&file).unwrap();
        for n in 0..1500 {
            let mut bad = good.clone();
            let at = rng.below(good.len() as u64) as usize;
            if n % 3 == 0 {
                bad.truncate(at);
            } else {
                bad[at] ^= 1 << rng.below(8);
            }
            fs::write(&file, &bad).unwrap();
            assert!(
                matches!(MemoryStore::open(&path), Err(OpenError::Damaged(_))),
                "{file:?} damaged at {at} was accepted"
            );
        }
        fs::write(&file, good).unwrap();
    }
    MemoryStore::open(&path).unwrap();
}

#[test]
fn local_idle_windows_ignore_unsettled_edges_and_follow_confirmed_changes() {
    let file = fresh("local-idle-window");
    let mut store = open(&file);
    let read = Reading {
        felt: Vadugwi::from_bytes([128; 7]),
        words: vec![],
    };
    let word = |i: usize| {
        format!(
            "leaf{}{}",
            (b'a' + (i / 26) as u8) as char,
            (b'a' + (i % 26) as u8) as char
        )
    };
    // Existing, low-ID alternatives exercise crowding at constant vocabulary.
    for i in 0..96 {
        for _ in 0..24 {
            store.read(&format!("We found {} nearby.", word(i)), &read);
        }
    }
    for i in 48..96 {
        for _ in 0..24 {
            store.read(&format!("Water carries {} downstream.", word(i)), &read);
        }
    }
    store.settle().unwrap();
    let paths = [
        ["water", "carries"],
        ["unknown", "carries"],
        ["water", "unknown"],
    ]
    .map(|p| p.map(String::from));
    let sample = |s: &MemoryStore| {
        paths
            .iter()
            .flat_map(|p| (0..256).map(move |tick| s.local_winner(p, tick)))
            .collect::<Vec<_>>()
    };
    let before = sample(&store);
    assert!(
        before
            .iter()
            .collect::<std::collections::HashSet<_>>()
            .len()
            > 12
    );
    let size = store.idle_slots();
    for i in 0..48 {
        store
            .hear(
                "speaker",
                None,
                None,
                &format!("Water carries {} downstream.", word(i)),
                &read,
                read.felt,
            )
            .unwrap();
    }
    assert_eq!(size, store.idle_slots());
    assert_eq!(before, sample(&store));
    for i in 96..160 {
        store
            .hear(
                "speaker",
                None,
                None,
                &format!("Water carries {} downstream.", word(i)),
                &read,
                read.felt,
            )
            .unwrap();
    }
    for _ in 0..96 {
        store
            .hear(
                "speaker",
                None,
                None,
                "Water carries unknown debris downstream.",
                &read,
                read.felt,
            )
            .unwrap();
    }
    assert!(store.idle_slots() > size + 60);
    assert_eq!(before, sample(&store));
    drop(store);
    let mut store = open(&file);
    assert_eq!(before, sample(&store));
    store.settle().unwrap();
    let promoted = sample(&store);
    assert!(promoted[..256]
        .iter()
        .any(|w| w.iter().any(|t| t == "unknown")));
    assert_ne!(before, promoted);
    drop(store);
    let mut store = open(&file);
    assert_eq!(promoted, sample(&store));
    store.read("Unrelated stars sparkle brightly.", &read);
    store.settle().unwrap();
    assert_eq!(promoted, sample(&store));
}

#[test]
fn position_trials_follow_settled_exposure_without_counting_private_openings() {
    let read = Reading {
        felt: Vadugwi::NEUTRAL,
        words: vec![],
    };
    let paths = [
        "clouds", "birds", "trains", "sparrows", "oranges", "someone",
    ]
    .map(|w| [w.to_owned()]);
    let sample = |s: &MemoryStore| {
        let control = s.position_trial(false, 4096);
        let trial = s.position_trial(true, 4096);
        let mut rows = Vec::new();
        for path in &paths {
            for tick in 0..64 {
                let old = control(path, tick);
                assert_eq!(old.0, s.budget_winner(path, tick, 4096));
                rows.push((old, trial(path, tick)));
            }
        }
        rows
    };
    for exposures in [0, 1, 19, 20, 21, 32] {
        let file = fresh(&format!("position-{exposures}"));
        let mut s = open(&file);
        for _ in 0..32 {
            s.read("We gather nearby.", &read);
        }
        for _ in 0..exposures {
            for w in ["Clouds", "Birds", "Trains", "Sparrows"] {
                s.read(&format!("{w} gather nearby."), &read);
            }
        }
        s.settle().unwrap();
        let before = sample(&s);
        for (i, (old, new)) in before.iter().enumerate() {
            assert!(old.0.is_empty());
            if exposures >= 20 && i < 4 * 64 {
                assert_eq!(new.0, [paths[i / 64][0].as_str(), "gather", "nearby"]);
            } else {
                assert!(new.0.is_empty());
            }
        }
        for _ in 0..24 {
            for msg in [
                "Clouds gather nearby.",
                "Birds gather nearby.",
                "Oranges gather nearby.",
                "Someone gathers oranges.",
                "Trains gather elsewhere. Sparrows gather here.",
            ] {
                s.hear("visitor", None, None, msg, &read, read.felt)
                    .unwrap();
            }
        }
        assert_eq!(before, sample(&s));
        drop(s);
        let s = open(&file);
        assert_eq!(before, sample(&s));
    }
}

#[test]
fn isolated_routes_change_only_after_confirmed_graph_updates() {
    use clanker_memory::{IdleCycle, Origin, RouteTrial};
    use std::time::Duration;
    let file = fresh("settled-routes");
    let mut store = open(&file);
    let topics = [
        "garden roses spring",
        "garden flowers spring",
        "rivers mountains stone",
        "roads mountains stone",
        "guitar music piano",
        "coffee dinner bread",
    ];
    for _ in 0..40 {
        for topic in topics {
            store.overhear_talk(&mut Subject::default(), topic);
        }
    }
    store.settle().unwrap();
    drop(store);
    let sample = |trial: &RouteTrial, isolated, recent| {
        let mut cycle = IdleCycle::default();
        (1..=640)
            .map(|t| {
                if t % 83 == 0 {
                    cycle = IdleCycle::default();
                }
                trial.step(
                    &mut cycle,
                    t,
                    Duration::from_secs((t % 83) * 3),
                    recent,
                    isolated,
                )
            })
            .collect::<Vec<_>>()
    };
    let mut trial = RouteTrial::open(&file).unwrap();
    let base = sample(&trial, false, false);
    assert!(base.iter().flatten().count() > 200);
    assert_eq!(base, sample(&trial, true, false));
    for _ in 0..40 {
        trial.observe("garden mountains music roads");
    }
    assert_ne!(base, sample(&trial, false, false));
    assert_eq!(base, sample(&trial, true, false));
    for i in 0..96 {
        trial.observe(&format!(
            "garden quorvexprivate{}{}",
            (b'a' + i / 26) as char,
            (b'a' + i % 26) as char
        ));
    }
    assert_eq!(base, sample(&trial, true, false));
    let dreamed = sample(&trial, true, true);
    assert!(dreamed.iter().flatten().any(|v| v.origin == Origin::Recent));
    for (a, b) in base.iter().zip(&dreamed) {
        if a != b {
            assert!(a.iter().chain(b).all(|v| v.dreaming));
        }
    }
    // Handoffs must preserve public continuity but never import attention
    // from another lane. Exercise interruptions in both waking and nap phases.
    let mut private = IdleCycle::default();
    let mut public = IdleCycle::default();
    let mut resumed = IdleCycle::default();
    for tick in 1..=640 {
        let at = tick * 3000;
        let quiet = Duration::from_millis(at);
        trial.step(&mut private, tick, quiet, true, false);
        let checkpoint = private.attention(trial.memory()).unwrap();
        assert_eq!(checkpoint[0], 1);
        let mut switched = IdleCycle::resume_attention(trial.memory(), &checkpoint, at).unwrap();
        assert_eq!(
            trial.public_step(&mut switched, tick, at, quiet),
            trial.public_step(&mut IdleCycle::default(), tick, at, quiet)
        );
        let event = trial.public_step(&mut public, tick, at, quiet);
        assert_eq!(event, trial.public_step(&mut resumed, tick, at, quiet));
        let checkpoint = public.attention(trial.memory()).unwrap();
        assert_eq!(checkpoint[0], 2);
        resumed = IdleCycle::resume_attention(trial.memory(), &checkpoint, at).unwrap();
        let mut switched = IdleCycle::resume_attention(trial.memory(), &checkpoint, at).unwrap();
        assert_eq!(
            trial.step(&mut switched, tick, quiet, true, false),
            trial.step(&mut IdleCycle::default(), tick, quiet, true, false)
        );
    }
    drop(trial);
    let mut store = open(&file);
    for _ in 0..40 {
        store.follow_talk(&mut Subject::default(), "garden mountains music roads");
    }
    store.exclude_chat_examples();
    let read = Reading {
        felt: Vadugwi::NEUTRAL,
        words: vec![],
    };
    store
        .hear(
            "visitor",
            None,
            None,
            "The garden is quiet.",
            &read,
            read.felt,
        )
        .unwrap();
    drop(store);
    assert_eq!(base, sample(&RouteTrial::open(&file).unwrap(), true, false));
    let mut store = open(&file);
    store.settle().unwrap();
    drop(store);
    let changed = RouteTrial::open(&file).unwrap();
    assert_ne!(base, sample(&changed, true, false));
    assert_eq!(
        sample(&changed, false, false),
        sample(&changed, true, false)
    );
}
