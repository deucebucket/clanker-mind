//! Whole-group and boundary checks for training inputs.
use clanker_mind::training::{conversations, lessons};

fn marked_lesson(text: &str) -> Vec<clanker_mind::Lesson> {
    lessons(text)
}

#[test]
fn conversations_keep_only_complete_multiturn_groups() {
    let text = concat!(
        "You found it.\nNo!\n\n",
        "A malformed group starts cleanly.\nThis turn is cut off\nIt would otherwise continue.\n\n",
        "One turn only.\n\n",
        "What did she say?\n\u{201c}I’ll be there!\u{201d}\n\n",
        "Punctuation only.\n...\n\n",
        "The final answer is unfinished and must not survive.\n"
    );
    assert_eq!(
        conversations(text),
        vec![
            vec!["You found it.", "No!"],
            vec!["What did she say?", "\u{201c}I’ll be there!\u{201d}"],
        ]
    );
}

#[test]
fn conversations_split_crlf_and_whitespace_separators() {
    let text =
        "First group.\r\nYes.\r\n \t\r\nSecond group?\r\nNo.\r\n\r\nThird group!\r\nOkay.\r\n";
    assert_eq!(
        conversations(text),
        vec![
            vec!["First group.", "Yes."],
            vec!["Second group?", "No."],
            vec!["Third group!", "Okay."],
        ]
    );
}

#[test]
fn conversations_reject_ellipsis_truncation_and_malformed_groups() {
    for bad in [
        "A proper opening.\nThen it trails...",
        "A proper opening.\nThen it trails…",
        "A proper opening.\n!!!",
        "A proper opening.\nThis turn has no ending",
    ] {
        assert!(conversations(bad).is_empty(), "accepted {bad:?}");
    }
    assert_eq!(
        conversations("Ready?\nNo.\n\nReady?\nYes!")[0],
        vec!["Ready?", "No."]
    );
}

#[test]
fn conversation_parser_handles_a_large_repeated_set() {
    let text = (0..1_000)
        .map(|n| format!("Question {n}?\nAnswer {n}."))
        .collect::<Vec<_>>()
        .join("\r\n \t\r\n");
    let parsed = conversations(&text);
    assert_eq!(parsed.len(), 1_000);
    assert_eq!(parsed[0], vec!["Question 0?", "Answer 0."]);
    assert_eq!(parsed[999], vec!["Question 999?", "Answer 999."]);
}

#[test]
fn tutor_lessons_need_closed_remarks_and_positive_contrasts() {
    let text = concat!(
        "How did it go?\n* It went quite well.\n- went okay.\n\n",
        "A clipped remark\n* That was useful.\n- no.\n\n",
        "No contrast here.\n* That was useful.\n\n",
        "No positive here.\n- not useful.\n\n",
        "Best and good contrast.\n* The work is done!\n+ It is nearly done.\n\n",
        "Positive drafts are unfinished.\n* It looks fine\n- no.\n\n",
        "Bad negative?\n* Yes!\n- I was going to\n\n",
        "Tiny valid exchange?\n* Yes!\n- No.\n"
    );
    let parsed = marked_lesson(text);
    assert_eq!(parsed.len(), 3);
    assert_eq!(parsed[0].remark, "How did it go?");
    assert_eq!(parsed[0].drafts.len(), 2);
    assert_eq!(parsed[0].drafts[0].text, "It went quite well.");
    assert_eq!(parsed[0].drafts[1].text, "went okay.");
    assert_eq!(parsed[1].remark, "Best and good contrast.");
    assert_eq!(parsed[2].remark, "Tiny valid exchange?");
}

#[test]
fn tutor_annotations_do_not_enter_draft_text_and_crlf_separates_lessons() {
    let text = "How are things?\r\n* Quite good!\twrong\r\n- not sure.\tperhaps\r\n \t\r\nWhat now?\r\n+ Keep going.\r\n- stop.\r\n";
    let parsed = marked_lesson(text);
    assert_eq!(parsed.len(), 2);
    assert_eq!(parsed[0].drafts[0].text, "Quite good!");
    assert_eq!(parsed[0].drafts[0].wrong, vec!["wrong"]);
    assert_eq!(parsed[0].drafts[1].text, "not sure.");
    assert_eq!(parsed[0].drafts[1].wrong, vec!["perhaps"]);
    assert_eq!(parsed[1].remark, "What now?");
}

#[test]
fn passages_join_wrapped_crlf_prose_and_drop_an_unfinished_tail() {
    let text = "Dr. A. Smith paid 3.14 dollars\r\nand left by noon.\r\nShe came back.\r\n\r\nThis last paragraph has several words but never reaches a closing mark";
    assert_eq!(
        clanker_memory::passages(text),
        vec![
            "Dr. A. Smith paid 3.14 dollars and left by noon.",
            "She came back.",
        ]
    );
}

#[test]
fn short_and_long_context_survive_without_clipping() {
    for n in [1, 3, 12, 36, 80, 200, 1000] {
        let line = format!("Was the {}harbor open at 3.14 today?", "very ".repeat(n));
        let valid = format!("{line}\r\nYes!\r\n");
        assert_eq!(conversations(&valid), vec![vec![line.as_str(), "Yes!"]]);
        for broken in [
            "we were looking for the.",
            "I went because.",
            "I have (three.",
            "It cost 3.14",
            "When we…",
            "“Where?",
            "My name is.",
            "At the. We waited.",
        ] {
            for group in [
                format!("{line}\n{broken}"),
                format!("{broken}\n{line}"),
                format!("{line}\n{broken}\nYes!"),
            ] {
                assert!(conversations(&group).is_empty(), "{broken}");
            }
        }
    }
}

#[test]
fn an_inquiry_uses_only_available_evidence() {
    use clanker_mind::{Disposition, Mind, Reader};
    use clanker_vadugwi::{Reading, Vadugwi};
    struct Neutral;
    impl Reader for Neutral {
        fn read(&mut self, _: &str) -> std::io::Result<Reading> {
            Ok(Reading::from(Vadugwi::NEUTRAL))
        }
    }
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("inquiry");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mut mind = Mind::open(dir.join("mind.words"), Neutral, Disposition::EVEN, false).unwrap();
    mind.exclude_chat_examples();
    let topic = mind.inquiry("one", "My garden is");
    assert_eq!(topic.gap, "value");
    assert_eq!(mind.question_overlap(&topic, "What is in your garden?"), 1);
    for s in [
        "What time is it?",
        "The garden is ready.",
        "Your garden. What now?",
        "What is the garden...?",
        "Garden?",
    ] {
        assert_eq!(mind.question_overlap(&topic, s), 0, "{s}");
    }
    assert_eq!(mind.inquiry("one", "It?").gap, "reference");
    mind.hear("one", "We planted a garden.").unwrap();
    assert!(mind.inquiry("one", "It?").prior);
    assert!(!mind.inquiry("two", "It?").prior);
    mind.begin("one").unwrap();
    assert_eq!(mind.inquiry("one", "It?").gap, "reference");
    for (s, gap) in [
        ("What is the square root of?", "operand"),
        ("What is the square root of 69?", "closed"),
        ("I was waiting for", "object"),
        ("It's sunny", "open"),
        ("Hello!", "closed"),
        ("I think so.", "closed"),
        ("I forgot the", "noun"),
        ("I wish…", "cut"),
        ("He went because", "clause"),
        ("Who did you go with?", "closed"),
    ] {
        assert_eq!(mind.inquiry("one", s).gap, gap, "{s}");
    }
}
