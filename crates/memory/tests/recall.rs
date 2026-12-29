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
        let ask = |q: &str| {
            store
                .fill(&who, q)
                .unwrap_or_else(|| panic!("{who}: {q}"))
                .text
        };
        assert_eq!(ask("What is my name?"), format!("Your name is {name}."));
        assert_eq!(ask("who am i"), format!("You are {name}."));
        assert_eq!(
            ask("What is my brother?"),
            format!("Your brother is a {work}.")
        );
        assert_eq!(ask("What did I build?"), format!("You built a {made}."));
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

#[test]
fn a_shared_name_does_not_transfer_attributes_between_owners_or_roles() {
    let mut store = open("relations");
    store.exclude_chat_examples();
    for n in 0..48 {
        let who = format!("owner{n}");
        let mut say = |text: &str, v: u8| {
            store
                .hear(&who, None, None, text, &feeling(v).into(), feeling(v))
                .unwrap()
        };
        say(&format!("My name is Owner{n}."), 128);
        say("My mother’s name is Mary.", 230);
        say("My mother was sick.", 50);
        say("My neighbor's name is Mary Jones.", 25);
        say(&format!("My mother's hobby is craft{n}."), 220);
        say(&format!("My neighbor's hobby is sport{n}."), 10);
        say("My mother's name is not Sam.", 180);
        if n % 2 == 0 {
            say("Actually, my mother's name is June.", 96);
        }
        say("My mother's name is the.", 128);
    }
    let check = |s: &MemoryStore| {
        for n in 0..48 {
            let who = format!("owner{n}");
            let expected = if n % 2 == 0 { "June" } else { "Mary" };
            let answer = |q: &str| s.fill(&who, q).unwrap().text;
            assert_eq!(answer("Who am I?"), format!("You are Owner{n}."));
            assert_eq!(answer("What was my mother?"), "Your mother was sick.");
            assert_eq!(
                answer("What is my mother's name?"),
                format!("Your mother's name is {expected}.")
            );
            assert_eq!(
                answer("What is my neighbor’s name?"),
                "Your neighbor's name is Mary."
            );
            assert_eq!(
                answer("What is my mother's hobby?"),
                format!("Your mother's hobby is craft{n}.")
            );
            assert_eq!(
                answer("What is my neighbor's hobby?"),
                format!("Your neighbor's hobby is sport{n}.")
            );
            for q in [
                "What is my hobby?",
                "What is your mother's name?",
                "What is my father's name?",
                "What is my mother's friend's name?",
            ] {
                assert_eq!(s.fill(&who, q), None, "{q}");
            }
        }
        assert_eq!(s.fill("stranger", "What is my mother’s name?"), None);
    };
    check(&store);
    store.settle().unwrap();
    drop(store);
    check(
        &MemoryStore::open(Path::new(env!("CARGO_TARGET_TMPDIR")).join("relations.words")).unwrap(),
    );
}

/// Same display names, different private identities. Check both the recent
/// sidecar and the consolidated store after a later correction.
#[test]
fn related_names_do_not_replace_the_speaker_across_restarts() {
    let mut store = open("related-names");
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join("related-names.words");
    let names = ["Robin", "Alex", "Casey", "Ash", "Taylor", "Morgan"];
    let relations = ["friend", "neighbor", "sister", "teacher", "dog", "rabbit"];
    let say = |store: &mut MemoryStore, who: &str, text: &str| {
        let calm = Vadugwi::NEUTRAL;
        store
            .hear(who, None, None, text, &calm.into(), calm)
            .unwrap();
    };
    store.exclude_chat_examples();
    for i in 0..96 {
        let who = format!("Robin#{i}");
        store.introduce(&who, "Robin");
        for (j, role) in relations.iter().enumerate() {
            let mark = if (i + j) % 2 == 0 { "'" } else { "’" };
            let value = names[(i + j) % names.len()];
            say(
                &mut store,
                &who,
                &format!("I enjoy music. My {role}{mark}s name is {value}."),
            );
        }
    }
    for pass in 0..3 {
        drop(store);
        store = MemoryStore::open(&path).unwrap();
        store.exclude_chat_examples();
        store.flush_each_write(false);
        for i in 0..96 {
            let who = format!("Robin#{i}");
            assert_eq!(store.fact(&who, "name"), Some("Robin"));
            assert_eq!(
                store.fill(&who, "Who am I?").unwrap().text,
                "You are Robin."
            );
            for (j, role) in relations.iter().enumerate() {
                let corrected = i % relations.len() == j;
                let delta = usize::from(pass > 0 && corrected);
                let value = names[(i + j + delta) % names.len()];
                let q = format!("What is my {role}’s name?");
                assert_eq!(
                    store.fill(&who, &q).unwrap().text,
                    format!("Your {role}'s name is {value}.")
                );
                assert!(store
                    .fill(&who, &format!("What is your {role}'s name?"))
                    .is_none());
                assert!(store.fill("Robin#unseen", &q).is_none());
                if pass == 0 && corrected {
                    let replacement = names[(i + j + 1) % names.len()];
                    say(
                        &mut store,
                        &who,
                        &format!("My {role}'s name is {replacement}."),
                    );
                    say(
                        &mut store,
                        &who,
                        &format!("My {role}'s name is not {value}."),
                    );
                    say(&mut store, &who, &format!("My {role}'s name is the."));
                    say(&mut store, &who, &format!("Is my {role}'s name {value}?"));
                }
            }
        }
        if pass == 1 {
            store.settle().unwrap();
        }
    }
}

/// Count ordinary noun readings independently of name readings for the same spelling.
fn measure_name_articles(store: &mut MemoryStore, values: &[&str]) -> (usize, usize, usize) {
    store.exclude_chat_examples();
    store.flush_each_write(false);
    let mut errors = 0;
    let mut marked_nouns = 0;
    let mut questions = 0;
    for (i, &value) in values.iter().enumerate() {
        let who = format!("role{i}");
        let mut say = |text: &str| {
            let v = Vadugwi::NEUTRAL;
            store.hear(&who, None, None, text, &v.into(), v).unwrap();
        };
        say(&format!("My name is {value}."));
        say("My cat's name is Previous.");
        say(&format!("My cat’s name is {value}."));
        say(&format!("My neighbor's name is {value}."));
        say(&format!("My cat's toy is {value}."));
        say(&format!("My prize is {value}."));
        say("She sleeps in a box whenever it rains.");
        store.know_self("name", value).unwrap();
        for q in [
            "Who am I?",
            "What is my name?",
            "What's my cat's name?",
            "She does, doesn't she? What is my cat's name?",
            "What is my neighbor's name?",
            "Who are you?",
            "What is your name?",
        ] {
            let said = store
                .fill(&who, q)
                .unwrap_or_else(|| panic!("{i}: {q}"))
                .text;
            let prefix = said
                .strip_suffix(&format!("{value}."))
                .unwrap_or_else(|| panic!("{q}: {said}"));
            errors += usize::from(
                ["a ", "an ", "the "]
                    .iter()
                    .any(|m| prefix.ends_with(&format!(" {m}"))),
            );
            questions += 1;
        }
        for q in ["What is my prize?", "What is my cat's toy?"] {
            let said = store.fill(&who, q).unwrap().text;
            assert!(said.ends_with(&format!("{value}.")));
            marked_nouns += usize::from(!said.ends_with(&format!(" is {value}.")));
        }
    }
    (questions, errors, marked_nouns)
}

#[test]
fn learned_articles_follow_the_requested_role_across_corrections_and_restarts() {
    let mut store = open("article-role");
    let examples = [
        ("the", "Marble"),
        ("a", "Rose"),
        ("an", "Apple"),
        ("the", "River"),
        ("a", "Star"),
        ("an", "Echo"),
        ("the", "moon"),
        ("a", "raven"),
        ("an", "ember"),
    ];
    for (marker, name) in examples {
        for _ in 0..10 {
            store.read(
                &format!("I saw {marker} {}.", name.to_lowercase()),
                &Vadugwi::NEUTRAL.into(),
            );
        }
    }
    let values: Vec<_> = examples.iter().map(|p| p.1).collect();
    let counts = measure_name_articles(&mut store, &values);
    assert_eq!(counts, (63, 0, 18));
    store.settle().unwrap();
    drop(store);
    let reopened =
        MemoryStore::open(Path::new(env!("CARGO_TARGET_TMPDIR")).join("article-role.words"))
            .unwrap();
    for (i, (article, value)) in examples.iter().enumerate() {
        let who = format!("role{i}");
        assert_eq!(
            reopened.fill(&who, "What is my cat's name?").unwrap().text,
            format!("Your cat's name is {value}.")
        );
        assert_eq!(
            reopened.fill(&who, "What is my cat's toy?").unwrap().text,
            format!("Your cat's toy is {article} {value}.")
        );
    }
}

#[test]
#[ignore = "requires a frozen development bank, copied to a temporary test file"]
fn name_article_bank_audit() {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join("article-audit.words");
    let _ = std::fs::remove_file(path.with_extension("fresh"));
    std::fs::copy(std::env::var_os("CLANKER_AUDIT_BANK").unwrap(), &path).unwrap();
    let mut store = MemoryStore::open(&path).unwrap();
    let values = [
        "Marble", "Rose", "Apple", "River", "Star", "Echo", "Raven", "Ember", "King", "Lily",
        "Summer", "Sky", "Forest", "Shadow", "Pepper", "Pearl", "Tiger", "Bird", "Cloud", "Stone",
        "Scout", "Snow", "Spring", "Moon", "Clover", "Mouse", "Bear", "Pumpkin", "Maple", "Rocket",
        "Penny", "Cookie", "Honey", "Sun", "Coffee", "Jet", "Violet", "Jazz", "Bell", "Dawn",
        "Daisy", "Ash", "Captain", "Beach", "Queen", "Park", "Lucky", "Robin", "marble", "O'Brien",
        "Aevola",
    ];
    let counts = measure_name_articles(&mut store, &values);
    println!(
        "questions={} extra_articles={} marked_nouns={}",
        counts.0, counts.1, counts.2
    );
    drop(store);
    std::fs::remove_file(&path).unwrap();
    let _ = std::fs::remove_file(path.with_extension("fresh"));
    assert_eq!(counts.1, 0);
}
