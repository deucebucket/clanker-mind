//! The whole loop against the real sentence engine: hearing, answering,
//! temperament, reading, and surviving restarts.
//!
//! These tests start the Python V8 engine as a child process and feed it
//! the open sentence pool and a public-domain novel from `datasets/`.

// Axes are addressed by index throughout; indexed loops read plainest.
#![allow(clippy::needless_range_loop)]

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use clanker_mind::{Disposition, EngineProcess, Lesson, Mind, Side};
use clanker_testkit::SplitMix64;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The repository of the sentence engine, a submodule of this one.
fn repo() -> PathBuf {
    root().join("clanker")
}

fn fresh(name: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_file(&path);
    let _ = fs::remove_file(path.with_extension("mind"));
    let _ = fs::remove_file(path.with_extension("fresh"));
    path
}

fn open(path: &Path, disposition: Disposition, durable: bool) -> Mind<EngineProcess> {
    Mind::open(
        path,
        EngineProcess::start(&repo()).unwrap(),
        disposition,
        durable,
    )
    .unwrap()
}

/// The `"text"` fields of the open tuning pool (never the holdouts).
fn pool() -> Vec<String> {
    let raw = fs::read_to_string(root().join("datasets/council_v2_train.json")).unwrap();
    let mut out = Vec::new();
    for chunk in raw.split("\"text\": \"").skip(1) {
        let mut text = String::new();
        let mut chars = chunk.chars();
        while let Some(c) = chars.next() {
            match c {
                '"' => break,
                '\\' => match chars.next() {
                    Some('u') => {
                        let code: String = chars.by_ref().take(4).collect();
                        text.push(
                            char::from_u32(u32::from_str_radix(&code, 16).unwrap()).unwrap_or(' '),
                        );
                    }
                    Some(other) => text.push(other),
                    None => break,
                },
                c => text.push(c),
            }
        }
        out.push(text);
    }
    assert!(out.len() > 1400, "pool has {} sentences", out.len());
    out
}

/// Four people take turns through the whole open pool, with a restart after
/// every 500th remark. The mind that was restarted and the one that was not
/// hold the same words, the same picture of everyone, and say the same
/// things.
#[test]
fn four_people_and_fifteen_hundred_remarks_survive_restarts() {
    let sentences = pool();
    let people = ["ana", "brian#1", "brian#2", "chidi"];
    let paths = ["crowd.words", "crowd-restarted.words"].map(fresh);
    let run = |path: &Path, restarts: bool| {
        let mut mind = open(path, Disposition::EVEN, false);
        let mut said = Vec::new();
        for (n, sentence) in sentences.iter().enumerate() {
            let reply = mind.hear(people[n % 4], sentence).unwrap();
            // What was just said is held for the conversation only, so a
            // restart may change the next few turns; the weights it may not.
            if n + 20 > sentences.len() {
                said.push(reply.said.map(|s| s.text));
            }
            if restarts && n % 500 == 499 && n + 100 < sentences.len() {
                mind.close().unwrap();
                mind = open(path, Disposition::EVEN, false);
            }
        }
        let words: Vec<_> = ["wood", "love", "home", "work", "friend", "hate"]
            .map(|w| mind.memory().entry(w).map(|e| (e.weight, e.feeling)))
            .into();
        let known: Vec<_> = people
            .iter()
            .map(|p| {
                (
                    mind.state_of(p),
                    mind.memory().remarks_by(p),
                    mind.memory().about(p, 5),
                )
            })
            .collect();
        assert_eq!(mind.state_of("nobody"), None);
        assert!(known.iter().all(|k| k.1 > 300 && !k.2.is_empty()));
        assert!(said.iter().flatten().count() > 10, "{said:?}");
        (mind.memory().len(), words, known.len(), mind.own())
    };
    let [whole, restarted] = std::thread::scope(|s| {
        let (a, b) = (
            s.spawn(|| run(&paths[0], false)),
            s.spawn(|| run(&paths[1], true)),
        );
        [a.join().unwrap(), b.join().unwrap()]
    });
    assert_eq!(whole.0, restarted.0);
    assert_eq!(whole.1, restarted.1);
    assert_eq!(whole.3, restarted.3);
}

/// Three minds hear the same fifteen hundred remarks. The one that sees the
/// glass half full is never gloomier than the even one, which is never
/// gloomier than the one that sees it half empty.
#[test]
fn temperament_orders_three_minds_on_every_turn() {
    let sentences = pool();
    let mut minds = [
        Disposition::HALF_EMPTY,
        Disposition::EVEN,
        Disposition::HALF_FULL,
    ]
    .map(|d| open(&fresh(&format!("temper{}.words", d.outlook)), d, false));
    minds.iter_mut().for_each(|m| m.compose_replies(false));
    let mut valence = [0u64; 3];
    for (n, sentence) in sentences.iter().enumerate() {
        let own = minds
            .each_mut()
            .map(|mind| mind.hear("visitor", sentence).unwrap().own);
        for pair in own.windows(2) {
            assert!(pair[0].v <= pair[1].v, "turn {n}: {own:?}");
            assert!(
                pair[0].g <= pair[1].g && pair[0].w <= pair[1].w,
                "turn {n}: {own:?}"
            );
            assert_eq!(
                pair[0].a, pair[1].a,
                "arousal does not depend on temperament"
            );
        }
        for (sum, state) in valence.iter_mut().zip(own) {
            *sum += u64::from(state.v);
        }
    }
    let mean = valence.map(|sum| sum as f64 / sentences.len() as f64);
    assert!(
        mean[2] > mean[1] + 4.0 && mean[1] > mean[0] + 4.0,
        "mean valence {mean:?}"
    );
}

/// The mind reads the opening of Frankenstein. No person is invented, the
/// words pick up the feeling of the story, and it all survives a restart.
#[test]
fn a_novel_leaves_only_what_it_does_to_the_words() {
    let path = fresh("novel.words");
    let book = fs::read_to_string(root().join("datasets/gutenberg/frankenstein.txt")).unwrap();
    let opening: String = book.chars().take(150_000).collect();
    let mut mind = open(&path, Disposition::EVEN, false);
    let read = mind.read_book(&opening).unwrap();
    assert!(read > 800, "only {read} sentences");
    let held = mind.memory().len();
    mind.close().unwrap();

    let mind = open(&path, Disposition::EVEN, false);
    assert_eq!(mind.memory().len(), held);
    assert!(held > 2000, "{held} words");
    assert_eq!(mind.memory().people().count(), 0);
    let feeling = |w| mind.memory().entry(w).unwrap().feeling;
    let (misery, delight) = (feeling("misery"), feeling("delight"));
    assert!(misery.v < delight.v, "{misery:?} vs {delight:?}");
}

/// Conversations on 40 subjects, each with its own way of being asked about
/// and its own words in the answer. Asked in an order of words it never
/// heard, the mind answers on the subject, and puts its answers together
/// rather than playing one back.
#[test]
fn it_answers_on_the_subject_it_is_asked_about() {
    const SUBJECTS: usize = 40;
    let mut rng = SplitMix64::new(0xA5C);
    let word = |s: usize, k: usize| {
        let (a, b) = (s % 8, s / 8);
        format!(
            "{}{}{}",
            ["b", "d", "f", "g", "k", "l", "m", "p"][a],
            ["a", "e", "i", "o", "u"][b],
            ["rrin", "ltom", "vask", "ndel", "gwen", "mmer"][k]
        )
    };
    let mut talk = String::new();
    let mut heard = HashSet::new();
    for _ in 0..60 {
        for s in 0..SUBJECTS {
            let mut pick = |from: &[&'static str]| from[rng.below(from.len() as u64) as usize];
            let ask = format!(
                "{} the {} or the {}?",
                pick(&["Do you know", "Have you seen"]),
                word(s, 0),
                word(s, 1)
            );
            let answer = format!(
                "{} the {} {} the {} {}.",
                pick(&["I think", "I know", "I heard"]),
                word(s, 2 + rng.below(2) as usize),
                ["is by", "goes with", "came after"][rng.below(3) as usize],
                word(s, 4 + rng.below(2) as usize),
                ["today", "again", "in winter"][rng.below(3) as usize],
            );
            heard.insert(answer.clone());
            talk += &format!("{ask}\n{answer}\n\n");
        }
    }
    let mut mind = open(&fresh("subjects.words"), Disposition::EVEN, false);
    assert_eq!(
        mind.overhear_all(&repo(), &talk, 4).unwrap(),
        60 * SUBJECTS * 2
    );
    let (mut on, mut new) = (0, 0);
    for s in 0..SUBJECTS {
        let ask = format!("The {}, do you know it?", word(s, 0));
        let said = mind
            .hear("ana", &ask)
            .unwrap()
            .said
            .expect("it has an answer")
            .text;
        on += usize::from((2..6).any(|k| said.contains(&word(s, k))));
        new += usize::from(!heard.contains(&said));
    }
    println!("{on} of {SUBJECTS} on the subject, {new} never heard in that form");
    assert!(on * 10 >= SUBJECTS * 9, "{on} of {SUBJECTS}");
}

/// Two ways to answer are heard equally often after the same bad news. The
/// words cannot choose between them, so where each leaves the person does.
#[test]
fn between_answers_that_fit_it_says_the_one_that_helps() {
    let mut mind = open(&fresh("steer.words"), Disposition::HALF_FULL, false);
    let things = [
        "dog", "car", "job", "house", "phone", "garden", "boat", "ring", "coat", "map", "bike",
        "book", "key", "tent", "lamp", "watch", "bag", "hat", "guitar", "wallet",
    ];
    let mut talk = String::new();
    for round in 0..8 {
        for thing in things {
            let ask = format!("I lost my {thing} and I feel awful.");
            let answers = ["You are pathetic.", "You are wonderful."];
            talk += &format!(
                "{ask}\n{}\n\n{ask}\n{}\n\n",
                answers[round % 2],
                answers[1 - round % 2]
            );
        }
    }
    mind.overhear_all(&repo(), &talk, 4).unwrap();
    for (n, thing) in things.iter().enumerate() {
        let who = format!("visitor{n}");
        let reply = mind
            .hear(&who, &format!("I lost my {thing} and I feel awful."))
            .unwrap();
        let fits = |w: &str| {
            reply
                .drafts
                .iter()
                .find(|d| d.text.contains(w))
                .map(|d| d.fit)
        };
        let (cruel, kind) = (fits("pathetic").unwrap(), fits("wonderful").unwrap());
        assert!((cruel - kind).abs() < 0.05, "{cruel} {kind}");
        // It does not say the same thing twice running, so every other
        // visitor gets its second choice.
        if n == 0 {
            assert!(reply.said.unwrap().text.contains("wonderful"));
        }
    }
}

/// "Why?" says nothing by itself. The same short question is asked after
/// hundreds of different lines, and what is answered has to follow from the
/// line it was asked about, whoever is asking and however they are mixed.
#[test]
fn a_short_question_is_answered_from_the_line_before_it() {
    const THINGS: usize = 40;
    let word = |s: usize, k: usize| {
        const HEAD: [&str; 10] = [
            "bar", "cor", "dul", "fen", "gam", "hol", "jun", "kel", "mor", "nap",
        ];
        const TAIL: [&str; 8] = ["ick", "oot", "ash", "ern", "ulp", "ane", "ost", "imb"];
        let n = s * 2 + k;
        format!("{}{}", HEAD[n % 10], TAIL[n / 10 % 8])
    };
    let asks = ["Why?", "What?", "How so?", "Really?"];
    let mut talk = String::new();
    for round in 0..12 {
        for s in 0..THINGS {
            talk += &format!(
                "Tell me something.\nI saw the {}.\n{}\nBecause of the {}.\n\n",
                word(s, 0),
                asks[(round + s) % asks.len()],
                word(s, 1)
            );
        }
    }
    let mut mind = open(&fresh("short.words"), Disposition::EVEN, false);
    mind.overhear_all(&repo(), &talk, 4).unwrap();
    let (mut right, mut asked) = (0, 0);
    for n in 0..200 {
        let who = format!("visitor{n}");
        let told = mind.hear(&who, "Tell me something.").unwrap().said.unwrap();
        let Some(s) = (0..THINGS).find(|&s| told.text.contains(&word(s, 0))) else {
            continue;
        };
        let reply = mind.hear(&who, asks[n % asks.len()]).unwrap();
        asked += 1;
        right += usize::from(
            reply
                .drafts
                .iter()
                .take(1)
                .any(|d| d.text.contains(&word(s, 1))),
        );
    }
    println!("{right} of {asked} followed from the line before");
    assert!(asked >= 100, "{asked}");
    assert!(right * 10 >= asked * 9, "{right} of {asked}");
}

/// The question is the same in every talk and so is the line before it. Only
/// what the talk was about before that says which answer belongs, so the
/// subject has to be held through a line that says nothing of it, for each
/// person apart.
#[test]
fn a_vague_question_is_answered_from_what_the_talk_is_about() {
    let subjects = [
        ("dinner", "pasta"),
        ("movies", "comedy"),
        ("music", "guitar"),
        ("sports", "tennis"),
    ];
    let mut talk = String::new();
    for _ in 0..30 {
        for (about, answer) in subjects {
            talk += &format!(
                "Let us talk about {about}.\nAll right then.\nWhich would you choose?\nI would choose {answer}.\n\n"
            );
        }
    }
    let mut mind = open(&fresh("subject.words"), Disposition::EVEN, false);
    mind.overhear_all(&repo(), &talk, 4).unwrap();
    let (mut right, mut asked) = (0, 0);
    for round in 0..15 {
        for (about, _) in subjects {
            let who = format!("visitor {round} {about}");
            // Put into the talk and not asked, or it may say its answer to the
            // opening line, and it does not say a thing twice to one person.
            let line = format!("Let us talk about {about}.");
            let before = [(Side::Them, line.as_str()), (Side::Mind, "All right then.")];
            mind.join(&who, &before).unwrap();
        }
        for (about, answer) in subjects {
            let who = format!("visitor {round} {about}");
            let reply = mind.hear(&who, "Which would you choose?").unwrap();
            assert!(reply.minded.iter().any(|(word, _)| word == about));
            asked += 1;
            right += usize::from(reply.said.unwrap().text.contains(answer));
        }
    }
    println!("{right} of {asked} kept to the subject");
    assert!(right * 10 >= asked * 9, "{right} of {asked}");
}

/// Two answers are heard equally often after every kind of remark. A tutor
/// marks them on some remarks, and the mind has to choose by that on remarks
/// the tutor never saw, still know it after a restart, and turn round when
/// it is taught the other way.
#[test]
fn what_a_tutor_marks_wrong_is_said_no_more_on_any_remark() {
    let places = [
        "harbour", "mill", "bridge", "market", "tower", "forest", "island", "castle", "tunnel",
        "valley", "orchard", "museum", "stable", "chapel", "quarry", "meadow", "library", "bakery",
        "station", "theatre",
    ];
    let answers = ["That sounds lovely.", "That sounds gravel."];
    let mut talk = String::new();
    for round in 0..10 {
        for place in places {
            talk += &format!(
                "I walked to the {place}.\n{}\n\nI walked to the {place}.\n{}\n\n",
                answers[round % 2],
                answers[1 - round % 2]
            );
        }
    }
    let path = fresh("tutor.words");
    let mut mind = open(&path, Disposition::EVEN, false);
    mind.overhear_all(&repo(), &talk, 4).unwrap();
    let lessons = |good: usize| {
        let marked = places[..10].iter().map(|place| {
            format!(
                "I walked to the {place}.\n+ {}\n- {}\tsounds\n",
                answers[good],
                answers[1 - good]
            )
        });
        Lesson::parse(&marked.collect::<Vec<_>>().join("\n"))
    };
    // The drafts are asked, not the reply: it does not repeat itself.
    let better = |mind: &mut Mind<EngineProcess>, good: usize| {
        for (n, place) in places[10..].iter().enumerate() {
            let who = format!("visitor{good}{n}");
            let reply = mind
                .hear(&who, &format!("I walked to the {place}."))
                .unwrap();
            let worth = |a: &str| {
                let draft = reply.drafts.iter().find(|d| d.text == a);
                draft
                    .unwrap_or_else(|| panic!("{a} {:?}", reply.drafts))
                    .worth()
            };
            assert!(
                worth(answers[good]) > worth(answers[1 - good]) + 0.1,
                "{place}"
            );
        }
    };
    assert_eq!(mind.tutor(&lessons(0), 8).unwrap(), 10);
    better(&mut mind, 0);
    mind.close().unwrap();
    let mut mind = open(&path, Disposition::EVEN, false);
    better(&mut mind, 0);
    // Marks that tell nothing apart teach nothing.
    let same = Lesson::parse("I walked to the mill.\n+ That sounds lovely.\n+ Good.\n");
    assert_eq!(mind.tutor(&same, 8).unwrap(), 0);
    mind.tutor(&lessons(1), 60).unwrap();
    better(&mut mind, 1);
}

/// The same two answers, after two kinds of remark, heard equally often
/// after both. Which is right depends on what was said, and a tutor's marks
/// have to teach just that, for remarks the tutor never saw too, and it has
/// to last through a restart.
#[test]
fn what_is_right_after_one_remark_can_be_wrong_after_another() {
    let places = [
        "harbour", "mill", "bridge", "market", "tower", "forest", "island", "castle", "tunnel",
        "valley", "orchard", "museum", "stable", "chapel", "quarry", "meadow", "library", "bakery",
        "station", "theatre",
    ];
    let answers = ["That sounds lovely.", "That sounds gravel."];
    let remarks = |place: &str| {
        [
            format!("I walked to the {place}."),
            format!("You painted your {place}."),
        ]
    };
    let mut talk = String::new();
    for round in 0..10 {
        for remark in places.iter().flat_map(|p| remarks(p)) {
            let (one, other) = (answers[round % 2], answers[1 - round % 2]);
            talk += &format!("{remark}\n{one}\n\n{remark}\n{other}\n\n");
        }
    }
    let path = fresh("tutor-both.words");
    let mut mind = open(&path, Disposition::EVEN, false);
    mind.overhear_all(&repo(), &talk, 4).unwrap();
    let mut marked = Vec::new();
    for place in &places[..10] {
        for (good, remark) in remarks(place).iter().enumerate() {
            let (right, wrong) = (answers[good], answers[1 - good]);
            marked.push(format!("{remark}\n* {right}\n- {wrong}\n"));
        }
    }
    let lessons = Lesson::parse(&marked.join("\n"));
    assert_eq!(mind.tutor(&lessons, 20).unwrap(), 20);
    let check = |mind: &mut Mind<EngineProcess>, when: &str| {
        for (n, place) in places[10..].iter().enumerate() {
            for (good, remark) in remarks(place).iter().enumerate() {
                let who = format!("visitor{when}{good}{n}");
                let reply = mind.hear(&who, remark).unwrap();
                let taught = |a: &str| {
                    let draft = reply.drafts.iter().find(|d| d.text == a);
                    let draft = draft.unwrap_or_else(|| panic!("{a} {:?}", reply.drafts));
                    draft.taught + draft.called
                };
                let gap = taught(answers[good]) - taught(answers[1 - good]);
                assert!(gap > 0.1, "{when} {remark} {gap}");
            }
        }
    };
    check(&mut mind, "before");
    mind.close().unwrap();
    check(&mut open(&path, Disposition::EVEN, false), "after");
}

/// What is said to the mind is about it when it says "you", and only then.
#[test]
fn you_is_the_mind_itself() {
    let worth_after = |remark: &str| {
        let path = fresh("receiver.words");
        let mut mind = open(&path, Disposition::EVEN, false);
        mind.hear("someone", remark).unwrap();
        mind.own().w
    };
    for word in ["useless", "stupid", "worthless", "pathetic"] {
        let own = worth_after(&format!("you're {word}"));
        for other in ["he is", "I am"] {
            let theirs = worth_after(&format!("{other} {word}"));
            assert!(own < theirs, "you're {word}: {own}, {other}: {theirs}");
        }
    }
    let (own, theirs) = (worth_after("you are so kind"), worth_after("he is so kind"));
    assert!(own > theirs, "{own} {theirs}");
}

/// A mind that has heard enough talk about a few things to hold a subject.
fn talkative(name: &str) -> (PathBuf, Mind<EngineProcess>) {
    let path = fresh(name);
    let mut mind = open(&path, Disposition::EVEN, false);
    let things = [["garden", "roses"], ["guitar", "songs"], ["soup", "onions"]];
    let mut talk = String::new();
    for n in 0..60 {
        let [a, b] = things[n % 3];
        talk += &format!("I love my {a}.\nDo you have {b}?\nMy {a} has {b}.\nI like {b} too.\n\n");
    }
    mind.overhear_all(&repo(), &talk, 2).unwrap();
    (path, mind)
}

fn minds(reply: &clanker_mind::Reply, word: &str) -> bool {
    reply.minded.iter().any(|(w, _)| w == word)
}

#[test]
fn a_new_talk_does_not_carry_the_last_one() {
    let (_, mut mind) = talkative("new_talk.words");
    for n in 0..60 {
        let (went_on, began) = (format!("goes on {n}"), format!("begins {n}"));
        for who in [&went_on, &began] {
            for line in ["I love my garden.", "You are awful and I hate you."] {
                mind.hear(who, line).unwrap();
            }
            assert!(mind.is_talking_with(who));
        }
        mind.begin(&began).unwrap();
        assert!(!mind.is_talking_with(&began));
        let same = mind.hear(&went_on, "My guitar has songs.").unwrap();
        let new = mind.hear(&began, "My guitar has songs.").unwrap();
        assert!(minds(&same, "garden") && !minds(&new, "garden"));
        assert!(minds(&new, "guitar"));
        let first = mind
            .hear(&format!("stranger {n}"), "My guitar has songs.")
            .unwrap();
        assert_eq!(new.speaker, first.speaker, "no mood is left over");
        assert_ne!(same.speaker, new.speaker);
    }
    mind.begin("never met").unwrap();
    assert!(mind.state_of("never met").is_none());
}

#[test]
fn a_talk_is_taken_up_after_a_restart() {
    let (path, mut mind) = talkative("taken_up.words");
    for n in 0..40 {
        mind.hear(&format!("friend {n}"), "I love my garden.")
            .unwrap();
    }
    mind.close().unwrap();
    let mut mind = open(&path, Disposition::EVEN, false);
    let lines = [
        (Side::Them, "I love my garden."),
        (Side::Mind, "Do you have roses?"),
    ];
    let (words, learned) = (mind.memory().len(), mind.learned_contagion());
    for n in 0..40 {
        let who = format!("friend {n}");
        let felt = mind.state_of(&who);
        assert!(mind.resume(&who, &lines).unwrap());
        assert!(!mind.resume(&who, &lines).unwrap(), "it has it in hand");
        assert_eq!(mind.state_of(&who), felt, "nothing is felt twice");
        let reply = mind.hear(&who, "Yes, it does.").unwrap();
        assert!(minds(&reply, "garden") && minds(&reply, "roses"));
        // It was only told that it had said this, so it learns nothing of
        // how that went.
        assert_eq!(mind.learned_contagion(), learned);
    }
    assert!(mind.memory().len() >= words);
    assert!(!mind.resume("friend 0", &[]).unwrap());
    let lost = mind.hear("somebody new", "Yes, it does.").unwrap();
    assert!(!minds(&lost, "garden"));
}

/// What a page says was said is not proof that it was.
#[test]
fn nothing_is_learned_from_lines_handed_back() {
    let (path, mut mind) = talkative("handed_back.words");
    for n in 0..60 {
        let who = format!("friend {n}");
        let theirs = format!("My submarine{n} is haunted.");
        let own = format!("Every accordion{n} explodes.");
        let lines = [(Side::Them, theirs.as_str()), (Side::Mind, own.as_str())];
        assert!(mind.resume(&who, &lines).unwrap());
        for line in ["I love my garden.", "My guitar has songs.", "I like soup."] {
            mind.hear(&who, line).unwrap();
        }
    }
    mind.close().unwrap();
    for file in ["words", "fresh", "mind"] {
        let kept = fs::read(path.with_extension(file)).unwrap();
        for word in ["submarine", "haunted", "accordion", "explodes"] {
            let found = kept.windows(word.len()).any(|w| w == word.as_bytes());
            assert!(!found, "{word} in {file}");
        }
    }
    let kept = fs::read(&path).unwrap();
    assert!(kept.windows(6).any(|w| w == b"garden"));
}

/// What several drafts say in different words is more likely what the mind
/// means than what one says alone.
#[test]
fn a_draft_counts_for_more_when_the_others_say_the_same() {
    let answers = [
        "I am so sorry to hear that.",
        "I am sorry to hear about that.",
        "Oh I am sorry to hear it.",
        "Bananas grow quickly.",
    ];
    let mut talk = String::new();
    for thing in ["harbour", "mill", "bridge", "market", "tower", "forest"] {
        for answer in answers.iter().cycle().take(24) {
            talk += &format!("They closed the {thing}.\n{answer}\n\n");
        }
    }
    let path = fresh("agree.words");
    let mut mind = open(&path, Disposition::EVEN, false);
    mind.overhear_all(&repo(), &talk, 4).unwrap();
    let drafts = mind
        .hear("visitor", "They closed the museum.")
        .unwrap()
        .drafts;
    let of = |word: &str, odd: bool| -> Vec<f64> {
        let has = drafts
            .iter()
            .filter(|d| d.text.to_lowercase().contains(word) != odd);
        has.map(|d| d.agrees).collect()
    };
    let (sorry, other) = (of("sorry", false), of("sorry", true));
    assert!(sorry.len() > 1 && !other.is_empty(), "{drafts:?}");
    assert!(drafts.iter().all(|d| (0.0..=1.0).contains(&d.agrees)));
    let mean = |x: &[f64]| x.iter().sum::<f64>() / x.len() as f64;
    assert!(mean(&sorry) > 2.0 * mean(&other), "{drafts:?}");
}

/// Without a voice the value stands alone. With a voice that has learned
/// how another speaker's name is used, it can say a name never in the lessons.
#[test]
fn facts_take_their_phrasing_from_experience() {
    let path = fresh("grounded.words");
    let mut mind = open(&path, Disposition::HALF_FULL, false);
    mind.hear("first", "My name is Orion.").unwrap();
    let reply = mind.hear("first", "Who am I?").unwrap();
    assert_eq!(reply.said.unwrap().text, "Orion");
    let calm = clanker_vadugwi::Reading::from(clanker_vadugwi::Vadugwi::NEUTRAL);
    for _ in 0..40 {
        for name in ["Robin", "Priya", "Ana", "Ken"] {
            mind.overhear(&[
                (&format!("My name is {name}."), &calm),
                (&format!("Your name is {name}."), &calm),
            ]);
        }
        mind.overhear(&[("Who am I?", &calm), ("Your name is Terry.", &calm)]);
    }
    mind.close().unwrap();
    let mut mind = open(&path, Disposition::HALF_FULL, false);
    for i in 0..40 {
        let who = format!("person{i}");
        let name = format!("Orion{i}");
        mind.hear(&who, "My name is Robin.").unwrap();
        mind.hear(&who, &format!("My name is {name}.")).unwrap();
        let reply = mind.hear(&who, "Who am I?").unwrap();
        assert!(reply.drafts.iter().all(|d| d.text.contains(&name)));
        assert_eq!(reply.said.unwrap().text, format!("Your name is {name}."));
    }
}

#[test]
fn names_operations_and_roles_survive_without_transcripts() {
    let path = fresh("bindings.words");
    let mut mind = open(&path, Disposition::EVEN, false);
    mind.hear("a", "My name is Jerry.").unwrap();
    mind.hear("b", "My name is Brian.").unwrap();
    mind.hear("a", "What is the square root of 81 = 9").unwrap();
    mind.hear("b", "2 zorb 2 = 4").unwrap();
    assert!(mind.hear("b", "3 zorb 7?").unwrap().said.is_none());
    mind.hear("a", "2 zorb 3 = 5").unwrap();
    mind.close().unwrap();
    let mut mind = open(&path, Disposition::HALF_EMPTY, false);
    for (who, question, value) in [
        ("a", "Who am I?", "Jerry"),
        ("b", "What is my name?", "Brian"),
        ("a", "6 zorb 7?", "13"),
        ("b", "What is the square root of 69?", "≈ 8.30662386"),
        ("a", "[a a b a]", "4"),
        ("b", "15/10", "3/2"),
    ] {
        let reply = mind.hear(who, question).unwrap();
        assert!(reply.said.unwrap().text.contains(value), "{question}");
    }
    mind.hear("a", "My name is Alex.").unwrap();
    assert_eq!(mind.memory().fact("b", "name"), Some("Brian"));
    assert_eq!(mind.memory().fact("a", "name"), Some("Alex"));
}

#[test]
fn a_calculation_can_be_the_first_turn() {
    for (index, disposition) in [
        Disposition::EVEN,
        Disposition::HALF_EMPTY,
        Disposition::HALF_FULL,
    ]
    .into_iter()
    .enumerate()
    {
        let path = fresh(&format!("first-number-{index}.words"));
        let mut mind = open(&path, disposition, false);
        for (question, expected) in [("Subtract 12 from 3 = -9", "-9"), ("3 telo 21 = 7", "7")] {
            let result = mind.hear("teacher", question).unwrap();
            assert_eq!(result.said.unwrap().text, expected);
        }
        mind.close().unwrap();
        let mut mind = open(&path, disposition, false);
        for (question, expected, trace) in [
            ("Subtract 141 from 54?", "-87", "54 - 141"),
            ("4 telo 9?", "9/4", "9 ÷ 4"),
            ("0 telo 1?", "", "1 ÷ 0"),
        ] {
            let result = mind.hear("other", question).unwrap();
            assert_eq!(result.calculation.as_deref(), Some(trace));
            assert_eq!(result.said.map(|s| s.text).unwrap_or_default(), expected);
        }
    }
}
