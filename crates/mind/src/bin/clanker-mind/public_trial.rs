//! Offline journal comparison. Use only disposable bank copies in a private directory.
use super::{attention, cursor, thoughts, Activity, ReflectionSample};
use clanker_memory::{IdleCycle, MemoryStore, Origin, RouteTrial, Subject};
use clanker_vadugwi::{Reading, Vadugwi};
use std::{
    fs,
    path::Path,
    time::{Duration, Instant},
};

fn pages(file: &Path, expected: usize) -> Vec<String> {
    let mut result = Vec::new();
    let mut before = None;
    let mut count = 0;
    loop {
        let page = thoughts::page(file, before).unwrap();
        count += page.matches("{\"at\":").count();
        let next = page.rsplit_once(':').unwrap().1.trim_end_matches('}');
        if next == "null" {
            result.push(page);
            break;
        }
        let offset = next.parse::<u64>().unwrap();
        assert!(before.is_none_or(|last| offset < last));
        before = Some(offset);
        result.push(page);
    }
    assert_eq!(count, expected);
    result
}

fn simulate(path: &Path, restart: bool, public: bool, steps: u64) -> Vec<String> {
    let journal = path.with_extension("thoughts");
    let position = path.with_extension("cursor");
    let attention_file = path.with_extension("attention");
    assert!(!journal.exists() && !position.exists() && !attention_file.exists());
    let mut bank = RouteTrial::open(path).unwrap();
    let mut cycle = IdleCycle::default();
    let mut timing = vec![];
    let (mut count, mut dreams, mut voiced, mut interruptions) = (0, 0, 0, 0);
    let mut quiet = Duration::ZERO;
    for tick in 1..=steps {
        let at = tick * 3000;
        // A chat supersedes any pending attention. Keep the search position.
        if tick % 389 == 0 {
            cycle = IdleCycle::default();
            quiet = Duration::ZERO;
            interruptions += 1;
        }
        quiet += Duration::from_secs(3);
        let start = Instant::now();
        let output = if public {
            bank.public_step(&mut cycle, tick, at, quiet)
        } else {
            cycle.step(bank.memory(), tick, at, quiet)
        };
        timing.push(start.elapsed().as_micros());
        if let Some(out) = output {
            count += 1;
            dreams += usize::from(out.dreaming);
            if public {
                assert_ne!(out.origin, Origin::Recent);
            }
            let w = &out.thought.fragment;
            let endings = bank.memory().ending_count(w);
            if !w.is_empty() {
                voiced += 1;
                assert!(out.grounded());
                if public {
                    assert!(endings >= 2);
                }
            }
            assert!(!out
                .thought
                .path
                .iter()
                .chain(w)
                .any(|s| s.starts_with("quorvex")));
            let sample = ReflectionSample {
                recorded: at,
                tick,
                at: Instant::now(),
                version: "trial".into(),
                output: Activity::Association(out, endings),
            };
            thoughts::append(&journal, at, &sample).unwrap();
        }
        // Restart during a dream with no access to previous output.
        if restart && tick == steps / 2 + 20 {
            assert!(IdleCycle::dreaming(quiet));
            let id = attention::bank(path).unwrap();
            cursor::save(&position, tick).unwrap();
            let cues = cycle.attention(bank.memory()).unwrap();
            let tmp = attention::write_checkpoint(&attention_file, id, tick, quiet, cues).unwrap();
            fs::rename(tmp, &attention_file).unwrap();
            drop(bank);
            bank = RouteTrial::open(path).unwrap();
            let saved = cursor::load(&position).unwrap();
            assert_eq!(saved, tick);
            (cycle, quiet) = attention::load(
                &attention_file,
                attention::bank(path),
                saved,
                bank.memory(),
                at,
            )
            .unwrap();
        }
    }
    drop(bank);
    timing.sort_unstable();
    eprintln!("public={public} restart={restart} events={count} dreams={dreams} voiced={voiced} interruptions={interruptions} median/p99_us={}/{}",timing[timing.len()/2],timing[timing.len()*99/100]);
    assert!(count > steps / 2 && dreams > 0 && voiced > steps / 2);
    let result = pages(&journal, count as usize);
    fs::remove_file(journal).unwrap();
    if restart {
        fs::remove_file(position).unwrap();
        fs::remove_file(attention_file).unwrap();
    }
    result
}

#[test]
#[ignore = "needs isolated test system fixtures"]
fn compare_public_journal() {
    let tmp = std::env::var("PUBLIC_TRIAL").unwrap();
    let root = Path::new(&tmp);
    let clean = root.join("baseline.words");
    let overlay = root.join("overlay.words");
    let steps = 9600;
    if std::env::var_os("TOPIC_FIXTURE").is_some() {
        // Populate only topic links on a disposable copy. No word order or
        // answers are trained. The unmodified small bank has zero routes.
        assert!(clean.symlink_metadata().unwrap().is_file() && !overlay.exists());
        let mut store = MemoryStore::open(&clean).unwrap();
        assert_eq!(store.talk_ties(), 0);
        for _ in 0..32 {
            for group in [
                [
                    "My sister likes music.",
                    "She plays the piano every morning.",
                ],
                [
                    "My brother loves music.",
                    "He plays the guitar every night.",
                ],
                ["My sister loves coffee.", "She reads books in the garden."],
                ["We grow flowers in our garden.", "My mother loves roses."],
                ["We went to the beach.", "Our dog likes the water."],
                ["My friends love sports.", "We play football after school."],
                [
                    "Our children like animals.",
                    "They visit the park every weekend.",
                ],
                [
                    "I enjoy cooking dinner.",
                    "My family loves chicken and rice.",
                ],
                [
                    "My father works in the city.",
                    "He takes the train to work.",
                ],
                [
                    "Our neighbors have a dog.",
                    "They take long walks by the river.",
                ],
                ["My friends enjoy reading.", "They meet at the library."],
                [
                    "My brother enjoys cooking.",
                    "He makes coffee every morning.",
                ],
            ] {
                let mut subject = Subject::default();
                for line in group {
                    store.overhear_talk(&mut subject, line);
                }
            }
        }
        store.settle().unwrap();
        drop(store);
        fs::copy(&clean, &overlay).unwrap();
    }
    if std::env::var_os("SYNTHETIC").is_some() {
        assert!(!overlay.with_extension("fresh").exists());
        let mut bank = MemoryStore::open(&overlay).unwrap();
        bank.flush_each_write(false);
        let read = Reading {
            felt: Vadugwi::NEUTRAL,
            words: vec![],
        };
        for i in 0..96 {
            let mut subject = Subject::default();
            let line = format!(
                "The garden contains quorvex{}{} near the river.",
                (b'a' + i / 26) as char,
                (b'a' + i % 26) as char
            );
            for text in [
                line.as_str(),
                "My sister likes music and coffee. She loves the garden.",
            ] {
                bank.follow_talk(&mut subject, text);
                bank.hear("visitor", None, None, text, &read, read.felt)
                    .unwrap();
            }
        }
    }
    let reference = simulate(&clean, false, true, steps);
    let resumed = simulate(&overlay, true, true, steps);
    assert!(!reference.is_empty());
    assert!(
        reference == resumed,
        "public pages differed including evidence or cursor"
    );
    eprintln!("identical pages {}", reference.len());
    if std::env::var_os("MIXED_CONTROL").is_some() {
        let clean_pages = simulate(&clean, false, false, steps);
        let private_pages = simulate(&overlay, false, false, steps);
        assert!(
            clean_pages != private_pages,
            "the control did not expose drift"
        );
        eprintln!("mixed control differed");
    }
}
