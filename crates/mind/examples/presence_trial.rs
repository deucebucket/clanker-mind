//! Isolated, numeric experiment for experimental presence and dream transfer.
//! The supplied weights are copied into a disposable directory before opening.

#[cfg(not(feature = "experimental-presence"))]
fn main() {
    eprintln!("presence_trial requires --features experimental-presence");
}

#[cfg(feature = "experimental-presence")]
mod lab {
    use clanker_mind::{Disposition, DreamBank, EngineProcess, Mind, Presence, Reply};
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

    static NEXT_SCRATCH: AtomicU64 = AtomicU64::new(0);

    struct Scratch(PathBuf);

    impl Scratch {
        fn new(source: &Path) -> std::io::Result<Self> {
            let nonce = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_err(std::io::Error::other)?
                .as_nanos();
            let path = std::env::temp_dir().join(format!(
                "clanker-presence-trial-{}-{}",
                std::process::id(),
                nonce + NEXT_SCRATCH.fetch_add(1, Ordering::Relaxed) as u128
            ));
            std::fs::create_dir(&path)?;
            std::fs::copy(source, path.join("frozen.words"))?;
            Ok(Self(path))
        }

        fn weights(&self) -> PathBuf {
            self.0.join("frozen.words")
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[derive(Default)]
    struct Comparisons {
        n: usize,
        identical: usize,
        draft_identical: usize,
        words_identical: usize,
        mood_identical: usize,
        control_ns: u128,
        presence_ns: u128,
        last_presence_ns: u128,
        control_drafts: usize,
        presence_drafts: usize,
        control_fit: f64,
        presence_fit: f64,
    }

    impl Comparisons {
        fn add(&mut self, control: &Reply, presence: &Reply, control_ns: u128, presence_ns: u128) {
            self.n += 1;
            self.identical += usize::from(control == presence);
            self.draft_identical += usize::from(control.drafts == presence.drafts);
            self.words_identical += usize::from(
                control.recalled == presence.recalled
                    && control.minded == presence.minded
                    && control.filled == presence.filled,
            );
            self.mood_identical += usize::from(
                control.heard == presence.heard
                    && control.landed == presence.landed
                    && control.speaker == presence.speaker
                    && control.own == presence.own,
            );
            self.control_ns += control_ns;
            self.presence_ns += presence_ns;
            self.last_presence_ns = presence_ns;
            self.control_drafts += control.drafts.len();
            self.presence_drafts += presence.drafts.len();
            self.control_fit += control.drafts.iter().map(|draft| draft.fit).sum::<f64>();
            self.presence_fit += presence.drafts.iter().map(|draft| draft.fit).sum::<f64>();
        }
    }

    fn open_mind(
        engine: &Path,
        weights: &Path,
    ) -> Result<Mind<EngineProcess>, Box<dyn std::error::Error>> {
        Ok(Mind::open(
            weights,
            EngineProcess::start(engine)?,
            Disposition::HALF_FULL,
            false,
        )
        .map_err(|error| format!("{error:?}"))?)
    }

    fn timed_control(
        mind: &mut Mind<EngineProcess>,
        who: &str,
        text: &str,
    ) -> Result<(Reply, u128), Box<dyn std::error::Error>> {
        let start = Instant::now();
        let reply = mind.hear(who, text)?;
        Ok((reply, start.elapsed().as_nanos()))
    }

    fn timed_presence(
        mind: &mut Mind<EngineProcess>,
        presence: &mut Presence,
        bank: &DreamBank,
        text: &str,
    ) -> Result<(Reply, u128), Box<dyn std::error::Error>> {
        let start = Instant::now();
        let reply = mind.hear_present(presence, bank, text)?;
        Ok((reply, start.elapsed().as_nanos()))
    }

    fn compare_expected(
        stats: &mut Comparisons,
        expected: &Reply,
        expected_ns: u128,
        present: &mut Mind<EngineProcess>,
        session: &mut Presence,
        bank: &DreamBank,
        text: &str,
    ) -> Result<Reply, Box<dyn std::error::Error>> {
        let (actual, actual_ns) = timed_presence(present, session, bank, text)?;
        stats.add(expected, &actual, expected_ns, actual_ns);
        Ok(actual)
    }

    pub(super) fn run() -> Result<(), Box<dyn std::error::Error>> {
        let args: Vec<_> = std::env::args().skip(1).collect();
        let [engine_arg, weights_arg] = args.as_slice() else {
            return Err("usage: presence_trial ENGINE_DIR WEIGHTS".into());
        };
        let engine = Path::new(engine_arg);
        let source = Path::new(weights_arg);
        let control_copy = Scratch::new(source)?;
        let presence_copy = Scratch::new(source)?;
        let source_sentence = "The copper lantern glows.";
        let probe_text = "The copper glows brightly.";
        let rows = [
            ("stable-id", "My favorite metal is copper."),
            ("other-id", "I enjoy reading beside the window."),
            ("stable-id", "What is my favorite metal?"),
            ("other-id", "The afternoon is quiet."),
            ("stable-id", "Actually, my favorite metal is silver."),
            ("stable-id", "What is my favorite metal?"),
            ("stable-id", source_sentence),
            ("stable-id", source_sentence),
            ("source-two", source_sentence),
            ("source-two", source_sentence),
            ("probe", probe_text),
        ];
        let mut controls = Vec::with_capacity(rows.len());
        {
            let mut control = open_mind(engine, &control_copy.weights())?;
            for (who, text) in rows {
                controls.push(timed_control(&mut control, who, text)?);
            }
            control.close()?;
        }

        // Open the presence copy only after the control store has been closed.
        let mut present = open_mind(engine, &presence_copy.weights())?;
        let mut bank = DreamBank::default();
        let mut stats = Comparisons::default();
        // A-B-A order exercises separate session state and legacy fact filling.
        let mut alice = present.presence("stable-id");
        let mut bob = present.presence("other-id");
        let mut filled_copper = false;
        let mut filled_silver = false;
        for (index, (who, text)) in rows[..6].iter().enumerate() {
            let session = if *who == "stable-id" {
                &mut alice
            } else {
                &mut bob
            };
            let reply = compare_expected(
                &mut stats,
                &controls[index].0,
                controls[index].1,
                &mut present,
                session,
                &bank,
                text,
            )?;
            if index == 2 {
                filled_copper = reply.filled.is_some()
                    && reply
                        .said
                        .as_ref()
                        .is_some_and(|draft| draft.text.to_lowercase().contains("copper"));
            }
            if index == 5 {
                filled_silver = reply.filled.is_some()
                    && reply
                        .said
                        .as_ref()
                        .is_some_and(|draft| draft.text.to_lowercase().contains("silver"));
            }
        }

        // A second handle with the same id is a distinct session. Drop and
        // reopen it, then measure both the duplicate review and late review.
        drop(alice);
        let mut reopened = present.presence("stable-id");
        let mut independent = present.presence("source-two");
        let _ = compare_expected(
            &mut stats,
            &controls[6].0,
            controls[6].1,
            &mut present,
            &mut reopened,
            &bank,
            source_sentence,
        )?;
        let _ = compare_expected(
            &mut stats,
            &controls[7].0,
            controls[7].1,
            &mut present,
            &mut reopened,
            &bank,
            source_sentence,
        )?;
        let local_reply = present.hear_present(&mut reopened, &bank, probe_text)?;
        let local_pair_words = local_reply
            .recalled
            .iter()
            .filter(|row| row.word == "lantern")
            .count();
        let first_review = reopened.review_pair(&mut bank, "copper", "lantern");
        let duplicate_review = reopened.review_pair(&mut bank, "copper", "lantern");
        let _ = compare_expected(
            &mut stats,
            &controls[8].0,
            controls[8].1,
            &mut present,
            &mut independent,
            &bank,
            source_sentence,
        )?;
        let _ = compare_expected(
            &mut stats,
            &controls[9].0,
            controls[9].1,
            &mut present,
            &mut independent,
            &bank,
            source_sentence,
        )?;
        let second_review = independent.review_pair(&mut bank, "copper", "lantern");
        let support_before = bank.support("copper", "lantern");
        bank.consolidate(Duration::from_secs(60));
        let support_after = bank.support("copper", "lantern");

        // This test sentence is intentionally declarative and contains no
        // pronoun, question, or negation; it probes pair transfer in context.
        let mut probe = present.presence("probe");
        let probe_reply = compare_expected(
            &mut stats,
            &controls[10].0,
            controls[10].1,
            &mut present,
            &mut probe,
            &bank,
            probe_text,
        )?;
        let probe_control_words = controls[10]
            .0
            .recalled
            .iter()
            .filter(|row| matches!(row.word.as_str(), "copper" | "lantern"))
            .count();
        let probe_words = probe_reply
            .recalled
            .iter()
            .filter(|row| matches!(row.word.as_str(), "copper" | "lantern"))
            .count();
        let withdrawn = bank.withdraw("stable-id", "copper", "lantern");
        let support_withdrawn = bank.support("copper", "lantern");
        let failures = (!filled_copper) as usize
            + (!filled_silver) as usize
            + (!first_review) as usize
            + (!second_review) as usize
            + duplicate_review as usize
            + (support_before != 2) as usize
            + (support_after != 2) as usize
            + (!withdrawn) as usize
            + (support_withdrawn >= support_after) as usize;

        println!(
            "turns={} full_reply_equal={} draft_scores_equal={} words_equal={} mood_equal={} drafts_control={} drafts_presence={} fit_sum_control={:.6} fit_sum_presence={:.6} mean_control_ns={} mean_presence_ns={}",
            stats.n,
            stats.identical,
            stats.draft_identical,
            stats.words_identical,
            stats.mood_identical,
            stats.control_drafts,
            stats.presence_drafts,
            stats.control_fit,
            stats.presence_fit,
            stats.control_ns / stats.n.max(1) as u128,
            stats.presence_ns / stats.n.max(1) as u128,
        );
        println!(
            "legacy_fill_copper={} legacy_fill_silver_after_correction={} local_pair_words={} duplicate_review={} first_review={} second_review={} support_before={} support_after_consolidate={} withdraw_succeeded={} support_after_withdraw={}",
            filled_copper as u8,
            filled_silver as u8,
            local_pair_words,
            duplicate_review as u8,
            first_review as u8,
            second_review as u8,
            support_before,
            support_after,
            withdrawn as u8,
            support_withdrawn,
        );
        println!(
            "probe_control_pair_words={} probe_pair_words={} probe_drafts={} probe_latency_ns={} failures={}",
            probe_control_words,
            probe_words,
            probe_reply.drafts.len(),
            stats.last_presence_ns,
            failures,
        );
        Ok(())
    }
}

#[cfg(feature = "experimental-presence")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    lab::run()
}
