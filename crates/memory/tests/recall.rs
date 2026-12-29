//! Words bring up the words they belong with, feelings and all, and what
//! people say of themselves is kept apart by who said it.

use std::path::{Path, PathBuf};

use clanker_dynamics::Params;
use clanker_memory::{Cue, MemoryStore, Subject};
use clanker_testkit::SplitMix64;
use clanker_vadugwi::{Reading, Vadugwi};

fn open(name: &str) -> MemoryStore {
    let path: PathBuf = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    for ext in ["words", "fresh"] {
        let _ = std::fs::remove_file(path.with_extension(ext));
    }
    let mut store = MemoryStore::open(path.with_extension("words")).unwrap();
    store.flush_each_write(false);
    store
}

fn feeling(v: u8) -> Vadugwi {
    Vadugwi {
        v,
        ..Vadugwi::NEUTRAL
    }
}

/// 60 hidden topics of 12 words each, 12,000 sentences drawing mostly from
/// one topic with a third of the words from anywhere. Each word's strongest
/// ties must be to its own topic.
#[test]
fn words_find_the_company_they_keep() {
    let mut rng = SplitMix64::new(0xC0);
    let mut store = open("topics");
    let word = |topic: u64, n: u64| format!("t{topic}w{n}");
    for _ in 0..12_000 {
        let topic = rng.below(60);
        let words: Vec<String> = (0..8)
            .map(|k| {
                if k % 3 == 2 {
                    word(rng.below(60), rng.below(12))
                } else {
                    word(topic, rng.below(12))
                }
            })
            .collect();
        store.read(&words.join(" "), &Reading::from(Vadugwi::NEUTRAL));
    }
    let (mut own, mut all) = (0, 0);
    for topic in 0..60 {
        for n in 0..12 {
            for link in store.links(&word(topic, n), None, 8) {
                all += 1;
                own += usize::from(link.word.starts_with(&format!("t{topic}w")));
            }
        }
    }
    assert_eq!(all, 60 * 12 * 8);
    assert!(own * 100 >= all * 98, "{own} of {all} ties stay in topic");
}

/// "wood" was met in the warm shop and in the fire. Which comes to mind
/// first depends on the mood it is said in.
#[test]
fn the_same_word_leads_elsewhere_in_another_mood() {
    let mut store = open("mood");
    for _ in 0..40 {
        store.read("wood shop grandpa carving", &feeling(210).into());
        store.read("wood fire ash ruin", &feeling(40).into());
        store.read("train city letter", &feeling(128).into());
    }
    let first = |v| store.links("wood", Some(feeling(v)), 3);
    let warm: Vec<String> = first(210).into_iter().map(|l| l.word).collect();
    let bleak: Vec<String> = first(40).into_iter().map(|l| l.word).collect();
    assert!(
        warm.iter()
            .all(|w| ["shop", "grandpa", "carving"].contains(&&**w)),
        "{warm:?}"
    );
    assert!(
        bleak
            .iter()
            .all(|w| ["fire", "ash", "ruin"].contains(&&**w)),
        "{bleak:?}"
    );
    assert_eq!(first(210)[0].feeling.v, 210);
    assert_eq!(first(40)[0].feeling.v, 40);
}

/// 300 people each say their name, a relative's work and what they made,
/// some correcting themselves later. Asked, every one gets their own answer.
#[test]
fn three_hundred_people_get_their_own_answers() {
    const NAMES: [&str; 10] = [
        "Robin", "Brian", "Ana", "Chidi", "Priya", "Tom", "Lee", "Omar", "Ines", "Kofi",
    ];
    const WORK: [&str; 7] = [
        "nurse", "cook", "driver", "teacher", "farmer", "painter", "judge",
    ];
    const MADE: [&str; 6] = ["table", "boat", "fence", "chair", "shed", "ladder"];
    let mut rng = SplitMix64::new(0x300);
    let mut store = open("many");
    let mut pick = |from: &[&'static str]| from[rng.below(from.len() as u64) as usize];
    let mut truth = Vec::new();
    for n in 0..300 {
        let who = format!("person#{n}");
        let (name, work, made) = (pick(&NAMES), pick(&WORK), pick(&MADE));
        let mut say = |text: String| {
            let calm = Vadugwi::NEUTRAL;
            store
                .hear(&who, None, None, &text, &calm.into(), calm)
                .unwrap();
        };
        if n % 4 == 0 {
            say(format!("My brother is a {}.", pick(&WORK)));
            say(format!("I built a {} last year.", pick(&MADE)));
        }
        say(format!("Hi, my name is {name}."));
        say(format!("my brother is a {work}"));
        say(format!("I built a {made} out of wood."));
        say("What is your name?".to_owned());
        truth.push((who, name, work, made));
    }
    for (who, name, work, made) in truth {
        let ask = |q: &str| store.fill(&who, q).unwrap_or_else(|| panic!("{who}: {q}"));
        for (q, value, spoken) in [
            ("What is my name?", name, format!("Your name is {name}.")),
            ("who am i", name, format!("You are {name}.")),
            (
                "What is my brother?",
                work,
                format!("Your brother is a {work}."),
            ),
            ("What did I build?", made, format!("You built a {made}.")),
        ] {
            let fact = ask(q);
            assert_eq!(fact.value, value);
            assert!(store.expresses(&fact, &spoken), "{q} {spoken}");
            assert!(!store.expresses(&fact, "I am somebody else."));
            assert!(!store.expresses(&fact, &format!("{spoken} Something else.")));
            assert!(!store.expresses(&fact, &spoken.replace('.', "?")));
        }
        assert_eq!(store.fill(&who, "What is my sister?"), None);
        assert_eq!(
            store.fill(&who, "What is your name?"),
            None,
            "never told it"
        );
    }
}

/// Two people called Brian, told apart by what they talk about.
#[test]
fn two_brians_are_told_apart_by_their_words() {
    let mut rng = SplitMix64::new(0xB2);
    let mut store = open("brians");
    let topics = [
        ["sister", "wreck", "hospital", "puppy", "insurance"],
        ["guitar", "stage", "drummer", "tour", "amp"],
    ];
    let mut line = |t: usize| {
        let mut w = || topics[t][rng.below(5) as usize];
        format!("{} and {} today", w(), w())
    };
    for n in 0..400 {
        let text = line(n % 2);
        let calm = Vadugwi::NEUTRAL;
        store
            .hear(
                ["brian#1", "brian#2"][n % 2],
                None,
                None,
                &text,
                &calm.into(),
                calm,
            )
            .unwrap();
    }
    for n in 0..200 {
        let who = store.recognise(&line(n % 2), 1);
        assert_eq!(who[0].0, ["brian#1", "brian#2"][n % 2]);
    }
}

/// What comes to mind for someone low leans toward what would lift them.
#[test]
fn what_comes_to_mind_leans_toward_what_helps() {
    let mut store = open("help");
    for _ in 0..40 {
        store.read("statue split ruin", &feeling(50).into());
        store.read("statue mended proud", &feeling(200).into());
        store.read("river boat rain", &feeling(128).into());
    }
    let cue = Cue {
        text: "the statue",
        felt: feeling(60),
        earlier: None,
        subject: &Subject::default(),
        state: feeling(60),
        target: Vadugwi::NEUTRAL,
    };
    let recalled = store.recall("sam", &cue, 4, &Params::default());
    let words: Vec<&str> = recalled.iter().map(|r| r.word.as_str()).collect();
    assert_eq!(words, ["mended", "proud", "ruin", "split"]);
    assert!(recalled.iter().all(|r| r.via == "statue" && !r.theirs));
}

/// Overlapping neighborhoods, unseen cues, repeated cues and two copies
/// of the same evidence. Compare before and after a weights round trip.
#[test]
fn corroboration_counts_distinct_sources_once() {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join("corroborate.words");
    let mut store = open("corroborate");
    for n in 0..48 {
        for k in 0..12 {
            let text = format!("left{n} right{n} joint{n}");
            let felt = feeling(35 + 15 * k);
            store
                .hear("witness", None, None, &text, &felt.into(), felt)
                .unwrap();
            store.read(&format!("left{n} solo{n}"), &felt.into());
            store.read(&format!("right{n} other{n}"), &felt.into());
        }
    }
    let check = |store: &MemoryStore| {
        let mut results = vec![];
        for n in 0..48 {
            for who in ["witness", "newcomer"] {
                for v in [24, 128, 232] {
                    let subject = Subject::default();
                    let recall = |text: &str, combine, limit| {
                        let cue = Cue {
                            text,
                            subject: &subject,
                            earlier: None,
                            felt: feeling(v),
                            state: feeling(v),
                            target: Vadugwi::NEUTRAL,
                        };
                        store.recall_with(who, &cue, limit, &Params::default(), combine)
                    };
                    for text in [
                        format!("unmet{n}"),
                        format!("left{n}"),
                        format!("left{n} left{n} left{n}"),
                    ] {
                        assert_eq!(recall(&text, true, 12), recall(&text, false, 12));
                    }
                    let text = format!("left{n} right{n}");
                    let baseline = recall(&text, false, 12);
                    let joint = recall(&text, true, 12);
                    assert_eq!(joint.len(), baseline.len());
                    assert_eq!(recall(&text, true, 0).len(), 0);
                    assert_eq!(recall(&text, true, 1), joint[..1]);
                    assert!(joint.windows(2).all(|w| w[0].strength >= w[1].strength));
                    for item in &joint {
                        let one = baseline.iter().find(|b| b.word == item.word).unwrap();
                        assert_eq!(
                            (&item.via, item.feeling, item.theirs),
                            (&one.via, one.feeling, one.theirs)
                        );
                        if item.word == format!("joint{n}") {
                            // With no gap to the target, both of these
                            // off-target links are fully damped. Combining
                            // them must not invent any support.
                            if v == 128 {
                                assert_eq!((one.strength, item.strength), (0.0, 0.0));
                            } else {
                                assert!(item.strength > one.strength && one.strength > 0.0);
                            }
                            assert!(item.strength <= one.strength * 2f64.sqrt() + 1e-12);
                        } else {
                            assert_eq!(item.strength, one.strength);
                        }
                    }
                    assert!(joint.iter().any(|r| r.word == format!("joint{n}")));
                    results.push(joint);
                }
            }
        }
        results
    };
    let before = check(&store);
    store.settle().unwrap();
    assert_eq!(before, check(&MemoryStore::open(path).unwrap()));
}

#[test]
fn punctuation_and_direction_are_distinct_from_word_overlap() {
    let store = open("roles");
    for n in 0..500 {
        let (a, b) = (format!("person{n}"), format!("object{n}"));
        for mark in [".", "!", "?", "?!", ";", "…", "。", "！", "？"] {
            let text = format!("The {a} moved the {b}{mark} The {b} moved the {a}.");
            let frames: Vec<_> = clanker_memory::clauses(&text)
                .map(|s| store.parse(s))
                .collect();
            assert_eq!(frames.len(), 2);
            for (f, actor, obj) in [(&frames[0], &a, &b), (&frames[1], &b, &a)] {
                assert_eq!(f.actor.as_ref(), Some(actor));
                assert_eq!(f.action.as_deref(), Some("moved"));
                assert_eq!(f.things[0].words.last(), Some(obj));
            }
        }
    }
    let parts: Vec<_> = clanker_memory::clauses("Dr. Lee measured 3.14. “Ready?!” Next.").collect();
    assert_eq!(parts, ["Dr. Lee measured 3.14.", "“Ready?!”", "Next."]);
}
