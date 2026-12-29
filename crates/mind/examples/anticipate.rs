//! Cross-validated multi-horizon forecasts from complete development talks.
//!
//! Usage: `anticipate ENGINE_REPO ctx_dev.txt` (blank line between talks).
//! Speaker identity alternates by turn within each talk. Input text is read
//! only to derive numerical readings, question marks and in-memory word sets.
//! The output contains aggregate numbers only; no model or text is saved.

use std::collections::{BTreeSet, HashSet};
use std::path::Path;

use clanker_mind::{EngineProcess, Reader};
use clanker_vadugwi::Class;

const FOLDS: usize = 5;
const HORIZONS: usize = 3;
const AXES: usize = 7;
const RIDGE: f64 = 3.0;

type Vector = [f64; AXES];

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Turn {
    speaker: usize,
    state: [u8; AXES],
    question: bool,
    words: Vec<String>,
}

#[derive(Clone, Debug)]
struct Dialogue {
    turns: Vec<Turn>,
}

#[derive(Clone)]
struct StateRow {
    fold: usize,
    horizon: usize,
    x: Vec<f64>,
    target: Vector,
    question: bool,
}

#[derive(Clone)]
struct WordRow {
    fold: usize,
    horizon: usize,
    x: Vec<f64>,
    target: bool,
}

#[derive(Clone)]
struct Model {
    state_mean: Vector,
    state_weights: Vec<Vector>,
    question_rate: f64,
    question_weights: Vec<f64>,
    word_rate: f64,
    word_weights: Vec<f64>,
}

#[derive(Default)]
struct StateStats {
    n: usize,
    square: [f64; 5],
}

impl StateStats {
    fn add(&mut self, predictions: [Vector; 5], actual: Vector) {
        self.n += 1;
        for (sum, prediction) in self.square.iter_mut().zip(predictions) {
            *sum += prediction
                .iter()
                .zip(actual)
                .map(|(p, y)| (p - y).powi(2))
                .sum::<f64>();
        }
    }

    fn rmse(&self, model: usize) -> f64 {
        (self.square[model] / (self.n.max(1) * AXES) as f64).sqrt() * 128.0
    }
}

#[derive(Default)]
struct BinaryStats {
    n: usize,
    positive: usize,
    brier: [f64; 5],
}

impl BinaryStats {
    fn add(&mut self, predictions: [f64; 5], actual: bool) {
        self.n += 1;
        self.positive += usize::from(actual);
        let y = bit(actual);
        for (sum, prediction) in self.brier.iter_mut().zip(predictions) {
            *sum += (prediction - y).powi(2);
        }
    }

    fn score(&self, model: usize) -> f64 {
        self.brier[model] / self.n.max(1) as f64
    }
}

#[derive(Default)]
struct Calibration {
    sums: [[Vector; 2]; HORIZONS],
    counts: [[usize; 2]; HORIZONS],
}

impl Calibration {
    fn correction(&self, horizon: usize, speaker: usize) -> Vector {
        let count = self.counts[horizon][speaker];
        if count == 0 {
            [0.0; AXES]
        } else {
            self.sums[horizon][speaker].map(|sum| sum / count as f64)
        }
    }

    fn observe(&mut self, horizon: usize, speaker: usize, predicted: Vector, actual: Vector) {
        self.counts[horizon][speaker] += 1;
        for axis in 0..AXES {
            self.sums[horizon][speaker][axis] += actual[axis] - predicted[axis];
        }
    }
}

#[derive(Default)]
struct ScalarCalibration {
    sums: [[f64; 2]; HORIZONS],
    counts: [[usize; 2]; HORIZONS],
}

impl ScalarCalibration {
    fn correction(&self, horizon: usize, speaker: usize) -> f64 {
        let count = self.counts[horizon][speaker];
        if count == 0 {
            0.0
        } else {
            self.sums[horizon][speaker] / count as f64
        }
    }

    fn observe(&mut self, horizon: usize, speaker: usize, predicted: f64, actual: bool) {
        self.counts[horizon][speaker] += 1;
        self.sums[horizon][speaker] += bit(actual) - predicted;
    }
}

struct PendingState {
    at: usize,
    horizon: usize,
    speaker: usize,
    prediction: Vector,
}

struct PendingQuestion {
    at: usize,
    horizon: usize,
    speaker: usize,
    prediction: f64,
}

struct PendingWord {
    at: usize,
    horizon: usize,
    speaker: usize,
    word: String,
    prediction: f64,
}

fn normalized(state: [u8; AXES]) -> Vector {
    state.map(|x| (f64::from(x) - 128.0) / 128.0)
}

fn is_content(class: Class, word: &str) -> bool {
    word.chars().count() > 2
        && !matches!(
            class,
            Class::SelfRef
                | Class::OtherRef
                | Class::RelationRef
                | Class::Amplifier
                | Class::Negator
                | Class::Connector
                | Class::Chopper
                | Class::Temporal
                | Class::RegisterCasual
                | Class::Filler
                | Class::Finality
                | Class::Neutral
        )
}

fn read_talks(engine: &mut impl Reader, path: &Path) -> std::io::Result<Vec<Dialogue>> {
    let source = std::fs::read_to_string(path)?;
    let mut unique = HashSet::new();
    let mut talks = Vec::new();
    for block in source.split("\n\n") {
        let mut turns = Vec::new();
        for line in block.lines().filter(|line| !line.trim().is_empty()) {
            let reading = engine.read(line)?;
            let words: BTreeSet<String> = reading
                .words
                .iter()
                .filter(|token| is_content(token.class, &token.word))
                .map(|token| token.word.to_lowercase())
                .collect();
            turns.push(Turn {
                speaker: turns.len() % 2,
                state: reading.felt.to_bytes(),
                question: line.trim_end().ends_with('?'),
                words: words.into_iter().collect(),
            });
        }
        if turns.len() > HORIZONS && unique.insert(turns.clone()) {
            talks.push(Dialogue { turns });
        }
    }
    Ok(talks)
}

fn state_features(turns: &[Turn], at: usize, horizon: usize) -> Vec<f64> {
    let target = (turns[at].speaker + horizon) % 2;
    let mut features = vec![1.0];
    let mut latest = [None, None];
    let mut sums = [[0.0; AXES]; 2];
    let mut counts = [0usize; 2];
    let mut question_counts = [0usize; 2];
    let mut word_sets: [BTreeSet<&str>; 2] = [BTreeSet::new(), BTreeSet::new()];
    for turn in &turns[..=at] {
        let speaker = turn.speaker;
        let state = normalized(turn.state);
        latest[speaker] = Some(state);
        counts[speaker] += 1;
        question_counts[speaker] += usize::from(turn.question);
        for (sum, value) in sums[speaker].iter_mut().zip(state) {
            *sum += value;
        }
        word_sets[speaker].extend(turn.words.iter().map(String::as_str));
    }
    for speaker in [target, 1 - target] {
        let state = latest[speaker].unwrap_or([0.0; AXES]);
        features.extend(state);
    }
    for speaker in [target, 1 - target] {
        let mean = if counts[speaker] == 0 {
            [0.0; AXES]
        } else {
            sums[speaker].map(|sum| sum / counts[speaker] as f64)
        };
        features.extend(mean);
    }
    features.extend([
        bit(counts[target] > 0),
        bit(counts[1 - target] > 0),
        if counts[target] == 0 {
            0.0
        } else {
            question_counts[target] as f64 / counts[target] as f64
        },
        if counts[1 - target] == 0 {
            0.0
        } else {
            question_counts[1 - target] as f64 / counts[1 - target] as f64
        },
        (word_sets[target].len() as f64).ln_1p(),
        (word_sets[1 - target].len() as f64).ln_1p(),
    ]);
    features
}

fn word_features(
    turns: &[Turn],
    at: usize,
    target_speaker: usize,
    word: &str,
) -> (Vec<f64>, bool, f64) {
    let mut same_count = 0usize;
    let mut other_count = 0usize;
    let mut same_recent = None;
    let mut other_recent = None;
    let mut same_turns = 0usize;
    let mut same_last = false;
    for (index, turn) in turns[..=at].iter().enumerate() {
        let has = turn
            .words
            .binary_search_by(|held| held.as_str().cmp(word))
            .is_ok();
        if turn.speaker == target_speaker {
            same_turns += 1;
            if has {
                same_count += 1;
                same_recent = Some(at - index);
            }
        } else if has {
            other_count += 1;
            other_recent = Some(at - index);
        }
    }
    if let Some(turn) = turns[..=at]
        .iter()
        .rev()
        .find(|turn| turn.speaker == target_speaker)
    {
        same_last = turn
            .words
            .binary_search_by(|held| held.as_str().cmp(word))
            .is_ok();
    }
    let latest = turns[at]
        .words
        .binary_search_by(|held| held.as_str().cmp(word))
        .is_ok();
    let mean_same = (same_count as f64 + 1.0) / (same_turns as f64 + 2.0);
    (
        vec![
            1.0,
            (same_count as f64).ln_1p(),
            (other_count as f64).ln_1p(),
            same_recent.map_or(0.0, |distance| 1.0 / (1.0 + distance as f64)),
            other_recent.map_or(0.0, |distance| 1.0 / (1.0 + distance as f64)),
            bit(same_last),
            bit(latest),
        ],
        same_last,
        mean_same,
    )
}

fn state_rows(talks: &[Dialogue]) -> Vec<StateRow> {
    let mut rows = Vec::new();
    for (talk, dialogue) in talks.iter().enumerate() {
        let n = dialogue.turns.len();
        for at in 0..n {
            for horizon in 1..=HORIZONS {
                let target_at = at + horizon;
                if target_at >= n {
                    continue;
                }
                rows.push(StateRow {
                    fold: talk % FOLDS,
                    horizon: horizon - 1,
                    x: state_features(&dialogue.turns, at, horizon),
                    target: normalized(dialogue.turns[target_at].state),
                    question: dialogue.turns[target_at].question,
                });
            }
        }
    }
    rows
}

fn word_rows(talks: &[Dialogue]) -> Vec<WordRow> {
    let mut rows = Vec::new();
    for (talk, dialogue) in talks.iter().enumerate() {
        let n = dialogue.turns.len();
        for at in 0..n {
            for horizon in 1..=HORIZONS {
                let target_at = at + horizon;
                if target_at >= n {
                    continue;
                }
                let target_speaker = dialogue.turns[target_at].speaker;
                let seen: BTreeSet<&str> = dialogue.turns[..=at]
                    .iter()
                    .flat_map(|turn| turn.words.iter().map(String::as_str))
                    .collect();
                for word in seen {
                    let (x, _, _) = word_features(&dialogue.turns, at, target_speaker, word);
                    rows.push(WordRow {
                        fold: talk % FOLDS,
                        horizon: horizon - 1,
                        x,
                        target: dialogue.turns[target_at]
                            .words
                            .binary_search_by(|held| held.as_str().cmp(word))
                            .is_ok(),
                    });
                }
            }
        }
    }
    rows
}

fn fit_state(rows: &[&StateRow]) -> (Vector, Vec<Vector>) {
    let width = rows.first().map_or(0, |row| row.x.len());
    let mut mean = [0.0; AXES];
    for row in rows {
        for (sum, value) in mean.iter_mut().zip(row.target) {
            *sum += value;
        }
    }
    if !rows.is_empty() {
        mean.iter_mut()
            .for_each(|value| *value /= rows.len() as f64);
    }
    let weights = fit_ridge(
        rows.iter().map(|row| (&row.x, &row.target)).collect(),
        width,
    );
    (mean, weights)
}

fn fit_ridge(rows: Vec<(&Vec<f64>, &Vector)>, width: usize) -> Vec<Vector> {
    let mut matrix = vec![vec![0.0; width + AXES]; width];
    for (i, row) in matrix.iter_mut().enumerate() {
        row[i] = if i == 0 { 1e-8 } else { RIDGE };
    }
    for (x, target) in rows {
        for i in 0..width {
            for j in 0..width {
                matrix[i][j] += x[i] * x[j];
            }
            for axis in 0..AXES {
                matrix[i][width + axis] += x[i] * target[axis];
            }
        }
    }
    solve(matrix, width)
}

fn solve(mut matrix: Vec<Vec<f64>>, width: usize) -> Vec<Vector> {
    for column in 0..width {
        let pivot = (column..width)
            .max_by(|&a, &b| matrix[a][column].abs().total_cmp(&matrix[b][column].abs()))
            .unwrap_or(column);
        if matrix[pivot][column].abs() < 1e-12 {
            continue;
        }
        matrix.swap(column, pivot);
        let divisor = matrix[column][column];
        for cell in &mut matrix[column] {
            *cell /= divisor;
        }
        let current = matrix[column].clone();
        for (row_index, row) in matrix.iter_mut().enumerate() {
            if row_index == column {
                continue;
            }
            let factor = row[column];
            for (cell, value) in row.iter_mut().zip(&current) {
                *cell -= factor * value;
            }
        }
    }
    (0..width)
        .map(|row| std::array::from_fn(|axis| matrix[row][width + axis]))
        .collect()
}

fn fit_logistic(rows: &[(&[f64], bool)]) -> Vec<f64> {
    let Some((first, _)) = rows.first() else {
        return Vec::new();
    };
    let width = first.len();
    let rate = rows.iter().filter(|row| row.1).count() as f64;
    let rate = ((rate + 0.5) / (rows.len() as f64 + 1.0)).clamp(1e-4, 1.0 - 1e-4);
    let mut weights = vec![0.0; width];
    weights[0] = (rate / (1.0 - rate)).ln();
    for _ in 0..500 {
        let mut gradient = vec![0.0; width];
        for (x, y) in rows {
            let error = sigmoid(dot(&weights, x)) - bit(*y);
            for (g, feature) in gradient.iter_mut().zip(x.iter().copied()) {
                *g += error * feature;
            }
        }
        let scale = 0.15 / rows.len().max(1) as f64;
        for i in 0..width {
            let penalty = if i == 0 { 0.0 } else { 0.05 * weights[i] };
            weights[i] -= scale * (gradient[i] + penalty * rows.len() as f64);
        }
    }
    weights
}

fn sigmoid(value: f64) -> f64 {
    1.0 / (1.0 + (-value.clamp(-30.0, 30.0)).exp())
}

fn bit(value: bool) -> f64 {
    if value {
        1.0
    } else {
        0.0
    }
}

fn dot(weights: &[f64], features: &[f64]) -> f64 {
    weights.iter().zip(features).map(|(a, b)| *a * *b).sum()
}

fn predict_state(x: &[f64], weights: &[Vector]) -> Vector {
    std::array::from_fn(|axis| {
        x.iter()
            .zip(weights)
            .map(|(feature, weight)| feature * weight[axis])
            .sum::<f64>()
            .clamp(-1.0, 127.0 / 128.0)
    })
}

fn mean_state_before(turns: &[Turn], at: usize, speaker: usize) -> Option<Vector> {
    let states: Vec<_> = turns[..=at]
        .iter()
        .filter(|turn| turn.speaker == speaker)
        .map(|turn| normalized(turn.state))
        .collect();
    if states.is_empty() {
        None
    } else {
        Some(std::array::from_fn(|axis| {
            states.iter().map(|state| state[axis]).sum::<f64>() / states.len() as f64
        }))
    }
}

fn last_state_before(turns: &[Turn], at: usize, speaker: usize) -> Option<Vector> {
    turns[..=at]
        .iter()
        .rev()
        .find(|turn| turn.speaker == speaker)
        .map(|turn| normalized(turn.state))
}

fn last_question_before(turns: &[Turn], at: usize, speaker: usize) -> Option<bool> {
    turns[..=at]
        .iter()
        .rev()
        .find(|turn| turn.speaker == speaker)
        .map(|turn| turn.question)
}

fn mean_question_before(turns: &[Turn], at: usize, speaker: usize) -> Option<f64> {
    let selected: Vec<_> = turns[..=at]
        .iter()
        .filter(|turn| turn.speaker == speaker)
        .collect();
    (!selected.is_empty()).then(|| {
        (selected.iter().filter(|turn| turn.question).count() as f64 + 1.0)
            / (selected.len() as f64 + 2.0)
    })
}

fn model_for(fold: usize, horizon: usize, states: &[StateRow], words: &[WordRow]) -> Model {
    let train_state: Vec<_> = states
        .iter()
        .filter(|row| row.fold != fold && row.horizon == horizon)
        .collect();
    let (state_mean, state_weights) = fit_state(&train_state);
    let question_rows: Vec<_> = train_state
        .iter()
        .map(|row| (row.x.as_slice(), row.question))
        .collect();
    let question_rate = (question_rows.iter().filter(|row| row.1).count() as f64 + 0.5)
        / (question_rows.len() as f64 + 1.0);
    let question_weights = fit_logistic(&question_rows);
    let train_words: Vec<_> = words
        .iter()
        .filter(|row| row.fold != fold && row.horizon == horizon)
        .collect();
    let word_rate = (train_words.iter().filter(|row| row.target).count() as f64 + 0.5)
        / (train_words.len() as f64 + 1.0);
    let word_rows: Vec<_> = train_words
        .iter()
        .map(|row| (row.x.as_slice(), row.target))
        .collect();
    let word_weights = fit_logistic(&word_rows);
    Model {
        state_mean,
        state_weights,
        question_rate,
        question_weights,
        word_rate,
        word_weights,
    }
}

fn clamp_probability(value: f64) -> f64 {
    value.clamp(0.0001, 0.9999)
}

fn evaluate_talk(
    dialogue: &Dialogue,
    models: &[Model; HORIZONS],
    state_stats: &mut [StateStats; HORIZONS],
    question_stats: &mut [BinaryStats; HORIZONS],
    topic_stats: &mut [BinaryStats; HORIZONS],
) {
    let mut state_calibration = Calibration::default();
    let mut question_calibration = ScalarCalibration::default();
    let mut topic_calibration = ScalarCalibration::default();
    let mut pending_state = Vec::<PendingState>::new();
    let mut pending_question = Vec::<PendingQuestion>::new();
    let mut pending_words = Vec::<PendingWord>::new();

    for at in 0..dialogue.turns.len() {
        let actual = &dialogue.turns[at];
        let mut keep_state = Vec::new();
        for pending in pending_state.drain(..) {
            if pending.at == at {
                assert_eq!(pending.speaker, actual.speaker);
                let actual_state = normalized(actual.state);
                state_calibration.observe(
                    pending.horizon,
                    pending.speaker,
                    pending.prediction,
                    actual_state,
                );
            } else {
                keep_state.push(pending);
            }
        }
        pending_state = keep_state;

        let mut keep_question = Vec::new();
        for pending in pending_question.drain(..) {
            if pending.at == at {
                assert_eq!(pending.speaker, actual.speaker);
                question_calibration.observe(
                    pending.horizon,
                    pending.speaker,
                    pending.prediction,
                    actual.question,
                );
            } else {
                keep_question.push(pending);
            }
        }
        pending_question = keep_question;

        let mut keep_words = Vec::new();
        for pending in pending_words.drain(..) {
            if pending.at == at {
                assert_eq!(pending.speaker, actual.speaker);
                let present = actual
                    .words
                    .binary_search_by(|held| held.as_str().cmp(&pending.word))
                    .is_ok();
                topic_calibration.observe(
                    pending.horizon,
                    pending.speaker,
                    pending.prediction,
                    present,
                );
            } else {
                keep_words.push(pending);
            }
        }
        pending_words = keep_words;

        for horizon in 1..=HORIZONS {
            let target_at = at + horizon;
            if target_at >= dialogue.turns.len() {
                continue;
            }
            let slot = horizon - 1;
            let target_speaker = dialogue.turns[target_at].speaker;
            let model = &models[slot];
            let x = state_features(&dialogue.turns, at, horizon);
            let last =
                last_state_before(&dialogue.turns, at, target_speaker).unwrap_or(model.state_mean);
            let mean =
                mean_state_before(&dialogue.turns, at, target_speaker).unwrap_or(model.state_mean);
            let raw_model = predict_state(&x, &model.state_weights);
            let correction = state_calibration.correction(slot, target_speaker);
            let rolling = std::array::from_fn(|axis| {
                (raw_model[axis] + correction[axis]).clamp(-1.0, 127.0 / 128.0)
            });
            let target_state = normalized(dialogue.turns[target_at].state);
            state_stats[slot].add(
                [model.state_mean, last, mean, raw_model, rolling],
                target_state,
            );
            pending_state.push(PendingState {
                at: target_at,
                horizon: slot,
                speaker: target_speaker,
                prediction: rolling,
            });

            let target_question = dialogue.turns[target_at].question;
            let last_q = last_question_before(&dialogue.turns, at, target_speaker)
                .map_or(model.question_rate, bit);
            let mean_q = mean_question_before(&dialogue.turns, at, target_speaker)
                .unwrap_or(model.question_rate);
            let raw_q = clamp_probability(sigmoid(dot(&model.question_weights, &x)));
            let rolling_q =
                clamp_probability(raw_q + question_calibration.correction(slot, target_speaker));
            question_stats[slot].add(
                [model.question_rate, last_q, mean_q, raw_q, rolling_q],
                target_question,
            );
            pending_question.push(PendingQuestion {
                at: target_at,
                horizon: slot,
                speaker: target_speaker,
                prediction: rolling_q,
            });

            let seen: BTreeSet<&str> = dialogue.turns[..=at]
                .iter()
                .flat_map(|turn| turn.words.iter().map(String::as_str))
                .collect();
            for word in seen {
                let (xw, last_same, mean_same) =
                    word_features(&dialogue.turns, at, target_speaker, word);
                let raw_word = clamp_probability(sigmoid(dot(&model.word_weights, &xw)));
                let rolling_word = clamp_probability(
                    raw_word + topic_calibration.correction(slot, target_speaker),
                );
                let present = dialogue.turns[target_at]
                    .words
                    .binary_search_by(|held| held.as_str().cmp(word))
                    .is_ok();
                topic_stats[slot].add(
                    [
                        model.word_rate,
                        bit(last_same),
                        mean_same,
                        raw_word,
                        rolling_word,
                    ],
                    present,
                );
                pending_words.push(PendingWord {
                    at: target_at,
                    horizon: slot,
                    speaker: target_speaker,
                    word: word.to_owned(),
                    prediction: rolling_word,
                });
            }
        }
    }
}

fn metrics(talks: &[Dialogue]) -> Result<(), String> {
    let states = state_rows(talks);
    let words = word_rows(talks);
    if (0..FOLDS).any(|fold| !states.iter().any(|row| row.fold != fold)) {
        return Err("every fold needs training dialogues".to_owned());
    }
    let mut state_stats: [StateStats; HORIZONS] = std::array::from_fn(|_| StateStats::default());
    let mut question_stats: [BinaryStats; HORIZONS] =
        std::array::from_fn(|_| BinaryStats::default());
    let mut topic_stats: [BinaryStats; HORIZONS] = std::array::from_fn(|_| BinaryStats::default());

    for fold in 0..FOLDS {
        let models: [Model; HORIZONS] =
            std::array::from_fn(|h| model_for(fold, h, &states, &words));
        for dialogue in talks
            .iter()
            .enumerate()
            .filter(|(i, _)| i % FOLDS == fold)
            .map(|(_, d)| d)
        {
            evaluate_talk(
                dialogue,
                &models,
                &mut state_stats,
                &mut question_stats,
                &mut topic_stats,
            );
        }
    }
    for horizon in 0..HORIZONS {
        let s = &state_stats[horizon];
        let q = &question_stats[horizon];
        let w = &topic_stats[horizon];
        println!(
            "h={} state_n={} state_rmse_mean={:.4} state_rmse_last={:.4} state_rmse_speaker_mean={:.4} state_rmse_model={:.4} state_rmse_roll={:.4} question_n={} question_yes={} question_brier_chance={:.6} question_brier_last={:.6} question_brier_mean={:.6} question_brier_model={:.6} question_brier_roll={:.6} topic_word_n={} topic_word_yes={} topic_brier_chance={:.6} topic_brier_last={:.6} topic_brier_mean={:.6} topic_brier_model={:.6} topic_brier_roll={:.6}",
            horizon + 1,
            s.n,
            s.rmse(0),
            s.rmse(1),
            s.rmse(2),
            s.rmse(3),
            s.rmse(4),
            q.n,
            q.positive,
            q.score(0),
            q.score(1),
            q.score(2),
            q.score(3),
            q.score(4),
            w.n,
            w.positive,
            w.score(0),
            w.score(1),
            w.score(2),
            w.score(3),
            w.score(4),
        );
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().collect();
    if args.len() != 3 {
        return Err("usage: anticipate ENGINE_REPO ctx_dev.txt".into());
    }
    let mut engine = EngineProcess::start(Path::new(&args[1]))?;
    let talks = read_talks(&mut engine, Path::new(&args[2]))?;
    if talks.len() < FOLDS + 1 {
        return Err("need at least six distinct talks for five held-out folds".into());
    }
    println!(
        "talks={} folds={} alternating_speakers=1 state_axes={} horizons=1,2,3",
        talks.len(),
        FOLDS,
        AXES
    );
    metrics(&talks).map_err(Into::into)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn turn(speaker: usize, state: u8, question: bool, words: &[&str]) -> Turn {
        let mut words: Vec<_> = words.iter().map(|word| (*word).to_owned()).collect();
        words.sort();
        Turn {
            speaker,
            state: [state; AXES],
            question,
            words,
        }
    }

    #[test]
    fn horizon_targets_the_alternating_speaker_and_features_stop_at_observation() {
        let mut turns = vec![
            turn(0, 10, false, &["harbor"]),
            turn(1, 20, true, &["weather"]),
            turn(0, 30, false, &["harbor"]),
            turn(1, 40, false, &["boat"]),
            turn(0, 50, true, &["harbor"]),
        ];
        assert_eq!(turns[1].speaker, (turns[0].speaker + 1) % 2);
        assert_eq!((turns[0].speaker + 1) % 2, 1);
        let state_before = state_features(&turns, 1, 2);
        let word_before = word_features(&turns, 1, 0, "harbor");
        turns[3] = turn(1, 240, true, &["different"]);
        assert_eq!(state_before, state_features(&turns, 1, 2));
        assert_eq!(word_before, word_features(&turns, 1, 0, "harbor"));
        assert_eq!(turns[3].speaker, (turns[1].speaker + 2) % 2);
    }

    #[test]
    fn speaker_calibration_does_not_cross_roles() {
        let mut calibration = Calibration::default();
        let predicted = [0.0; AXES];
        let actual = [0.5; AXES];
        calibration.observe(0, 0, predicted, actual);
        assert_eq!(calibration.correction(0, 0), actual);
        assert_eq!(calibration.correction(0, 1), [0.0; AXES]);
        assert_eq!(calibration.correction(1, 0), [0.0; AXES]);
    }

    #[test]
    fn held_out_future_outcomes_cannot_change_a_fold_model() {
        let talks: Vec<_> = (0..10)
            .map(|i| Dialogue {
                turns: (0..6)
                    .map(|t| turn(t % 2, ((i + t) * 13) as u8, t % 3 == 0, &["harbor"]))
                    .collect(),
            })
            .collect();
        let states = state_rows(&talks);
        let words = word_rows(&talks);
        let first = model_for(0, 0, &states, &words);
        let mut changed = states.clone();
        for row in changed.iter_mut().filter(|row| row.fold == 0) {
            row.target = [0.9; AXES];
            row.question = !row.question;
        }
        let mut changed_words = words.clone();
        for row in changed_words.iter_mut().filter(|row| row.fold == 0) {
            row.target = !row.target;
        }
        let after = model_for(0, 0, &changed, &changed_words);
        assert_eq!(first.state_weights, after.state_weights);
        assert_eq!(first.question_weights, after.question_weights);
        assert_eq!(first.word_weights, after.word_weights);
    }

    #[test]
    fn content_word_example_tracks_target_speaker_reuse() {
        let turns = vec![
            turn(0, 100, false, &["harbor", "boat"]),
            turn(1, 110, false, &["weather"]),
            turn(0, 120, false, &["harbor"]),
        ];
        let (features, last, mean) = word_features(&turns, 1, 0, "harbor");
        assert_eq!(last, true);
        assert!(mean > 0.0);
        assert!(features[1] > features[2]);
        assert!(turns[2]
            .words
            .binary_search_by(|w| w.as_str().cmp("harbor"))
            .is_ok());
    }
}
