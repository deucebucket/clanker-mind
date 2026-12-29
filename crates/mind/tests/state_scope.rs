//! Frozen reader transfer from complete lessons, including conflicting evidence.
#![cfg(feature = "experimental-presence")]
use clanker_memory::MemoryStore;
use clanker_mind::{EngineProcess, Reader};
use std::path::Path;

#[test]
fn scope_uses_diverse_learned_contexts_and_survives_a_restart() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../clanker");
    let file = Path::new(env!("CARGO_TARGET_TMPDIR")).join("state-scope.words");
    for ext in ["words", "fresh"] {
        let _ = std::fs::remove_file(file.with_extension(ext));
    }
    let mut base = EngineProcess::start(&root).unwrap();
    let mut bank = MemoryStore::open(&file).unwrap();
    let mut blank = EngineProcess::start_scoped(&root, &bank).unwrap();
    let predicates = [
        "happy",
        "glad",
        "hopeful",
        "confident",
        "joyful",
        "pleased",
        "delighted",
        "content",
    ];
    for w in predicates {
        for text in [
            format!("They feel {w}."),
            format!("They feel {w}."),
            format!("Are they really {w}?"),
            format!("She is {w}"),
        ] {
            bank.read(&text, &base.read(&text).unwrap());
        }
        assert_eq!(bank.state_evidence(w), (2, 1, 0));
    }
    assert!(bank.state_predicates().is_empty());
    for w in predicates {
        let text = format!("He seems {w}!");
        bank.read(&text, &base.read(&text).unwrap());
        assert_eq!(bank.state_evidence(w), (3, 2, 0));
    }
    for text in [
        "They feel love.",
        "There is love.",
        "I believe in the power of my love.",
        "We need to love.",
    ] {
        bank.read(text, &base.read(text).unwrap());
    }
    assert_eq!(bank.state_evidence("love"), (2, 2, 2));
    bank.settle().unwrap();
    drop(bank);
    let reopened = MemoryStore::open(&file).unwrap();
    assert!(!reopened.state_predicates().contains(&"love"));
    let mut scoped = EngineProcess::start_scoped(&root, &reopened).unwrap();
    for w in predicates {
        assert!(reopened.state_predicates().contains(&w));
        let text = format!("I am {w}.");
        let before = base.lands(&text).unwrap();
        assert_eq!(blank.lands(&text).unwrap().felt, before.felt);
        let after = scoped.lands(&text).unwrap();
        assert!(
            before.felt.v < 128 && after.felt.v > 128,
            "{text} {:?} {:?}",
            before.felt,
            after.felt
        );
        assert_eq!(after.felt.i, 128);
        assert_eq!(
            base.read(&text).unwrap().felt,
            scoped.read(&text).unwrap().felt
        );
        for guard in [
            format!("I am not {w}."),
            format!("I am {w} for you."),
            format!("You are {w}."),
            format!("I am {w}?"),
            format!("I am {w} but she isn't."),
            format!("I am {w}. He is not."),
        ] {
            assert_eq!(
                base.lands(&guard).unwrap().felt,
                scoped.lands(&guard).unwrap().felt
            );
        }
    }
    assert_eq!(
        base.lands("I am love.").unwrap().felt,
        scoped.lands("I am love.").unwrap().felt
    );
}
