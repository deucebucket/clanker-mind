//! Compare observed next-speaker readings against numeric history baselines.
#![cfg_attr(not(feature = "experimental-deliberation"), allow(dead_code))]

#[cfg(not(feature = "experimental-deliberation"))]
fn main() {
    eprintln!("stack_trial requires --features experimental-deliberation");
}

#[cfg(feature = "experimental-deliberation")]
mod lab {
    use std::collections::{HashSet, VecDeque};
    use std::path::Path;

    use clanker_dynamics::{receive, Params};
    use clanker_mind::experiences::{Episode, Experience, Stack};
    use clanker_mind::{Disposition, EngineProcess, Reader};
    use clanker_vadugwi::Vadugwi;

    const VARIANTS: usize = 3;
    const SPEAKERS: usize = 2;
    const MAX_HISTORY: usize = 128;

    #[derive(Clone, Debug, PartialEq, Eq)]
    struct Turn {
        stack: Stack,
        landed: Vadugwi,
    }

    #[derive(Clone, Debug)]
    struct Talk {
        turns: Vec<Turn>,
    }

    #[derive(Clone, Debug, PartialEq, Eq, Hash)]
    struct TurnKey {
        whole: [u8; 7],
        parts: Vec<([u8; 7], u8)>,
        landed: [u8; 7],
    }

    #[derive(Clone)]
    struct Stored {
        talk: usize,
        at: usize,
        episode: Episode,
        landed: Vadugwi,
    }

    type Samples = [[Vec<Stored>; SPEAKERS]; VARIANTS];

    #[derive(Default)]
    struct Scores {
        n: usize,
        squared: f64,
        collisions: usize,
    }

    impl Scores {
        fn add(&mut self, predicted: Vadugwi, actual: Vadugwi, collisions: usize) {
            self.n += 1;
            self.squared += predicted.distance_sq(actual, &[1.0; 7]);
            self.collisions += collisions;
        }

        fn rmse(&self) -> f64 {
            (self.squared / (self.n.max(1) * 7) as f64).sqrt()
        }
    }

    fn whole_only(stack: &Stack) -> Stack {
        let marks = stack.parts.last().map_or(0, |(_, marks)| *marks);
        Stack {
            whole: stack.whole,
            parts: vec![(stack.whole, marks)],
        }
    }

    fn read_talks(engine: &mut impl Reader, path: &Path) -> std::io::Result<Vec<Talk>> {
        let source = std::fs::read_to_string(path)?;
        let mut unique = HashSet::new();
        let mut talks = Vec::new();
        for block in source.split("\n\n") {
            let mut turns = Vec::new();
            for text in block.lines().filter(|line| !line.trim().is_empty()) {
                let whole = engine.read(text)?.felt;
                let landed = engine.lands(text)?.felt;
                let stack = Stack::read(engine, text, whole)?;
                turns.push(Turn { stack, landed });
            }
            if turns.len() < 3 {
                continue;
            }
            let key: Vec<_> = turns
                .iter()
                .map(|turn| TurnKey {
                    whole: turn.stack.whole.to_bytes(),
                    parts: turn
                        .stack
                        .parts
                        .iter()
                        .map(|(felt, marks)| (felt.to_bytes(), *marks))
                        .collect(),
                    landed: turn.landed.to_bytes(),
                })
                .collect();
            if unique.insert(key) {
                talks.push(Talk { turns });
            }
        }
        Ok(talks)
    }

    fn make_samples(talks: &[Talk], disposition: Disposition) -> Vec<Samples> {
        let params = Params::default().with_outlook(disposition.outlook);
        talks
            .iter()
            .enumerate()
            .map(|(talk_id, talk)| {
                let mut variants: Samples =
                    std::array::from_fn(|_| std::array::from_fn(|_| Vec::new()));
                for at in 0..talk.turns.len().saturating_sub(1) {
                    let role = at % SPEAKERS;
                    let input = &talk.turns[at].stack;
                    let reply = &talk.turns[at + 1].stack;
                    let before = disposition.baseline;
                    let landed = talk.turns[at].landed;
                    let after = receive(before, landed, &params);
                    let inputs = [whole_only(input), input.clone(), input.clone()];
                    let replies = [whole_only(reply), reply.clone(), reply.clone()];
                    for variant in 0..VARIANTS {
                        let (before, after) = if variant == 2 {
                            (before, after)
                        } else {
                            (before, before)
                        };
                        variants[variant][role].push(Stored {
                            talk: talk_id,
                            at,
                            episode: Episode::new(
                                inputs[variant].clone(),
                                Some(replies[variant].clone()),
                                before,
                                after,
                            ),
                            landed,
                        });
                    }
                }
                variants
            })
            .collect()
    }

    fn bounded_history(
        samples: &[Samples],
        before_talk: usize,
        variant: usize,
        role: usize,
    ) -> VecDeque<Stored> {
        let mut history = VecDeque::new();
        for talk in samples.iter().take(before_talk) {
            for item in &talk[variant][role] {
                history.push_back(item.clone());
                if history.len() > MAX_HISTORY {
                    history.pop_front();
                }
            }
        }
        history
    }

    fn materialize(history: &VecDeque<Stored>, disposition: Disposition) -> Experience {
        let mut experience = Experience::default();
        let mut previous_talk = None;
        for item in history {
            let follows = previous_talk == Some(item.talk);
            experience.observe(item.episode.clone(), item.landed, disposition, follows);
            previous_talk = Some(item.talk);
        }
        experience
    }

    fn mean_with_prior(experience: &Experience, prior: Vadugwi) -> Vadugwi {
        let mut sum = prior.to_raw();
        let mut count = 1.0;
        for observed in experience
            .episodes()
            .iter()
            .filter_map(|episode| episode.observed)
        {
            for (total, value) in sum.iter_mut().zip(observed.to_raw()) {
                *total += value;
            }
            count += 1.0;
        }
        Vadugwi::from_raw(&sum.map(|value| value / count))
    }

    fn evaluate(talks: &[Talk], samples: &[Samples], disposition: Disposition) -> [Scores; 5] {
        let prior = disposition.baseline;
        let mut scores: [Scores; 5] = std::array::from_fn(|_| Scores::default());
        for (talk_id, talk) in talks.iter().enumerate() {
            for role in 0..SPEAKERS {
                let mut histories: [VecDeque<Stored>; VARIANTS] =
                    std::array::from_fn(|variant| bounded_history(samples, talk_id, variant, role));
                for current in 0..samples[talk_id][0][role].len() {
                    let sample_at = samples[talk_id][0][role][current].at;
                    for variant in 0..VARIANTS {
                        let sample = samples[talk_id][variant][role][current].clone();
                        histories[variant].push_back(sample.clone());
                        if histories[variant].len() > MAX_HISTORY {
                            histories[variant].pop_front();
                        }
                        let experience = materialize(&histories[variant], disposition);
                        if sample_at + 2 >= talk.turns.len() {
                            continue;
                        }
                        let reply = sample.episode.reply.as_ref().expect("paired response");
                        let (predicted, collisions) =
                            experience.forecast(&sample.episode.input, reply, prior);
                        let mean = mean_with_prior(&experience, prior);
                        let actual = talk.turns[sample_at + 2].stack.whole;
                        if variant == 0 {
                            scores[0].add(prior, actual, 0);
                            scores[1].add(mean, actual, 0);
                        }
                        scores[variant + 2].add(predicted, actual, collisions);
                    }
                }
            }
        }
        scores
    }

    pub(super) fn main() -> Result<(), Box<dyn std::error::Error>> {
        let args: Vec<_> = std::env::args().collect();
        if args.len() != 3 {
            return Err("usage: stack_trial ENGINE_REPO ctx_dev.txt".into());
        }
        let disposition = Disposition::HALF_FULL;
        let mut engine = EngineProcess::start(Path::new(&args[1]))?;
        let talks = read_talks(&mut engine, Path::new(&args[2]))?;
        if talks.is_empty() {
            return Err("no distinct talks with at least three alternating turns".into());
        }
        let samples = make_samples(&talks, disposition);
        let scores = evaluate(&talks, &samples, disposition);
        println!(
            "talks={} turn_order=alternating prediction=next_same_speaker max_history={} observations={}",
            talks.len(),
            MAX_HISTORY,
            scores[0].n
        );
        for (name, score) in [
            ("prior", &scores[0]),
            ("mean", &scores[1]),
            ("whole", &scores[2]),
            ("stack", &scores[3]),
            ("stack_impact", &scores[4]),
        ] {
            println!(
                "variant={} n={} rmse={:.4} collisions={}",
                name,
                score.n,
                score.rmse(),
                score.collisions
            );
        }
        Ok(())
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn v(x: u8) -> Vadugwi {
            Vadugwi {
                v: x,
                ..Vadugwi::NEUTRAL
            }
        }

        fn stack(x: u8) -> Stack {
            Stack {
                whole: v(x),
                parts: vec![(v(x), 1)],
            }
        }

        fn stored(talk: usize, at: usize, input: u8) -> Stored {
            Stored {
                talk,
                at,
                episode: Episode::new(stack(input), Some(stack(136)), v(128), v(128)),
                landed: v(input),
            }
        }

        #[test]
        fn materialization_does_not_link_experiences_across_talks() {
            let history = VecDeque::from([stored(0, 0, 40), stored(1, 0, 215)]);
            let experience = materialize(&history, Disposition::HALF_FULL);
            assert_eq!(experience.episodes().len(), 2);
            assert!(experience
                .episodes()
                .iter()
                .all(|episode| episode.observed.is_none()));
        }

        #[test]
        fn actual_next_turn_enters_forecast_history_only_after_it_arrives() {
            let first = stored(0, 0, 40);
            let prior = Disposition::HALF_FULL.baseline;
            let mut history = VecDeque::from([first.clone()]);
            let before = materialize(&history, Disposition::HALF_FULL);
            let (prediction_before, matches_before) = before.forecast(
                &first.episode.input,
                first.episode.reply.as_ref().unwrap(),
                prior,
            );
            assert_eq!(matches_before, 0);
            history.push_back(stored(0, 2, 215));
            let after = materialize(&history, Disposition::HALF_FULL);
            let (prediction_after, matches_after) = after.forecast(
                &first.episode.input,
                first.episode.reply.as_ref().unwrap(),
                prior,
            );
            assert_eq!(matches_after, 1);
            assert_ne!(prediction_before, prediction_after);
        }

        #[test]
        fn whole_only_keeps_one_ordered_observation_and_the_closing_mark() {
            let full = Stack {
                whole: v(90),
                parts: vec![(v(70), 0), (v(90), 2)],
            };
            let whole = whole_only(&full);
            assert_eq!(whole.whole, full.whole);
            assert_eq!(whole.parts, vec![(v(90), 2)]);
        }
    }
}

#[cfg(feature = "experimental-deliberation")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    lab::main()
}
