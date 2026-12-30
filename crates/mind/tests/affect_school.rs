//! Same observations and different rest schedules on independent new banks.
#![cfg(feature = "experimental-presence")]
use clanker_memory::MemoryStore;
use clanker_mind::{Disposition, EngineProcess, Mind};
use std::path::Path;

#[test]
fn diverse_lessons_need_support_before_rest() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../clanker");
    let words = [
        "afraid",
        "pleased",
        "elated",
        "optimistic",
        "furious",
        "happy",
        "sad",
        "anxious",
        "calm",
        "lonely",
        "angry",
        "hopeful",
    ];
    let book = |second: bool, varied: bool| {
        let mut lines = Vec::new();
        let people = if second {
            ["The players", "The visitors", "The musicians"]
        } else {
            ["The riders", "The students", "The dancers"]
        };
        let verbs = if varied {
            ["felt", "were", "seemed very"]
        } else {
            ["felt"; 3]
        };
        for w in words {
            for (subject, verb) in people.iter().zip(verbs) {
                lines.push(format!("{subject} {verb} {w}."));
            }
        }
        lines.join("\n\n")
    };
    for varied in [false, true] {
        for early in [false, true] {
            let path = Path::new(env!("CARGO_TARGET_TMPDIR"))
                .join(format!("affect-{varied}-{early}.words"));
            for ext in ["words", "mind", "fresh"] {
                let file = path.with_extension(ext);
                if file.exists() {
                    std::fs::remove_file(file).unwrap();
                }
            }
            let open = || {
                Mind::open(
                    &path,
                    EngineProcess::start(&root).unwrap(),
                    Disposition::HALF_FULL,
                    false,
                )
                .unwrap()
            };
            let mut mind = open();
            let check = |bank: &MemoryStore, count: u64, contexts: usize| {
                for w in words {
                    assert_eq!(
                        bank.state_evidence(w),
                        (count, contexts, 0),
                        "{w} varied={varied} early={early}"
                    );
                    let probe = format!("Robin told Lee, “I am {w}.”");
                    let frames = bank.shadow_affect(&probe);
                    assert_eq!(frames.is_some(), contexts > 1);
                    if let Some(f) = frames {
                        assert_eq!(f.len(), 1);
                        assert_eq!(f[0].experiencer, "robin");
                        assert_eq!(f[0].recipient.as_deref(), Some("lee"));
                        assert!(f[0].target.is_none() && f[0].quoted);
                    }
                }
            };
            check(mind.memory(), 0, 0);
            assert_eq!(mind.read_book(&book(false, varied)).unwrap(), 36);
            check(mind.memory(), 3, if varied { 3 } else { 1 });
            if early {
                mind.rest().unwrap();
                mind.close().unwrap();
                mind = open();
                if varied {
                    check(mind.memory(), 0, 0);
                } else {
                    check(mind.memory(), 3, 1);
                }
            }
            assert_eq!(mind.read_book(&book(true, varied)).unwrap(), 36);
            mind.rest().unwrap();
            mind.close().unwrap();
            let bank = MemoryStore::open(&path).unwrap();
            match (varied, early) {
                (true, true) => check(&bank, 0, 0),
                (true, false) => check(&bank, 6, 3),
                _ => check(&bank, 6, 1),
            }
        }
    }
}
