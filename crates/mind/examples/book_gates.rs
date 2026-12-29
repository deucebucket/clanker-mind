//! Offline experiment. Train once on reviewed paragraphs. Read-only evaluation
//! on disjoint books compares the real recall path before and after rest.
#[cfg(not(feature = "experimental-presence"))]
fn main() {
    panic!("enable experimental-presence")
}
#[cfg(feature = "experimental-presence")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use clanker_memory::{boundary, passages, Boundary, Cue, MemoryStore, Subject};
    use clanker_mind::{Disposition, EngineProcess, Mind};
    use clanker_vadugwi::Vadugwi;
    use std::{collections::BTreeSet, fs, path::Path};
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [flag, dir, repo, train, test] = args.as_slice() else {
        return Err("--reviewed NEW_FOLDER ENGINE TRAIN HOLDOUT".into());
    };
    if flag != "--reviewed" {
        return Err("requires reviewed sources".into());
    }
    let training = fs::read_to_string(train)?;
    let held = fs::read_to_string(test)?;
    let sentences = passages(&training);
    let test_lines = passages(&held);
    for (input, output) in [(&training, &sentences), (&held, &test_lines)] {
        assert_eq!(
            output.join(" "),
            input.split_whitespace().collect::<Vec<_>>().join(" ")
        );
    }
    let held = test_lines;
    assert!(!sentences.is_empty() && held.len() > 1);
    let known: BTreeSet<_> = sentences.iter().map(|s| s.to_lowercase()).collect();
    assert!(held.iter().all(|s| !known.contains(&s.to_lowercase())));
    assert!(sentences
        .iter()
        .chain(&held)
        .all(|s| boundary(s) == Boundary::Closed));
    let root = Path::new(dir);
    fs::create_dir(root)?;
    let path = root.join("trial.words");
    let mut names = vec!["raw.words", "trial.words"];
    if let Some(seed) = std::env::var_os("GATE_FROZEN_SEED") {
        assert!(Path::new(&seed).is_file());
        fs::copy(seed, &path)?;
        fs::copy(&path, root.join("before.words"))?;
        names.insert(0, "before.words");
    }
    let engine = EngineProcess::start(repo.as_ref())?;
    let mut m =
        Mind::open(&path, engine, Disposition::HALF_FULL, false).map_err(|e| format!("{e:?}"))?;
    assert_eq!(m.read_book(&training)?, sentences.len());
    fs::copy(&path, root.join("raw.words"))?;
    m.rest()?;
    m.close()?;
    println!(
        "sentences {} unique {} held {}",
        sentences.len(),
        known.len(),
        held.len()
    );
    for name in names {
        let store = MemoryStore::open(root.join(name)).unwrap();
        println!(
            "{name} words {} understood {} ties {:?}",
            store.len(),
            store.understood(),
            store.ties()
        );
        let split = |s: &str| {
            s.split(|c: char| !c.is_alphabetic())
                .map(str::to_lowercase)
                .filter(|w| w.len() > 3)
                .collect::<BTreeSet<_>>()
        };
        let probes: Vec<_> = held
            .iter()
            .enumerate()
            .flat_map(|(i, s)| split(s).into_iter().map(move |w| (i, w)))
            .collect();
        assert!(!probes.is_empty());
        for least in [1, 2, 3, 4, 6, 8, 12, 20] {
            let mut totals = [0usize; 7];
            for (index, (i, target)) in probes.iter().enumerate() {
                let line = &held[*i];
                let words = split(line);
                // Rotate the same target list, preserving its frequency distribution.
                let (other_i, other) = &probes[(index + probes.len() / 2) % probes.len()];
                // Withhold every instance, preserving the order of the
                // other words. This probe is never sent to the learner.
                let text = line
                    .split_whitespace()
                    .filter(|w| !split(w).contains(target))
                    .collect::<Vec<_>>()
                    .join(" ");
                let mut subject = Subject::default();
                subject.hear(&text);
                let cue = Cue {
                    text: &text,
                    subject: &subject,
                    earlier: None,
                    felt: Vadugwi::NEUTRAL,
                    state: Vadugwi::NEUTRAL,
                    target: Vadugwi::NEUTRAL,
                };
                let hits = store.trial_recall(&cue, least);
                if least == 8 {
                    let real = store.recall("", &cue, 8, &clanker_dynamics::Params::default());
                    assert_eq!(hits, real);
                }
                let comparable = i != other_i && !words.contains(other);
                let got = hits.iter().any(|r| r.word == *target);
                let unrelated = hits.iter().any(|r| &r.word == other);
                for (n, v) in totals.iter_mut().zip([
                    true,
                    !hits.is_empty(),
                    got,
                    comparable,
                    comparable && got,
                    comparable && unrelated,
                    store.entry(target).is_some(),
                ]) {
                    *n += usize::from(v);
                }
            }
            println!("threshold {least} queries,nonempty,hit,paired,paired_hit,control,present {totals:?}");
        }
    }
    Ok(())
}
