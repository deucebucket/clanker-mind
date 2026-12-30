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

#[test]
fn reviewed_sources_can_reinforce_correct_and_withdraw() {
    use clanker_memory::PredicateSchool;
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
    let lesson = |who: &str| {
        words
            .iter()
            .flat_map(|w| {
                [
                    format!("The {who} were {w}."),
                    format!("The {who} felt {w}."),
                ]
            })
            .collect::<Vec<_>>()
    };
    let first = lesson("players");
    let mut school = PredicateSchool::default();
    for text in [
        "The people were afraid",
        "Were the people afraid?",
        "They were.",
        "They were afraid. They felt happy.",
        "They felt afraid...",
    ] {
        assert_eq!(school.review(1, 1, &[text.into()]), None, "{text}");
    }
    assert_eq!(school.review(1, 1, &first), Some(true));
    assert_eq!(school.review(1, 1, &first), Some(false));
    let bytes = school.encode();
    let mut reordered = first.clone();
    reordered.reverse();
    reordered.extend(first.clone());
    assert_eq!(school.review(1, 1, &reordered), Some(false));
    assert_eq!(school.encode(), bytes);
    for len in 0..bytes.len() {
        assert!(PredicateSchool::decode(&bytes[..len]).is_none());
    }
    for i in 0..bytes.len() {
        let mut broken = bytes.clone();
        broken[i] ^= 1;
        assert!(PredicateSchool::decode(&broken).is_none());
    }
    assert!(!bytes.windows(7).any(|w| w == b"players"));
    let mut reopened = PredicateSchool::decode(&bytes).unwrap();
    for word in words {
        assert_eq!(reopened.evidence(word), (0, 0));
    }
    assert_eq!(reopened.review(2, 1, &lesson("dancers")), Some(true));
    let mut restored = PredicateSchool::decode(&reopened.encode()).unwrap();
    for w in words {
        assert_eq!(restored.evidence(w), (2, 0));
        for name in ["Maya", "Noel", "Rory", "Iris"] {
            let q = format!("{name} told Lee, “I am not {w}.”");
            let f = restored.shadow(&q).unwrap();
            assert_eq!(f[0].experiencer, name.to_lowercase());
            assert!(f[0].negated && f[0].quoted);
            assert!(restored.shadow(&format!("{name} was {w}?")).is_none());
        }
    }
    assert!(restored.shadow("I am surprised.").is_none());
    assert_eq!(restored.review(2, 1, &["They felt calm.".into()]), None);
    assert_eq!(restored.withdraw(1, 2), Some(true));
    let mut restored = PredicateSchool::decode(&restored.encode()).unwrap();
    assert_eq!(restored.review(1, 1, &first), Some(false));
    for w in words {
        assert!(restored.shadow(&format!("I feel {w}.")).is_none());
    }
    assert_eq!(
        restored.review(
            1,
            3,
            &["They were happy.".into(), "They felt happy.".into()]
        ),
        Some(true)
    );
    for w in words {
        assert_eq!(
            restored.shadow(&format!("I feel {w}.")).is_some(),
            w == "happy"
        );
    }
    for id in 3..=4 {
        assert_eq!(
            restored.review(id, 1, &["They feel love.".into(), "There is love.".into()]),
            Some(true)
        );
    }
    assert!(restored.shadow("I feel love.").is_some());
    assert_eq!(
        restored.review(5, 1, &["We need to love.".into(), "I give my love.".into()]),
        Some(true)
    );
    assert_eq!(restored.evidence("love"), (2, 2));
    assert!(restored.shadow("I feel love.").is_none());
    assert!(restored.shadow("I feel happy.").is_some());
}
