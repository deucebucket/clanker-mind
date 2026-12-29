#![cfg(feature = "experimental-presence")]

//! Presence conversations are volatile and independent. The fixture is
//! deterministic so these tests exercise state boundaries, not V8 readings.

use clanker_memory::Recalled;
use clanker_mind::{Disposition, DreamBank, Mind, Presence, Reader, Reply};
use clanker_vadugwi::{Class, Phase, Reading, Sorted, Vadugwi};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

struct Fixture {
    fail_at: AtomicUsize,
    calls: AtomicUsize,
}

impl Fixture {
    fn arm_failure(&self, call: usize) {
        self.calls.store(0, Ordering::SeqCst);
        self.fail_at.store(call, Ordering::SeqCst);
    }
}

impl Reader for Fixture {
    fn read(&mut self, text: &str) -> io::Result<Reading> {
        let call = self.calls.fetch_add(1, Ordering::SeqCst) + 1;
        if self
            .fail_at
            .compare_exchange(call, 0, Ordering::SeqCst, Ordering::SeqCst)
            .is_ok()
        {
            return Err(io::Error::other("one-shot fixture failure"));
        }
        let mut felt = Vadugwi::NEUTRAL;
        if text.to_lowercase().contains("warm") {
            felt.v = 190;
        } else if text.to_lowercase().contains("cold") {
            felt.v = 62;
        }
        let words = text
            .split(|c: char| !c.is_alphanumeric() && c != '\'')
            .filter(|word| !word.is_empty())
            .map(|word| Sorted {
                word: word.to_lowercase(),
                class: match word.to_lowercase().as_str() {
                    "my" | "i" => Class::SelfRef,
                    "your" | "you" => Class::OtherRef,
                    "not" | "never" => Class::Negator,
                    _ => Class::Neutral,
                },
                phase: Phase::Gas,
            })
            .collect();
        Ok(Reading { felt, words })
    }
}

static NEXT: AtomicUsize = AtomicUsize::new(0);

fn path(label: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "presence-{label}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    for candidate in [
        path.clone(),
        path.with_extension("mind"),
        path.with_extension("fresh"),
    ] {
        let _ = fs::remove_file(candidate);
    }
    path
}

fn open(path: &Path) -> Mind<Fixture> {
    Mind::open(
        path,
        Fixture {
            fail_at: AtomicUsize::new(0),
            calls: AtomicUsize::new(0),
        },
        Disposition::EVEN,
        false,
    )
    .unwrap()
}

fn seeded(label: &str) -> (PathBuf, Mind<Fixture>) {
    let path = path(label);
    let mut mind = open(&path);
    mind.read_book(
        "Copper rests. A lantern shines. Warmth rises. Silver reflects. \
         A window opens. Brass rings. A vessel stands. Quiet gardens grow. \
         My favorite metal is copper. My favorite color is blue. \
         My secret code is amber. Little stones rest beside paper.",
    )
    .unwrap();
    (path, mind)
}

fn answer_contains(reply: &Reply, value: &str) -> bool {
    reply.filled.is_some()
        && reply
            .said
            .as_ref()
            .is_some_and(|draft| draft.text.to_lowercase().contains(&value.to_lowercase()))
}

fn recalled<'a>(reply: &'a Reply, word: &str) -> Option<&'a Recalled> {
    reply.recalled.iter().find(|item| item.word == word)
}

fn seed_pair(mind: &mut Mind<Fixture>, bank: &DreamBank, session: &mut Presence) {
    mind.hear_present(
        session,
        bank,
        "The quiet garden opens beside the copper lantern.",
    )
    .unwrap();
    mind.hear_present(
        session,
        bank,
        "The quiet garden opens beside the copper lantern.",
    )
    .unwrap();
}

#[test]
fn separate_chats_interleave_and_match_fresh_chat_replies_without_sidecar_writes() {
    let (path, mut mind) = seeded("isolation");
    let bank = DreamBank::default();
    let weights_before = fs::read(&path).unwrap();
    let sidecar = path.with_extension("mind");
    let sidecar_before = fs::read(&sidecar).unwrap();

    let mut a1 = mind.presence("same-source");
    let mut b = mind.presence("third-source");
    let a_first = mind
        .hear_present(&mut a1, &bank, "The copper lantern glows warmly.")
        .unwrap();
    let b_first = mind
        .hear_present(&mut b, &bank, "The silver window shines brightly.")
        .unwrap();
    let _ = mind
        .hear_present(&mut a1, &bank, "The brass vessel stands nearby.")
        .unwrap();
    drop(a1);

    let mut a2 = mind.presence("same-source");
    let a_second_chat = mind
        .hear_present(&mut a2, &bank, "The copper lantern glows warmly.")
        .unwrap();
    let mut b2 = mind.presence("third-source");
    let b_second_chat = mind
        .hear_present(&mut b2, &bank, "The silver window shines brightly.")
        .unwrap();

    assert_eq!(
        a_first, a_second_chat,
        "a reopened source starts a fresh chat"
    );
    assert_eq!(
        b_first, b_second_chat,
        "the interleaved chat is independent"
    );
    assert_eq!(fs::read(&path).unwrap(), weights_before);
    assert_eq!(fs::read(sidecar).unwrap(), sidecar_before);
}

#[test]
fn same_turn_claims_corrections_incomplete_values_and_private_claims() {
    let (_, mut mind) = seeded("claims");
    let bank = DreamBank::default();
    let mut chat = mind.presence("alice");

    let same_turn = mind
        .hear_present(
            &mut chat,
            &bank,
            "My favorite metal is copper. What is my favorite metal?",
        )
        .unwrap();
    assert!(answer_contains(&same_turn, "copper"), "{same_turn:?}");

    mind.hear_present(&mut chat, &bank, "My favorite metal is.")
        .unwrap();
    let after_incomplete = mind
        .hear_present(&mut chat, &bank, "What is my favorite metal?")
        .unwrap();
    assert!(
        answer_contains(&after_incomplete, "copper"),
        "{after_incomplete:?}"
    );

    mind.hear_present(&mut chat, &bank, "My favorite color is blue.")
        .unwrap();
    mind.hear_present(&mut chat, &bank, "Actually, my favorite metal is silver.")
        .unwrap();
    let corrected = mind
        .hear_present(&mut chat, &bank, "What is my favorite metal?")
        .unwrap();
    let unrelated = mind
        .hear_present(&mut chat, &bank, "What is my favorite color?")
        .unwrap();
    assert!(answer_contains(&corrected, "silver"), "{corrected:?}");
    assert!(answer_contains(&unrelated, "blue"), "{unrelated:?}");

    let mut private = mind.presence("alice");
    mind.hear_present(&mut private, &bank, "My secret code is amber.")
        .unwrap();
    let mut other_chat = mind.presence("alice");
    let withheld = mind
        .hear_present(&mut other_chat, &bank, "What is my secret code?")
        .unwrap();
    assert!(
        withheld.filled.is_none(),
        "private fact leaked: {withheld:?}"
    );
}

#[test]
fn reader_failure_restores_presence_and_late_tail_words_can_be_reviewed() {
    let (_, mut mind) = seeded("recovery");
    let mut bank = DreamBank::default();
    let mut chat = mind.presence("recovering-source");
    mind.reader().arm_failure(2); // fail in `lands`, after the first read
    assert!(mind
        .hear_present(&mut chat, &bank, "The copper lantern glows warmly.")
        .is_err());
    let first = mind
        .hear_present(&mut chat, &bank, "The copper lantern glows warmly.")
        .unwrap();
    let mut fresh = mind.presence("recovering-source");
    let control = mind
        .hear_present(&mut fresh, &bank, "The copper lantern glows warmly.")
        .unwrap();
    assert_eq!(first, control);

    let mut late = mind.presence("late");
    let long = format!(
        "{}The copper lantern glows warmly.",
        "A maple grows near a quiet pond. ".repeat(60)
    );
    mind.hear_present(&mut late, &bank, &long).unwrap();
    assert!(late.review_pair(&mut bank, "copper", "lantern"));
    let question = format!(
        "{}What happened to the copper?",
        "The red bridge crosses the river. ".repeat(60)
    );
    let answer = mind.hear_present(&mut late, &bank, &question).unwrap();
    assert!(recalled(&answer, "lantern").is_some_and(|r| r.theirs));
}

#[test]
fn only_independent_reviews_dream_and_withdrawal_blocks_stale_replay() {
    let (_, mut mind) = seeded("dream");
    let mut bank = DreamBank::default();
    let mut source_one = mind.presence("source-one");
    seed_pair(&mut mind, &bank, &mut source_one);
    let local_probe = mind
        .hear_present(&mut source_one, &bank, "The copper glows brightly.")
        .unwrap();
    let local = recalled(&local_probe, "lantern").expect("local late-tail association");
    assert!(local.theirs && local.strength > 0.0, "{local:?}");
    assert!(!local_probe.recalled.iter().any(|row| row.word == "copper"));

    assert!(source_one.review_pair(&mut bank, "copper", "lantern"));
    assert_eq!(bank.support("copper", "lantern"), 1);
    let mut repeated_same_source = mind.presence("source-one");
    seed_pair(&mut mind, &bank, &mut repeated_same_source);
    assert!(!repeated_same_source.review_pair(&mut bank, "copper", "lantern"));
    assert_eq!(bank.support("copper", "lantern"), 1);

    let mut source_two = mind.presence("source-two");
    seed_pair(&mut mind, &bank, &mut source_two);
    // A question or an incomplete tail does not teach a transferable tie.
    let mut source_bad = mind.presence("source-bad");
    mind.hear_present(&mut source_bad, &bank, "The copper lantern glows?")
        .unwrap();
    mind.hear_present(&mut source_bad, &bank, "The copper lantern")
        .unwrap();
    assert!(!source_bad.review_pair(&mut bank, "copper", "lantern"));
    assert!(source_two.review_pair(&mut bank, "copper", "lantern"));
    assert_eq!(bank.support("copper", "lantern"), 2);

    assert!(!bank.consolidate(Duration::from_secs(59)));
    let mut before_wake = mind.presence("probe-before");
    let before = mind
        .hear_present(&mut before_wake, &bank, "The copper glows brightly.")
        .unwrap();
    assert!(recalled(&before, "lantern").is_none());
    assert!(bank.consolidate(Duration::from_secs(60)));
    let mut after_wake = mind.presence("probe-after");
    let after = mind
        .hear_present(&mut after_wake, &bank, "The copper glows brightly.")
        .unwrap();
    let dream = recalled(&after, "lantern").expect("corroborated dream transfer");
    assert!(
        !dream.theirs,
        "dream transfer must be distinguishable: {dream:?}"
    );
    assert!(
        dream.strength > 0.0 && dream.strength < local.strength,
        "local={local:?}, dream={dream:?}"
    );

    // An unrelated local fact remains available after withdrawing the pair.
    mind.hear_present(&mut source_one, &bank, "My favorite color is blue.")
        .unwrap();
    assert!(!source_one.review_pair(&mut bank, "copper", "lantern"));
    assert!(bank.withdraw("source-one", "copper", "lantern"));
    assert_eq!(bank.support("copper", "lantern"), 1);
    assert!(!source_one.review_pair(&mut bank, "copper", "lantern"));
    let mut stale_replay = mind.presence("source-one");
    seed_pair(&mut mind, &bank, &mut stale_replay);
    assert!(!stale_replay.review_pair(&mut bank, "copper", "lantern"));
    assert!(bank.consolidate(Duration::from_secs(60)));

    let unrelated = mind
        .hear_present(&mut source_one, &bank, "What is my favorite color?")
        .unwrap();
    assert!(answer_contains(&unrelated, "blue"), "{unrelated:?}");
    let mut after_withdraw = mind.presence("probe-withdrawn");
    let withdrawn = mind
        .hear_present(&mut after_withdraw, &bank, "The copper glows brightly.")
        .unwrap();
    assert!(recalled(&withdrawn, "lantern").is_none());
}

#[test]
fn forecasts_are_conditional_and_never_become_observations() {
    let mut mind = open(&path("conditional"));
    mind.compose_replies(false);
    let bank = DreamBank::default();
    let mut chat = mind.presence("garage");
    let mut other = mind.presence("garage");
    let attempt = |mind: &mut Mind<Fixture>,
                   chat: &mut Presence,
                   topic: &str,
                   line: &str,
                   outcome: Option<bool>| {
        mind.hear_present(chat, &bank, line).unwrap();
        assert!(mind.review_attempt(chat, topic, outcome), "{line}");
        assert!(!mind.review_attempt(chat, topic, outcome));
    };
    let failed = "The engine won't start.";
    let worked = "The engine started.";
    attempt(&mut mind, &mut chat, "engine", failed, Some(false));
    assert_eq!(chat.forecast("engine").unwrap().next, 0.5);
    for _ in 0..12 {
        attempt(&mut mind, &mut chat, "engine", failed, Some(false));
        attempt(
            &mut mind,
            &mut chat,
            "engine",
            "I replaced the engine battery.",
            None,
        );
        attempt(&mut mind, &mut chat, "engine", worked, Some(true));
        attempt(&mut mind, &mut chat, "engine", failed, Some(false));
    }
    let before = chat.forecast("engine").unwrap();
    assert!(!before.observed && before.next < 0.1);
    for text in [
        "Will the engine start?",
        "I replaced the engine",
        "I never replaced the engine battery.",
        "I will replace the engine battery.",
    ] {
        mind.hear_present(&mut chat, &bank, text).unwrap();
        assert!(!mind.review_attempt(&mut chat, "engine", None));
        assert_eq!(chat.forecast("engine").unwrap(), before);
    }
    attempt(
        &mut mind,
        &mut chat,
        "radio",
        "The radio stopped.",
        Some(false),
    );
    assert_eq!(chat.forecast("engine").unwrap(), before);
    attempt(
        &mut mind,
        &mut chat,
        "engine",
        "The mechanic replaced the engine battery.",
        None,
    );
    let after = chat.forecast("engine").unwrap();
    assert!(!after.observed && after.next > 0.9);
    assert_eq!(after.transitions, before.transitions);
    assert_eq!(after, chat.forecast("engine").unwrap());
    assert!(other.forecast("engine").is_none());
    attempt(&mut mind, &mut other, "engine", worked, Some(true));
    assert_eq!(after, chat.forecast("engine").unwrap());
    attempt(&mut mind, &mut chat, "engine", failed, Some(false));
    attempt(
        &mut mind,
        &mut chat,
        "engine",
        "The mechanic replaced the engine battery.",
        None,
    );
    let corrected = chat.forecast("engine").unwrap();
    assert!(!corrected.observed && corrected.next < after.next);
    assert!(after.context_trust > 0.9);
    assert!(corrected.context_trust < after.context_trust);
    assert!(corrected.adapted < after.adapted);
    assert_eq!(corrected.transitions, after.transitions + 1);
}

#[test]
fn freezing_weights_retains_context_without_learning_new_word_pairs() {
    let (_, mut mind) = seeded("freeze");
    let mut bank = DreamBank::default();
    let mut chat = mind.presence("freeze");
    chat.freeze_weights();
    mind.hear_present(&mut chat, &bank, "My favorite metal is copper.")
        .unwrap();
    seed_pair(&mut mind, &bank, &mut chat);
    assert!(!chat.review_pair(&mut bank, "copper", "lantern"));
    let r = mind
        .hear_present(&mut chat, &bank, "What is my favorite metal?")
        .unwrap();
    assert!(answer_contains(&r, "copper"));
    let mut control = mind.presence("normal");
    seed_pair(&mut mind, &bank, &mut control);
    assert!(control.review_pair(&mut bank, "copper", "lantern"));
}

#[test]
fn older_role_retrieval_is_chat_scoped_and_preserves_original_witnesses() {
    let mut mind = open(&path("older-roles"));
    mind.compose_replies(false);
    let bank = DreamBank::default();
    for (verb, object) in [
        ("repaired", "fence"),
        ("planted", "oak"),
        ("cleaned", "shelf"),
        ("wrapped", "present"),
        ("returned", "pencil"),
        ("delivered", "package"),
        ("locked", "shed"),
        ("counted", "coins"),
    ] {
        for gap in [0, 1, 4, 5, 17, 101] {
            let mut chat = mind.presence("repeat");
            chat.freeze_weights();
            chat.enable_roles();
            let mut stranger = mind.presence("repeat");
            stranger.enable_roles();
            let q = format!("Who {verb} the {object}?");
            let report = format!("Dara {verb} the {object}.");
            mind.hear_present(&mut chat, &bank, &report).unwrap();
            for turn in 0..gap {
                let distractor = match turn % 3 {
                    0 => format!("Niko {verb} the wagon."),
                    1 => format!("Jules photographed the {object}."),
                    _ => "The sea was calm today.".into(),
                };
                mind.hear_present(&mut chat, &bank, &distractor).unwrap();
            }
            mind.hear_present(&mut stranger, &bank, &q).unwrap();
            assert!(stranger.role_receipt().is_none());
            for repeat in 0..3 {
                mind.hear_present(&mut chat, &bank, &q).unwrap();
                let r = chat
                    .role_receipt()
                    .unwrap_or_else(|| panic!("{report} {q}"));
                assert_eq!(r.older, repeat == 0 && gap > 4);
                assert_eq!(r.witnesses, [("dara".into(), 1)]);
            }
            mind.hear_present(&mut chat, &bank, &format!("Jules {verb} the {object}."))
                .unwrap();
            mind.hear_present(&mut chat, &bank, &q).unwrap();
            assert_eq!(
                chat.role_receipt().unwrap().witnesses,
                [("dara".into(), 1), ("jules".into(), gap + 5)]
            );
        }
    }
}

#[test]
fn unsupported_reports_never_supply_a_role() {
    let mut mind = open(&path("unsupported-roles"));
    mind.compose_replies(false);
    let bank = DreamBank::default();
    for (base, verb, obj) in [
        ("move", "moved", "rock"),
        ("polish", "polished", "mirror"),
        ("paint", "painted", "hall"),
        ("order", "ordered", "tea"),
    ] {
        for report in [
            format!("Dara never {verb} the {obj}."),
            format!("Dara will {base} the {obj}."),
            format!("Did Dara {base} the {obj}?"),
            format!("If Dara {verb} the {obj}, I would know."),
            format!("Dara {verb} the {obj}?"),
            format!("Dara {verb} the {obj} and"),
            format!("Dara {verb} the {obj}..."),
            format!("“Dara {verb} the {obj}.”"),
            format!("Dara {verb} the other {obj}."),
        ] {
            let mut chat = mind.presence("s");
            chat.enable_roles();
            mind.hear_present(&mut chat, &bank, &report).unwrap();
            mind.hear_present(&mut chat, &bank, &format!("Who {verb} the {obj}?"))
                .unwrap();
            assert!(chat.role_receipt().is_none(), "{report}");
        }
    }
}

#[test]
fn self_conflicts_need_an_explicit_current_record_and_correct_owner() {
    let mut mind = open(&path("disagreements"));
    mind.compose_replies(false);
    let bank = DreamBank::default();
    let mut chat = mind.presence("shared");
    let mut other = mind.presence("shared");
    chat.enable_roles();
    other.enable_roles();
    for (key, value, alternate) in [
        ("name", "Clanker", "Robin"),
        ("color", "green", "purple"),
        ("city", "London", "Paris"),
        ("metal", "silver", "copper"),
    ] {
        let claim = format!("Your {key} is {alternate}.");
        mind.hear_present(&mut chat, &bank, &claim).unwrap();
        assert!(chat.disagreements().is_empty());
        mind.know_self(key, value).unwrap();
        mind.hear_present(&mut chat, &bank, &claim).unwrap();
        let [d] = chat.disagreements() else {
            panic!("{claim}")
        };
        assert_eq!(
            (&*d.initialized, &*d.reported, &*d.attribute),
            (value, alternate, key)
        );
        assert!(other.disagreements().is_empty());
        for line in [
            format!("Your {key} is {}.", value.to_uppercase()),
            format!("My {key} is {alternate}."),
            format!("Your {key} was {alternate}."),
            format!("Your {key} is not {alternate}."),
            format!("Is your {key} {alternate}?"),
            format!("Your {key} is {alternate}?"),
            format!("“Your {key} is {alternate}.”"),
            format!("If your {key} is {alternate}, tell me."),
            format!("Your {key} is {alternate} or {value}."),
            format!("Your {key} is {alternate}..."),
        ] {
            mind.hear_present(&mut chat, &bank, &line).unwrap();
            assert!(chat.disagreements().is_empty(), "{line}");
        }
        mind.hear_present(&mut other, &bank, &claim).unwrap();
        assert_eq!(other.disagreements()[0].initialized, value);
        mind.hear_present(&mut other, &bank, "Hello.").unwrap();
    }
}

#[test]
fn retractions_follow_the_right_actor_and_object_across_demotion() {
    let mut mind = open(&path("withdraw"));
    mind.compose_replies(false);
    let bank = DreamBank::default();
    for (verb, root) in [
        ("moved", "move"),
        ("painted", "paint"),
        ("opened", "open"),
        ("washed", "wash"),
    ] {
        for gap in [0, 5, 43] {
            for negative in ["did not", "didn't"] {
                let mut chat = mind.presence("a");
                let mut other = mind.presence("a");
                for c in [&mut chat, &mut other] {
                    c.enable_roles();
                    for thing in ["box", "door"] {
                        mind.hear_present(c, &bank, &format!("Dara {verb} the {thing}."))
                            .unwrap();
                    }
                }
                for _ in 0..gap {
                    mind.hear_present(&mut chat, &bank, "Rain fell.").unwrap();
                }
                let q = format!("Who {verb} the box?");
                mind.hear_present(
                    &mut chat,
                    &bank,
                    &format!("Jules {negative} {root} the box."),
                )
                .unwrap();
                mind.hear_present(&mut chat, &bank, &q).unwrap();
                assert_eq!(chat.role_receipt().unwrap().witnesses.len(), 1);
                mind.hear_present(
                    &mut chat,
                    &bank,
                    &format!("Dara {negative} {root} the box."),
                )
                .unwrap();
                mind.hear_present(&mut chat, &bank, &q).unwrap();
                let r = chat.role_receipt().unwrap();
                assert!(r.witnesses.is_empty(), "{verb} {negative} {r:?}");
                assert_eq!(r.withdrawn, [("dara".into(), gap + 5)]);
                mind.hear_present(&mut other, &bank, &q).unwrap();
                assert_eq!(
                    other.role_receipt().unwrap().witnesses,
                    [("dara".into(), 1)]
                );
                mind.hear_present(&mut chat, &bank, &format!("Who {verb} the door?"))
                    .unwrap();
                assert_eq!(chat.role_receipt().unwrap().witnesses, [("dara".into(), 2)]);
                mind.hear_present(
                    &mut chat,
                    &bank,
                    &format!("Actually, Jules {verb} the door."),
                )
                .unwrap();
                mind.hear_present(&mut chat, &bank, &format!("Who {verb} the door?"))
                    .unwrap();
                let r = chat.role_receipt().unwrap();
                assert_eq!(r.witnesses, [("jules".into(), gap + 8)]);
                assert_eq!(r.withdrawn, [("dara".into(), gap + 8)]);
            }
        }
    }
}

#[test]
fn time_modifiers_bind_to_a_clause_from_either_side() {
    let mut mind = open(&path("times"));
    mind.compose_replies(false);
    let bank = DreamBank::default();
    for (verb, object) in [
        ("painted", "wall"),
        ("fixed", "hinge"),
        ("opened", "store"),
        ("washed", "car"),
        ("locked", "door"),
        ("filled", "bottle"),
    ] {
        for start in [false, true] {
            for comma in ["", ","] {
                for first in ["today", "yesterday"] {
                    let second = if first == "today" {
                        "yesterday"
                    } else {
                        "today"
                    };
                    let mut chat = mind.presence("time");
                    chat.enable_roles();
                    let format_clause = |subject: &str, time: &str, front: bool, end: &str| {
                        if front {
                            format!("{time}{comma} {subject} {verb} the {object}{end}")
                        } else {
                            format!("{subject} {verb} the {object}{comma} {time}{end}")
                        }
                    };
                    let a = format_clause("Dara", first, start, ".");
                    let b = format_clause("Cole", second, !start, ".");
                    mind.hear_present(&mut chat, &bank, &a).unwrap();
                    let q = format!("Who {verb} the {object}?");
                    mind.hear_present(&mut chat, &bank, &q).unwrap();
                    assert_eq!(
                        chat.role_receipt()
                            .unwrap_or_else(|| panic!("{a}"))
                            .bindings,
                        [("dara".into(), Some(first.into()), 1)]
                    );
                    mind.hear_present(&mut chat, &bank, &b).unwrap();
                    for _ in 0..6 {
                        mind.hear_present(&mut chat, &bank, "It started raining.")
                            .unwrap();
                    }
                    for (time, name, n) in [(first, "dara", 1), (second, "cole", 3)] {
                        for front in [false, true] {
                            let ask = format_clause("Who", time, front, "?");
                            mind.hear_present(&mut chat, &bank, &ask).unwrap();
                            assert_eq!(
                                chat.role_receipt()
                                    .unwrap_or_else(|| panic!("{a} {b} {ask}"))
                                    .bindings,
                                [(name.into(), Some(time.into()), n)]
                            );
                        }
                    }
                    mind.hear_present(&mut chat, &bank, &q).unwrap();
                    assert_eq!(chat.role_receipt().unwrap().witnesses.len(), 2);
                    let repair = format!("Actually, {}", format_clause("Jules", first, start, "."));
                    mind.hear_present(&mut chat, &bank, &repair).unwrap();
                    mind.hear_present(&mut chat, &bank, &q).unwrap();
                    let r = chat.role_receipt().unwrap();
                    assert_eq!(r.witnesses, [("cole".into(), 3), ("jules".into(), 15)]);
                    assert_eq!(r.withdrawn, [("dara".into(), 15)]);
                }
            }
        }
    }
}

#[test]
fn reviewed_past_forms_transfer_to_new_actors_without_crossing_events() {
    use clanker_memory::PastForms;
    let mut mind = open(&path("past-school"));
    mind.compose_replies(false);
    let bank = DreamBank::default();
    let mut school = PastForms::default();
    for (root, past) in [
        ("take", "took"),
        ("win", "won"),
        ("draw", "drew"),
        ("find", "found"),
        ("bring", "brought"),
        ("steal", "stole"),
        ("choose", "chose"),
        ("write", "wrote"),
        ("break", "broke"),
        ("sell", "sold"),
        ("buy", "bought"),
        ("hide", "hid"),
    ] {
        let (one, two, query, control) = match root {
            "write" => ("poem", "song", "letter", "novel"),
            "draw" => ("portrait", "map", "flower", "castle"),
            "break" => ("glass", "window", "plate", "vase"),
            "win" => ("race", "prize", "game", "match"),
            _ => ("parcel", "trophy", "bell", "painting"),
        };
        let a = format!("Iris did {root} the {one}.");
        let b = format!("Iris {past} the {one}.");
        assert!(!school.contrast(1, &a, &b.replace("Iris", "Jane")));
        assert!(!school.contrast(1, &a, &b.replace(one, "cup")));
        assert!(!school.contrast(1, &a, b.trim_end_matches('.')));
        assert!(!school.contrast(1, &a, &b.replace('.', "?")));
        assert!(school.contrast(1, &a, &b), "{a} {b}");
        assert!(!school.contrast(1, &a, &b));
        assert_eq!(school.resolve(root), None);
        let c = format!("Tess did {root} the {two}.");
        assert!(school.contrast(2, &c, &format!("Tess watched the {two}.")));
        assert_eq!(school.resolve(root), None);
        assert!(school.contrast(2, &c, &format!("Tess {past} the {two}.")));
        assert_eq!(school.resolve(root), Some(past));
        for taught in [false, true] {
            for neg in ["didn't", "did not"] {
                let mut chat = mind.presence("test");
                chat.enable_roles();
                if taught {
                    chat.use_forms(&school);
                }
                chat.freeze_weights();
                for x in [query, control] {
                    mind.hear_present(&mut chat, &bank, &format!("Ada {past} the {x}."))
                        .unwrap();
                }
                mind.hear_present(&mut chat, &bank, &format!("Ada {neg} {root} the {query}."))
                    .unwrap();
                for x in [query, control] {
                    mind.hear_present(&mut chat, &bank, &format!("Who {past} the {x}?"))
                        .unwrap();
                    let r = chat.role_receipt().unwrap_or_else(|| panic!("{past} {x}"));
                    assert_eq!(r.witnesses.is_empty(), taught && x == query);
                }
            }
        }
    }
}

#[test]
fn uncertainty_retains_evidence_and_is_bound_to_chat_actor_and_time() {
    let mut mind = open(&path("doubt"));
    mind.compose_replies(false);
    let bank = DreamBank::default();
    for (actor, verb, object) in [
        ("Dara", "painted", "door"),
        ("Mara", "washed", "box"),
        ("Jules", "opened", "gate"),
    ] {
        for doubt in [
            "I am unsure if that was true.",
            "I’m uncertain whether it is accurate!",
            "I'm not certain that this happened.",
            "I doubt that was correct.",
            "I am not sure whether that happened.",
        ] {
            for gap in [0, 7, 32] {
                let mut chat = mind.presence("same");
                let mut other = mind.presence("same");
                let report = format!("Yesterday, {actor} {verb} the {object}.");
                let query = format!("Who {verb} the {object} yesterday?");
                let today = format!("Who {verb} the {object} today?");
                for c in [&mut chat, &mut other] {
                    c.enable_roles();
                    for text in [&format!("Today, Cole {verb} the {object}."), &report] {
                        mind.hear_present(c, &bank, text).unwrap();
                    }
                }
                mind.hear_present(&mut chat, &bank, doubt).unwrap();
                for _ in 0..gap {
                    mind.hear_present(&mut chat, &bank, "The rain stopped.")
                        .unwrap();
                }
                mind.hear_present(&mut chat, &bank, &query).unwrap();
                let r = chat.role_receipt().unwrap();
                assert!(r.witnesses.is_empty(), "{report} {doubt} {r:?}");
                assert!(r.withdrawn.is_empty());
                assert_eq!(r.revisions.len(), 1);
                let revision = &r.revisions[0];
                assert_eq!(revision.actor, actor.to_lowercase());
                assert_eq!(revision.when.as_deref(), Some("yesterday"));
                assert_eq!(
                    (revision.report, revision.doubt, revision.resolved),
                    (2, 3, None)
                );
                assert_eq!(r.older, gap > 4);
                mind.hear_present(&mut other, &bank, &query).unwrap();
                let untouched = other.role_receipt().unwrap();
                assert!(untouched.revisions.is_empty());
                assert_eq!(untouched.witnesses, [(actor.to_lowercase(), 2)]);
                mind.hear_present(&mut chat, &bank, &today).unwrap();
                let intact = chat.role_receipt().unwrap();
                assert!(intact.revisions.is_empty());
                assert_eq!(intact.witnesses, [("cole".into(), 1)]);
                mind.hear_present(&mut chat, &bank, &report).unwrap();
                mind.hear_present(&mut chat, &bank, &query).unwrap();
                let restored = chat.role_receipt().unwrap();
                assert_eq!(restored.witnesses, [(actor.to_lowercase(), 6 + gap)]);
                assert_eq!(restored.revisions[0].resolved, Some(6 + gap));
            }
        }
    }
}

#[test]
fn uncertainty_does_not_cross_unresolved_references_or_other_speakers() {
    let mut mind = open(&path("doubt_scope"));
    mind.compose_replies(false);
    let bank = DreamBank::default();
    let report = "Dara opened the door.";
    let q = "Who opened the door?";
    let doubt = "I am unsure if that was true.";
    for history in [
        vec![report, "He is unsure if that was true."],
        vec![report, "I am sure that was true."],
        vec![report, "I am not unsure if that was true."],
        vec![report, "I am unsure whether it was painted."],
        vec![report, "I doubt Cole opened the box."],
        vec![report, "I am unsure if that was true?"],
        vec![report, "I was unsure if that was true."],
        vec![report, "'I am unsure if that was true'."],
        vec![report, "“I am unsure if that was true.”"],
        vec![report, "I am unsure if that was true"],
        vec![report, "The weather changed.", doubt],
        vec![report, q, doubt],
        vec![report, "Cole opened the box.", doubt],
        vec!["Cole opened the box. Dara opened the door.", doubt],
        vec![report, "Dara opened the door. Cole opened the box.", doubt],
    ] {
        let mut chat = mind.presence("local");
        chat.enable_roles();
        for text in &history {
            mind.hear_present(&mut chat, &bank, text).unwrap();
        }
        mind.hear_present(&mut chat, &bank, q).unwrap();
        let r = chat.role_receipt().unwrap();
        assert!(r.revisions.is_empty(), "{history:?} {r:?}");
        assert_eq!(r.witnesses.len(), 1);
        assert_eq!(r.witnesses[0].0, "dara");
    }
}

#[test]
fn uncertainty_reaches_inquiry_without_becoming_a_denial() {
    let mut mind = open(&path("inquiry_source"));
    mind.compose_replies(false);
    let bank = DreamBank::default();
    let mut chat = mind.presence("local");
    chat.enable_roles();
    let q = "Who opened the door?";
    mind.hear_present(&mut chat, &bank, "Dara opened the door.")
        .unwrap();
    for (text, gap) in [
        ("I doubt it happened.", Some("uncertain")),
        ("Dara did not open the door.", Some("withdrawn")),
        ("Dara opened the door.", None),
        ("Cole opened the door.", Some("conflict")),
        ("Actually, Jules opened the door.", None),
    ] {
        mind.hear_present(&mut chat, &bank, text).unwrap();
        assert!(chat.role_inquiry().is_none());
        mind.hear_present(&mut chat, &bank, q).unwrap();
        let inquiry = chat.role_inquiry();
        assert_eq!(inquiry.as_ref().map(|i| i.gap), gap, "{text}");
        if let Some(i) = inquiry {
            assert_eq!(mind.question_overlap(&i, q), 2);
            assert_eq!(mind.question_overlap(&i, "Who opened the box?"), 1);
            assert_eq!(mind.question_overlap(&i, "Who painted the box?"), 0);
            assert_eq!(mind.question_overlap(&i, "Dara opened the door."), 0);
        }
    }
}

#[test]
fn frozen_self_answers_distinguish_told_initialized_corrected_and_other_owners() {
    let (_, mut mind) = seeded("ownership");
    let bank = DreamBank::default();
    for (key, told, initialized, corrected) in [
        ("metal", "iron", "lead", "gold"),
        ("city", "Berlin", "Paris", "Rome"),
        ("color", "pink", "green", "blue"),
        ("name", "Alex", "Rae", "Jo"),
    ] {
        let question = format!("What is your {key}?");
        mind.hear("source", &format!("Your {key} is {told}."))
            .unwrap();
        let mut original = mind.presence("observer");
        original.freeze_weights();
        let original_reply = mind.hear_present(&mut original, &bank, &question).unwrap();
        assert!(answer_contains(&original_reply, told), "{key}");
        let mut trial = mind.presence("observer");
        trial.freeze_weights();
        trial.guard_possessions();
        assert!(trial.ownership_guard(&question).active());
        let unknown = mind.hear_present(&mut trial, &bank, &question).unwrap();
        assert!(unknown.filled.is_none(), "{key}");
        for verified in [initialized, corrected] {
            mind.know_self(key, verified).unwrap();
            mind.hear_present(&mut trial, &bank, &format!("Your {key} is {told}."))
                .unwrap();
            mind.hear_present(&mut trial, &bank, &format!("My {key} is {told}."))
                .unwrap();
            let mine = mind
                .hear_present(&mut trial, &bank, &format!("What is my {key}?"))
                .unwrap();
            assert!(answer_contains(&mine, told), "{key}");
            let answer = mind.hear_present(&mut trial, &bank, &question).unwrap();
            assert!(answer_contains(&answer, verified), "{key}");
            let mut stranger = mind.presence("separate");
            stranger.freeze_weights();
            stranger.guard_possessions();
            let other = mind
                .hear_present(&mut stranger, &bank, &format!("What is my {key}?"))
                .unwrap();
            assert!(other.filled.is_none(), "{key}");
        }
    }
}

#[test]
fn learned_attributes_do_not_resurrect_legacy_facts_or_cross_conversation_boundaries() {
    let (path, mut mind) = seeded("mixed-attributes");
    let before = fs::read(&path).unwrap();
    let bank = DreamBank::default();
    let mut school = clanker_memory::Attributes::default();
    for (i, line) in include_str!("../../../tools/attribute_aliases.tsv")
        .lines()
        .enumerate()
    {
        let (left, right) = line.split_once('\t').unwrap();
        assert!(school.contrast(i as u64, left, right));
    }
    for noun in ["ferry", "studio", "cat", "island", "company", "village"] {
        let mut a = mind.presence("same");
        let mut b = mind.presence("same");
        for chat in [&mut a, &mut b] {
            chat.freeze_weights();
            chat.use_attributes(&school);
        }
        let ask = format!("What is my {noun}'s name?");
        let mut send =
            |chat: &mut Presence, text: &str| mind.hear_present(chat, &bank, text).unwrap();
        send(&mut a, &format!("My {noun}'s name is Selene."));
        send(&mut b, &format!("My {noun} is called Ember."));
        send(&mut a, &format!("My {noun} is named Vega."));
        send(&mut a, &format!("My {noun} looks lovely today."));
        assert!(answer_contains(&send(&mut a, &ask), "Vega"));
        send(&mut a, &format!("My {noun} is not named Vega."));
        for _ in 0..3 {
            let denied = send(&mut a, &ask);
            assert!(denied.filled.is_none() && denied.said.is_none());
            assert!(answer_contains(&send(&mut b, &ask), "Ember"));
        }
        send(&mut a, &format!("My {noun} is called Luna."));
        assert!(answer_contains(&send(&mut a, &ask), "Luna"));
        send(&mut a, "I withdraw that name.");
        assert!(send(&mut a, &ask).said.is_none());
        send(&mut a, &format!("My {noun}’s name is Nova."));
        assert!(answer_contains(&send(&mut a, &ask), "Nova"));
        assert!(answer_contains(&send(&mut b, &ask), "Ember"));
    }
    assert_eq!(before, fs::read(path).unwrap());
}
