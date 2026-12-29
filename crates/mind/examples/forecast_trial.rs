//! Forecast later VADUGWI observations from development dialogues. This is an
//! offline comparison, with no interaction with the running mind or its files.
//! Usage: forecast_trial ENGINE_REPO ctx_dev.txt (blank line between talks).
use clanker_mind::{EngineProcess, Reader};
use std::collections::HashSet;

type Axes = [f64; 7];
const FOLDS: usize = 5;

struct Example {
    talk_id: usize,
    fold: usize,
    latest: Axes,
    prior: Axes,
    observed: Axes,
}

impl Example {
    fn features(&self, width: usize) -> Vec<f64> {
        std::iter::once(1.)
            .chain(self.latest)
            .chain(self.prior)
            .take(width)
            .collect()
    }
}

// Fit all seven outputs at once. Fixed ridge penalty on the normalized
// readings, with the intercept unpenalized. Nothing persisted or tuned.
fn fit(rows: &[Example], exclude: usize, width: usize) -> Vec<Axes> {
    let mut a = vec![vec![0.; width + 7]; width];
    for (i, row) in a.iter_mut().enumerate().skip(1) {
        row[i] = 1.;
    }
    for row in rows.iter().filter(|r| r.fold != exclude) {
        let x = row.features(width);
        for (r, &v) in a.iter_mut().zip(&x) {
            for (cell, z) in r.iter_mut().zip(x.iter().copied().chain(row.observed)) {
                *cell += v * z;
            }
        }
    }
    for i in 0..width {
        let pivot = a[i][i];
        assert!(pivot > 1e-10);
        for cell in &mut a[i] {
            *cell /= pivot;
        }
        let r = a[i].clone();
        for (j, row) in a.iter_mut().enumerate() {
            if i != j {
                let v = row[i];
                for (cell, z) in row.iter_mut().zip(&r) {
                    *cell -= v * z;
                }
            }
        }
    }
    a.into_iter()
        .map(|r| r[width..].try_into().unwrap())
        .collect()
}

fn error(row: &Example, weights: &[Axes]) -> f64 {
    let x = row.features(weights.len());
    let mut sum = 0.;
    for (k, actual) in row.observed.iter().enumerate() {
        let estimate: f64 = x.iter().zip(weights).map(|(v, w)| v * w[k]).sum();
        sum += ((estimate - actual) * 128.).powi(2);
    }
    sum / 7.
}

fn examples(talks: &[Vec<Axes>], horizon: usize) -> Vec<Example> {
    let mut rows = Vec::new();
    for (i, talk) in talks.iter().enumerate() {
        for t in 1..talk.len().saturating_sub(horizon) {
            let prior =
                std::array::from_fn(|k| talk[..t].iter().map(|v| v[k]).sum::<f64>() / t as f64);
            rows.push(Example {
                talk_id: i,
                fold: i % FOLDS,
                latest: talk[t],
                prior,
                observed: talk[t + horizon],
            });
        }
    }
    rows
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().collect();
    let mut engine = EngineProcess::start(args[1].as_ref())?;
    let mut seen = HashSet::new();
    let mut talks = Vec::new();
    for text in std::fs::read_to_string(&args[2])?.split("\n\n") {
        let mut talk = Vec::new();
        for line in text.lines().filter(|s| !s.trim().is_empty()) {
            talk.push(engine.read(line)?.felt.to_bytes());
        }
        if talk.len() >= 3 && seen.insert(talk.clone()) {
            talks.push(
                talk.into_iter()
                    .map(|v| v.map(|b| (f64::from(b) - 128.) / 128.))
                    .collect(),
            );
        }
    }
    println!(
        "{} distinct dialogues of 3+ turns, five folds by dialogue",
        talks.len()
    );
    for horizon in 1..=3 {
        let rows = examples(&talks, horizon);
        if rows.is_empty() || (0..FOLDS).any(|f| !rows.iter().any(|r| r.fold == f)) {
            return Err("each fold needs at least one eligible dialogue per horizon".into());
        }
        let mut groups = vec![[0.; 3]; talks.len()];
        let mut total = [0.; 3];
        let mut wins = 0;
        let mut better = 0;
        for fold in 0..FOLDS {
            let models = [1, 8, 15].map(|width| fit(&rows, fold, width));
            let mut sums = [0.; 3];
            for row in rows.iter().filter(|r| r.fold == fold) {
                let errors = models.each_ref().map(|w| error(row, w));
                let group = &mut groups[row.talk_id];
                group[0] += 1.;
                group[1] += errors[1];
                group[2] += errors[2];
                wins += usize::from(errors[2] < errors[1]);
                for (sum, e) in sums.iter_mut().zip(errors) {
                    *sum += e;
                }
            }
            better += usize::from(sums[2] < sums[1]);
            for (value, s) in total.iter_mut().zip(sums) {
                *value += s;
            }
        }
        // Resample entire dialogues, preserving every overlapping prefix.
        // These intervals are conditional on the held-out predictions.
        groups.retain(|g| g[0] > 0.);
        let mut rng = clanker_testkit::SplitMix64::new(65);
        let mut shifts: Vec<f64> = (0..5000)
            .map(|_| {
                let mut totals = [0.; 3];
                for _ in &groups {
                    let group = groups[rng.below(groups.len() as u64) as usize];
                    for (v, g) in totals.iter_mut().zip(group) {
                        *v += g;
                    }
                }
                (totals[2] / totals[0]).sqrt() - (totals[1] / totals[0]).sqrt()
            })
            .collect();
        shifts.sort_by(f64::total_cmp);
        println!(
            "paired dialogue interval {:.4} to {:.4} ({} groups)",
            shifts[125],
            shifts[4874],
            groups.len()
        );
        let n = rows.len();
        let [mean, last, context] = total.map(|s| (s / n as f64).sqrt());
        println!("horizon {horizon}, n={n}, seven-axis RMSE mean={mean:.4} last={last:.4} with_prior={context:.4} better={wins}/{n} folds={better}/5");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_target_leaks_into_observed_prefix() {
        for h in 1..=3 {
            let mut turns = vec![[0.; 7], [1.; 7], [2.; 7], [3.; 7], [4.; 7]];
            let old = examples(&[turns.clone()], h);
            turns[1 + h] = [9.; 7];
            let new = examples(&[turns], h);
            assert_eq!(old[0].features(15), new[0].features(15));
            assert_ne!(old[0].observed, new[0].observed);
        }
    }
    #[test]
    fn withheld_dialogues_do_not_affect_weights() {
        let mut rows: Vec<_> = (0..100)
            .map(|i| Example {
                talk_id: i,
                fold: i % 5,
                latest: [0.; 7],
                prior: [(i % 2) as f64; 7],
                observed: [(i % 2) as f64; 7],
            })
            .collect();
        let w = fit(&rows, 1, 15);
        let short = fit(&rows, 1, 8);
        assert!(error(&rows[1], &w) < error(&rows[1], &short) * 0.001);
        for row in rows.iter_mut().filter(|r| r.fold == 1) {
            row.observed = [8.; 7];
        }
        assert_eq!(w, fit(&rows, 1, 15));
    }
}
