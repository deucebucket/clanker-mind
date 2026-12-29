//! Read-only comparison of idle fragments and complete drafts from graph cues.
//!
//! Run with a frozen weights file:
//! `cargo run -p clanker-mind --example idle_completion -- store.words [steps] [--show]`
//!
//! This accelerates quiet and dream ticks without sleeping. Sampled calls to
//! `speak` use each path word alone and the sorted whole path as one combined
//! unordered cue. Generated fragments and drafts are never read, taught, or
//! fed into another cue. `--show` prints
//! at most three real drafts per mode for inspection; none are written to the
//! store. Measures are structural and lexical only, never semantic success.

use clanker_dynamics::Params;
use clanker_memory::{boundary, Boundary, Cue, IdleCycle, MemoryStore, Subject};
use clanker_vadugwi::Vadugwi;
use std::collections::{BTreeSet, HashSet};
use std::time::Duration;

const DRAFTS_PER_CUE: usize = 1;
const SHOWN_PER_MODE: usize = 3;
const SPEAK_STRIDE: u64 = 128;

#[derive(Default)]
struct DraftCounts {
    cues: usize,
    speak_abstentions: usize,
    drafts: usize,
    boundary_closed: usize,
    parser_action: usize,
    closed_drafts: usize,
    unsupported_endings: usize,
    path_relevant: usize,
    copied_path_words: usize,
    copied_fragment_words: usize,
    draft_token_words: usize,
    repetitions: usize,
    distinct_drafts: HashSet<u64>,
}

#[derive(Default)]
struct Counts {
    attempts: usize,
    no_idle_output: usize,
    idle_outputs: usize,
    empty_fragments: usize,
    fragment_boundary_closed: usize,
    fragment_parser_action: usize,
    fragment_closed: usize,
    fragment_path_relevant: usize,
    fragment_path_words: usize,
    fragment_token_words: usize,
    speak_sampled_outputs: usize,
    speak_skipped_outputs: usize,
    individual: DraftCounts,
    combined: DraftCounts,
}

fn tokens(text: &str) -> Vec<String> {
    text.split(|c: char| !(c.is_alphanumeric() || c == '\'' || c == '\u{2019}'))
        .map(|word| {
            word.replace('\u{2019}', "'")
                .trim_matches('\'')
                .to_lowercase()
        })
        .filter(|word| !word.is_empty())
        .collect()
}

fn hash(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

fn structural_evidence(store: &MemoryStore, text: &str) -> (bool, bool, bool) {
    let boundary_closed = boundary(text) == Boundary::Closed;
    let parser_action = store.parse(text).action.is_some();
    (
        boundary_closed,
        parser_action,
        boundary_closed && parser_action,
    )
}

fn speak_sample(tick: u64) -> bool {
    tick.is_multiple_of(SPEAK_STRIDE)
}

fn inspect(
    store: &MemoryStore,
    counts: &mut Counts,
    thought: &clanker_memory::Reflection,
    tick: u64,
    show: bool,
    mode: &str,
    shown: &mut usize,
) {
    let path: BTreeSet<_> = thought.path.iter().cloned().collect();
    let fragment_tokens: BTreeSet<_> = thought.fragment.iter().cloned().collect();
    counts.idle_outputs += 1;
    if thought.fragment.is_empty() {
        counts.empty_fragments += 1;
    } else {
        let fragment = thought.fragment.join(" ");
        let (boundary_closed, parser_action, closed) = structural_evidence(store, &fragment);
        counts.fragment_boundary_closed += usize::from(boundary_closed);
        counts.fragment_parser_action += usize::from(parser_action);
        counts.fragment_closed += usize::from(closed);
        let path_hits = thought
            .fragment
            .iter()
            .filter(|word| path.contains(*word))
            .count();
        counts.fragment_path_relevant += usize::from(path_hits > 0);
        counts.fragment_path_words += path_hits;
        counts.fragment_token_words += thought.fragment.len();
    }

    if !speak_sample(tick) {
        counts.speak_skipped_outputs += 1;
        return;
    }
    counts.speak_sampled_outputs += 1;

    // Three independent word cues are compared with one sorted combined
    // association cue. No generated text becomes a cue.
    let path_words = path;
    let mut display = Display { show, mode, shown };
    for cue_word in &thought.path {
        inspect_cue(
            store,
            &path_words,
            &fragment_tokens,
            cue_word,
            &mut counts.individual,
            "individual",
            &mut display,
        );
    }
    let combined_words: Vec<_> = path_words.iter().cloned().collect();
    let combined = combined_words.join(" ");
    inspect_cue(
        store,
        &path_words,
        &fragment_tokens,
        &combined,
        &mut counts.combined,
        "whole-path",
        &mut display,
    );
}

struct Display<'a> {
    show: bool,
    mode: &'a str,
    shown: &'a mut usize,
}
fn inspect_cue(
    store: &MemoryStore,
    path: &BTreeSet<String>,
    fragment_tokens: &BTreeSet<String>,
    cue_text: &str,
    counts: &mut DraftCounts,
    cue_kind: &str,
    display: &mut Display<'_>,
) {
    counts.cues += 1;
    let neutral = Vadugwi::NEUTRAL;
    let mut subject = Subject::default();
    subject.hear(cue_text);
    let cue = Cue {
        text: cue_text,
        felt: neutral,
        earlier: None,
        subject: &subject,
        state: neutral,
        target: neutral,
    };
    let recalled = store.recall("", &cue, usize::MAX, &Params::default());
    let drafts = store.speak(&cue, &recalled, DRAFTS_PER_CUE);
    if drafts.is_empty() {
        counts.speak_abstentions += 1;
    }
    for (score, draft) in drafts {
        let words = tokens(&draft);
        let path_hits = words.iter().filter(|word| path.contains(*word)).count();
        let fragment_hits = words
            .iter()
            .filter(|word| fragment_tokens.contains(*word))
            .count();
        counts.drafts += 1;
        let (boundary_closed, parser_action, closed) = structural_evidence(store, &draft);
        counts.boundary_closed += usize::from(boundary_closed);
        counts.parser_action += usize::from(parser_action);
        counts.closed_drafts += usize::from(closed);
        counts.unsupported_endings += usize::from(store.ending_count(&words) == 0);
        counts.path_relevant += usize::from(path_hits > 0);
        counts.copied_path_words += path_hits;
        counts.copied_fragment_words += fragment_hits;
        counts.draft_token_words += words.len();
        counts.repetitions += usize::from(!counts.distinct_drafts.insert(hash(&draft)));
        if display.show && *display.shown < SHOWN_PER_MODE {
            let mode = display.mode;
            println!("  {mode} {cue_kind} cue={cue_text:?} score={score:.3} draft={draft:?}");
            *display.shown += 1;
        }
    }
}

fn report(mode: &str, counts: &Counts) {
    println!(
        "{mode}: attempts={} idle_abstentions={} outputs={} empty_fragments={} fragment_boundary_closed={} fragment_parser_action={} fragment_both_closed={} fragment_path_relevant={}/{} fragment_path_word_hits={}/{} speak_sampled_outputs={} speak_skipped_outputs={}",
        counts.attempts,
        counts.no_idle_output,
        counts.idle_outputs,
        counts.empty_fragments,
        counts.fragment_boundary_closed,
        counts.fragment_parser_action,
        counts.fragment_closed,
        counts.fragment_path_relevant,
        counts.idle_outputs.saturating_sub(counts.empty_fragments),
        counts.fragment_path_words,
        counts.fragment_token_words,
        counts.speak_sampled_outputs,
        counts.speak_skipped_outputs,
    );
    for (kind, draft) in [
        ("individual", &counts.individual),
        ("whole_path", &counts.combined),
    ] {
        println!(
            "{mode}/{kind}: graph_cues={} speak_abstentions={} drafts={} draft_words={} boundary_closed={} parser_action={} both_closed={} unsupported_endings={} path_relevant={}/{} copied_path_words={} copied_fragment_words={} repeated={} distinct_hashes={}",
            draft.cues,
            draft.speak_abstentions,
            draft.drafts,
            draft.draft_token_words,
            draft.boundary_closed,
            draft.parser_action,
            draft.closed_drafts,
            draft.unsupported_endings,
            draft.path_relevant,
            draft.drafts,
            draft.copied_path_words,
            draft.copied_fragment_words,
            draft.repetitions,
            draft.distinct_drafts.len(),
        );
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.is_empty() || args.len() > 3 {
        return Err("idle_completion store.words [steps] [--show]".into());
    }
    let steps = match args.get(1).map(String::as_str) {
        Some(value) if value != "--show" => value.parse()?,
        _ => 1280_usize,
    };
    let show = args.iter().any(|arg| arg == "--show");
    let store = MemoryStore::open(&args[0]).map_err(|error| format!("{error:?}"))?;
    let before = (store.len(), store.ties(), store.talk_ties());
    let mut quiet_cycle = IdleCycle::default();
    let mut quiet = Counts::default();
    let mut dream = Counts::default();
    let (mut quiet_shown, mut dream_shown) = (0, 0);

    for tick in 1..=steps as u64 {
        let elapsed = Duration::from_secs(3 * tick);
        let (counts, mode, shown) = if IdleCycle::dreaming(elapsed) {
            (&mut dream, "dream", &mut dream_shown)
        } else {
            (&mut quiet, "quiet", &mut quiet_shown)
        };
        counts.attempts += 1;
        if let Some(out) = quiet_cycle.step(&store, tick, 3000 * tick, elapsed) {
            inspect(&store, counts, &out.thought, tick, show, mode, shown);
        } else {
            counts.no_idle_output += 1;
        }
    }
    assert_eq!(before, (store.len(), store.ties(), store.talk_ties()));
    println!(
        "read-only accelerated sample: steps={steps}; speak sampled every {SPEAK_STRIDE} ticks; recall limit=usize::MAX, speak limit={DRAFTS_PER_CUE} per cue, params=Params::default(); 3 individual word cues plus 1 sorted whole-path cue per sample; boundary and parser action reported separately; lexical overlap is not semantic evidence"
    );
    report("quiet", &quiet);
    report("dream", &dream);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lexical_measurements_are_stable_and_normalized() {
        assert_eq!(
            tokens("Key, KEY; oak's."),
            vec!["key".to_owned(), "key".to_owned(), "oak's".to_owned()]
        );
        assert_eq!(hash("same draft"), hash("same draft"));
        assert_ne!(hash("same draft"), hash("other draft"));
    }

    #[test]
    fn structural_terminal_check_requires_a_closing_mark() {
        assert_eq!(boundary("A short thought."), Boundary::Closed);
        assert_eq!(boundary("A question?  "), Boundary::Closed);
        assert_eq!(boundary("A phrase without a close"), Boundary::Open);
        assert_eq!(boundary("A phrase,"), Boundary::Cut);
    }

    #[test]
    fn accelerated_modes_use_quiet_and_dream_time_only() {
        assert!(!IdleCycle::dreaming(Duration::ZERO));
        for tick in 1..=18 {
            assert!(IdleCycle::dreaming(Duration::from_secs(60 + tick % 18)));
        }
    }

    #[test]
    fn expensive_speech_sample_is_uniformly_subsampled() {
        let sampled: Vec<_> = (1..=9600).filter(|tick| speak_sample(*tick)).collect();
        assert_eq!(sampled.len(), 75);
        assert!(sampled
            .windows(2)
            .all(|pair| pair[1] - pair[0] == SPEAK_STRIDE));
    }
}
