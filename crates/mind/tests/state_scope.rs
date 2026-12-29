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

#[test]
fn reports_belong_to_one_chat_and_carry_the_source_reading() {
    use clanker_mind::{Disposition, DreamBank, Mind};
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../clanker");
    let file = Path::new(env!("CARGO_TARGET_TMPDIR")).join("state-reports.words");
    for ext in ["words", "fresh", "mind"] {
        let _ = std::fs::remove_file(file.with_extension(ext));
    }
    let mut reader = EngineProcess::start(&root).unwrap();
    let mut store = MemoryStore::open(&file).unwrap();
    for text in [
        "We feel happy.",
        "She seems happy.",
        "We feel sad.",
        "They are sad.",
    ] {
        store.read(text, &reader.read(text).unwrap());
    }
    store.settle().unwrap();
    drop(store);
    let mut mind = Mind::open(&file, reader, Disposition::HALF_FULL, false).unwrap();
    mind.compose_replies(false);
    let bank = DreamBank::default();
    let mut a = mind.presence("same");
    let mut b = mind.presence("same");
    let mut control = mind.presence("same");
    for c in [&mut a, &mut b, &mut control] {
        c.freeze_weights();
    }
    a.enable_reports();
    b.enable_reports();
    let q = "How did I say I felt?";
    let first = mind.hear_present(&mut a, &bank, "I'm not happy.").unwrap();
    mind.hear_present(&mut control, &bank, "I am happy.")
        .unwrap();
    for c in [&mut b, &mut control] {
        mind.hear_present(c, &bank, q).unwrap();
        assert!(c.state_report().is_none());
    }
    mind.hear_present(&mut b, &bank, "I feel sad.").unwrap();
    for _ in 0..9 {
        for c in [&mut a, &mut b] {
            mind.hear_present(c, &bank, "The sky grew dark.").unwrap();
        }
    }
    for c in [&mut a, &mut b] {
        mind.hear_present(c, &bank, q).unwrap();
    }
    let report = a.state_report().unwrap();
    assert_eq!(report.turn, 1);
    assert_eq!(report.felt, first.heard.felt);
    assert_eq!(report.predicate, "happy");
    assert!(report.negated);
    let report = b.state_report().unwrap();
    assert_eq!(report.turn, 2);
    assert_eq!(report.predicate, "sad");
    assert!(!report.negated);
    mind.hear_present(&mut a, &bank, "How do you think I feel about it?")
        .unwrap();
    assert!(a.state_report().is_none());
    let mut fresh = mind.presence("same");
    fresh.enable_reports();
    mind.hear_present(&mut fresh, &bank, q).unwrap();
    assert!(fresh.state_report().is_none());
}

#[test]
fn separate_lessons_survive_rest_and_supply_audited_drafts_only_in_frozen_trials() {
    use clanker_mind::{Disposition, DreamBank, Mind};
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../clanker");
    let file = Path::new(env!("CARGO_TARGET_TMPDIR")).join("state-challenges.words");
    for ext in ["words", "fresh", "mind"] {
        let _ = std::fs::remove_file(file.with_extension(ext));
    }
    let mut reader = EngineProcess::start(&root).unwrap();
    let mut store = MemoryStore::open(&file).unwrap();
    for sentence in [
        "You said you were outside.",
        "You said you were not ready.",
        "You were not alone.",
        "They were happy.",
        "The passengers were happy.",
        "The runners felt happy.",
        "The musicians felt happy.",
        "They were not happy.",
        "The men were not happy.",
        "My friends were sad.",
        "The crowd felt sad.",
    ] {
        store.read(sentence, &reader.read(sentence).unwrap());
    }
    store.fade();
    store.settle().unwrap();
    drop(store);
    let mut mind = Mind::open(&file, reader, Disposition::HALF_FULL, false).unwrap();
    assert_eq!(mind.memory().report_edges("sad")[1..], [0; 4]);
    assert_eq!(mind.memory().report_edges("happy")[1..], [2, 2, 2, 0]);
    let bank = DreamBank::default();
    for (frozen, compete) in [(true, false), (true, true), (false, true)] {
        let mut chat = mind.presence("trial");
        if frozen {
            chat.freeze_weights();
        }
        if compete {
            chat.compete_reports();
        } else {
            chat.enable_reports();
        }
        mind.compose_replies(false);
        mind.hear_present(&mut chat, &bank, "I feel happy.")
            .unwrap();
        mind.hear_present(&mut chat, &bank, "I am not happy.")
            .unwrap();
        mind.compose_replies(true);
        let turn = mind
            .hear_present(&mut chat, &bank, "How did I say I felt?")
            .unwrap();
        let report = chat.state_report().unwrap();
        assert!(report.negated);
        assert_eq!(report.turn, 2);
        let matched = turn.drafts.iter().any(|d| report.supports_draft(&d.text));
        assert_eq!(matched, frozen && compete);
    }
}

#[test]
fn actual_chat_readings_change_associations_and_survive_each_reopen() {
    use clanker_mind::{Disposition, Mind};
    use clanker_vadugwi::Vadugwi;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../clanker");
    let file = Path::new(env!("CARGO_TARGET_TMPDIR")).join("word-chat.words");
    for ext in ["words", "fresh", "mind"] {
        let _ = std::fs::remove_file(file.with_extension(ext));
    }
    let mut bank = MemoryStore::open(&file).unwrap();
    let mut reader = EngineProcess::start(&root).unwrap();
    bank.read(
        "The fountain is blue.",
        &reader.read("The fountain is blue.").unwrap(),
    );
    bank.settle().unwrap();
    drop(bank);
    let mut mind = Mind::open(&file, reader, Disposition::EVEN, false).unwrap();
    mind.exclude_chat_examples();
    mind.compose_replies(false);
    let mut sums = [0.; 7];
    let mut values = std::collections::BTreeSet::new();
    for (i, text) in [
        "I love my new bicycle!",
        "I hate that bicycle.",
        "Someone stole my bicycle!",
        "I finally found the bicycle.",
        "My bicycle is broken again.",
        "I am happy because my bicycle works.",
    ]
    .iter()
    .enumerate()
    {
        let reply = mind.hear("example", text).unwrap();
        let reading = reply.heard.felt.to_raw();
        for (sum, value) in sums.iter_mut().zip(reading) {
            *sum += value;
        }
        let reopened = MemoryStore::open(&file).unwrap();
        let item = reopened.entry("bicycle").unwrap();
        assert_eq!(item, mind.memory().entry("bicycle").unwrap());
        assert_eq!(item.weight as usize, i + 1);
        assert_eq!(
            item.feeling,
            Vadugwi::from_raw(&sums.map(|v| v / (i + 1) as f64))
        );
        assert_eq!(item.classes.iter().map(|x| x.1).sum::<u32>(), item.weight);
        values.insert(item.feeling.to_bytes());
        println!(
            "bicycle {} heard {:?} stored {:?}",
            item.weight,
            reading,
            item.feeling.to_bytes()
        );
    }
    assert!(values.len() >= 3);
}

#[test]
fn unfilled_state_roles_stay_in_one_frozen_conversation() {
    use clanker_memory::Inquiry;
    use clanker_mind::{Disposition, DreamBank, Mind};
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../clanker");
    let file = Path::new(env!("CARGO_TARGET_TMPDIR")).join("inquiry-isolation.words");
    for ext in ["words", "fresh", "mind"] {
        let _ = std::fs::remove_file(file.with_extension(ext));
    }
    let reader = EngineProcess::start(&root).unwrap();
    let mut mind = Mind::open(&file, reader, Disposition::HALF_FULL, false).unwrap();
    mind.compose_replies(false);
    let bank = DreamBank::default();
    let mut a = mind.presence("same");
    let mut b = mind.presence("same");
    let mut c = mind.presence("different");
    let q = "How did I say I felt?";
    for chat in [&mut a, &mut b, &mut c] {
        chat.freeze_weights();
        chat.guard_reports();
        chat.track_inquiry();
    }
    mind.hear_present(&mut a, &bank, q).unwrap();
    assert_eq!(a.inquiry(), Inquiry::Open);
    assert_eq!(b.inquiry(), Inquiry::Idle);
    for chat in [&mut b, &mut c] {
        mind.hear_present(chat, &bank, q).unwrap();
        assert_eq!(chat.inquiry(), Inquiry::Open);
        mind.hear_present(chat, &bank, "I prefer not to discuss my feelings.")
            .unwrap();
        assert_eq!(chat.inquiry(), Inquiry::Closed);
    }
    // Other windows cannot age, resolve or suppress the original request.
    mind.hear_present(&mut a, &bank, q).unwrap();
    assert_eq!(a.inquiry(), Inquiry::Waiting);
    mind.hear_present(&mut b, &bank, q).unwrap();
    assert_eq!(b.inquiry(), Inquiry::Closed);
    let mut fresh = mind.presence("same");
    fresh.freeze_weights();
    fresh.guard_reports();
    fresh.track_inquiry();
    mind.hear_present(&mut fresh, &bank, q).unwrap();
    assert_eq!(fresh.inquiry(), Inquiry::Open);
}

#[test]
fn event_reports_stay_local_across_turns_and_after_reopening() {
    use clanker_memory::Inquiry;
    use clanker_mind::{Disposition, DreamBank, Mind};
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../clanker");
    let file = Path::new(env!("CARGO_TARGET_TMPDIR")).join("event-reports.words");
    for ext in ["words", "fresh", "mind"] {
        let _ = std::fs::remove_file(file.with_extension(ext));
    }
    let mut reader = EngineProcess::start(&root).unwrap();
    let mut store = MemoryStore::open(&file).unwrap();
    for w in ["happy", "sad"] {
        for subject in ["We feel", "She seems", "They are", "I felt"] {
            let line = format!("{subject} {w}.");
            store.read(&line, &reader.read(&line).unwrap());
        }
    }
    store.settle().unwrap();
    drop(store);
    let before = std::fs::read(&file).unwrap();
    let mut mind = Mind::open(&file, reader, Disposition::HALF_FULL, false).unwrap();
    mind.compose_replies(false);
    let bank = DreamBank::default();
    let mut a = mind.presence("same");
    let mut b = mind.presence("same");
    let mut plain = mind.presence("same");
    for chat in [&mut a, &mut b, &mut plain] {
        chat.freeze_weights();
        chat.guard_reports();
    }
    a.bind_events();
    b.bind_events();
    let q = "How did I feel about the trip?";
    let first = mind
        .hear_present(&mut a, &bank, "I felt happy about the trip.")
        .unwrap();
    mind.hear_present(&mut plain, &bank, "I felt happy about the trip.")
        .unwrap();
    mind.hear_present(&mut plain, &bank, q).unwrap();
    assert!(plain.state_report().is_none());
    mind.hear_present(&mut b, &bank, q).unwrap();
    assert_eq!(b.inquiry(), Inquiry::Open);
    mind.hear_present(&mut b, &bank, "I felt sad about the trip.")
        .unwrap();
    assert_eq!(b.inquiry(), Inquiry::Supplied);
    for _ in 0..24 {
        for chat in [&mut a, &mut b] {
            mind.hear_present(chat, &bank, "I felt happy about the concert.")
                .unwrap();
        }
    }
    mind.hear_present(&mut a, &bank, q).unwrap();
    mind.hear_present(&mut b, &bank, q).unwrap();
    let r = a.state_report().unwrap();
    assert_eq!((r.predicate.as_str(), r.turn), ("happy", 1));
    assert_eq!(r.felt, first.heard.felt);
    assert_eq!(b.state_report().unwrap().predicate, "sad");
    // Both windows refer to the same visitor and the same event. Only
    // the speaker in the first window declined this conversation.
    mind.hear_present(&mut a, &bank, "I won't discuss the trip.")
        .unwrap();
    for _ in 0..6 {
        mind.hear_present(&mut a, &bank, "I felt sad about the concert.")
            .unwrap();
    }
    mind.hear_present(&mut a, &bank, q).unwrap();
    assert_eq!(a.inquiry(), Inquiry::Closed);
    assert!(a.state_report().is_none());
    assert!(!a.report_gap_open());
    mind.hear_present(&mut b, &bank, q).unwrap();
    assert_eq!(b.state_report().unwrap().predicate, "sad");
    mind.hear_present(&mut a, &bank, "I am ready to discuss the trip.")
        .unwrap();
    mind.hear_present(&mut a, &bank, q).unwrap();
    assert_eq!(a.inquiry(), Inquiry::Known);
    assert_eq!(a.state_report().unwrap().turn, 1);
    mind.hear_present(&mut a, &bank, "Don't ask me about the airport.")
        .unwrap();
    mind.hear_present(&mut a, &bank, "How did I feel about the airport?")
        .unwrap();
    assert_eq!(a.inquiry(), Inquiry::Closed);
    assert!(!a.report_gap_open());
    // Only happy and sad have supporting lessons here. Even an
    // unfamiliar correction should invalidate the matching old feeling.
    for topic in [
        "arrival",
        "departure",
        "ceremony",
        "visit",
        "opening",
        "journey",
    ] {
        let observation = format!("I felt happy about the morning {topic}.");
        let question = format!("How did I feel about the morning {topic}?");
        let different = format!("How did I feel about the evening {topic}?");
        for unfamiliar in ["uneasy", "startled", "nostalgic", "uncertain"] {
            let correction = format!("Correction, I felt {unfamiliar} about the morning {topic}.");
            for between in [false, true] {
                let mut trial = mind.presence("same");
                trial.freeze_weights();
                trial.bind_events();
                mind.hear_present(&mut trial, &bank, &observation).unwrap();
                if between {
                    mind.hear_present(
                        &mut trial,
                        &bank,
                        &format!("I felt sad about the evening {topic}."),
                    )
                    .unwrap();
                }
                mind.hear_present(&mut trial, &bank, &correction).unwrap();
                mind.hear_present(&mut trial, &bank, &question).unwrap();
                assert!(trial.state_report().is_none(), "{correction}");
                mind.hear_present(&mut trial, &bank, "How did I say I felt?")
                    .unwrap();
                assert_ne!(
                    trial.state_report().map(|r| r.predicate.as_str()),
                    Some("happy")
                );
                if between {
                    mind.hear_present(&mut trial, &bank, &different).unwrap();
                    assert_eq!(trial.state_report().unwrap().predicate, "sad");
                }
                mind.hear_present(
                    &mut trial,
                    &bank,
                    &format!("Correction, I felt not sad about the morning {topic}."),
                )
                .unwrap();
                mind.hear_present(&mut trial, &bank, &question).unwrap();
                let replaced = trial.state_report().unwrap();
                assert_eq!(replaced.predicate, "sad");
                assert!(replaced.negated);
            }
        }
    }
    drop((a, b, plain, mind));
    assert_eq!(before, std::fs::read(&file).unwrap());
    let mut reopened = Mind::open(
        &file,
        EngineProcess::start(&root).unwrap(),
        Disposition::HALF_FULL,
        false,
    )
    .unwrap();
    reopened.compose_replies(false);
    let mut fresh = reopened.presence("same");
    fresh.freeze_weights();
    fresh.bind_events();
    reopened.hear_present(&mut fresh, &bank, q).unwrap();
    assert!(fresh.state_report().is_none());
    assert_eq!(fresh.inquiry(), Inquiry::Open);
}
