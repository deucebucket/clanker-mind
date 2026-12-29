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
            .is_some_and(|draft| draft.text.to_lowercase().contains(value))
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
