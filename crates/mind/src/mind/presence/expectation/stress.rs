//! Conditional on reviewed labels. Independent unit is a whole history.
//! No language parsing in this test. Run with --ignored --nocapture.
use super::Event;
const RUNS: usize = 1024;
fn draw(state: &mut u64) -> f64 {
    *state = state.wrapping_add(0x9e3779b97f4a7c15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
}
#[test]
#[ignore = "paired forecast experiment"]
fn stress_forecast() {
    for arm in [
        "help",
        "harm",
        "rare",
        "weak",
        "random",
        "shuffled",
        "reverse",
        "distractors",
        "unseen",
        "alternating",
    ] {
        let mut stats = [[0.; 9]; 2];
        for run in 0..RUNS {
            // Draws aligned between arms. Each history has its own base rate,
            // persistence, change frequency and intervention strength.
            let mut rng = 0x95deadbe00000000 + run as u64;
            let rate = 0.1 + 0.8 * draw(&mut rng);
            let persistence = 0.65 * draw(&mut rng);
            let frequency = if arm == "rare" {
                0.035
            } else {
                0.15 + 0.7 * draw(&mut rng)
            };
            let strength = 0.45 + 0.5 * draw(&mut rng);
            let mut event = Event::default();
            let mut last = draw(&mut rng) < rate;
            event.observe(last);
            let mut sums = [[0.; 5]; 2];
            for step in 0..192 {
                let changed = draw(&mut rng) < frequency;
                let shuffled = draw(&mut rng) < frequency;
                let noise = draw(&mut rng);
                let report = if arm == "shuffled" { shuffled } else { changed };
                if report {
                    event.changes.insert(
                        if arm == "unseen" && step >= 96 {
                            "renewed"
                        } else {
                            "repaired"
                        }
                        .into(),
                    );
                }
                if arm == "distractors" {
                    event
                        .changes
                        .insert(format!("noise{}", (noise * 20.) as usize));
                }
                let soft = 1. / (1. + (-4. * event.gain).exp());
                let f = event.forecast().unwrap();
                let prior = rate * (1. - persistence) + persistence * f64::from(last as u8);
                let target = match arm {
                    "harm" => 0.,
                    "reverse" if step >= 96 => 0.,
                    "alternating" if (step / 24) % 2 == 1 => 0.,
                    _ => 1.,
                };
                let effect = match arm {
                    "weak" => 0.1,
                    "random" => 0.,
                    _ => strength,
                };
                let p = if changed {
                    prior + effect * (target - prior)
                } else {
                    prior
                };
                last = draw(&mut rng) < p;
                if step >= 96 {
                    let s = &mut sums[usize::from(step >= 144)];
                    for (v, estimate) in s.iter_mut().zip([f.baseline, f.next, f.adapted]) {
                        assert!((0.0..=1.0).contains(&estimate));
                        *v += (estimate - f64::from(last as u8)).powi(2) / 48.;
                    }
                    s[4] += (f.baseline + soft * (f.next - f.baseline) - f64::from(last as u8))
                        .powi(2)
                        / 48.;
                    s[3] += f.context_trust / 48.;
                }
                event.observe(last);
            }
            for (summary, row) in stats.iter_mut().zip(sums) {
                let improvement = row[2] - row[4];
                let d = row[2] - row[0];
                for (v, sample) in summary.iter_mut().zip([
                    row[0],
                    row[1],
                    row[2],
                    row[3],
                    d,
                    d * d,
                    row[4],
                    improvement,
                    improvement * improvement,
                ]) {
                    *v += sample / RUNS as f64;
                }
            }
        }
        for (half, [base, raw, adaptive, trust, delta, sq, soft, change, square]) in
            stats.into_iter().enumerate()
        {
            // Conservative normal interval for 40 paired means (Bonferroni).
            let margin = 3.23 * ((sq - delta * delta) / (RUNS - 1) as f64).sqrt();
            let err = 3.23 * ((square - change * change) / (RUNS - 1) as f64).sqrt();
            println!("{arm} {half} base={base:.5} raw={raw:.5} mix={adaptive:.5} trust={trust:.3} diff={delta:+.5} +/-{margin:.5} soft={soft:.5} pair={change:+.5} +/-{err:.5}");
            if matches!(arm, "help" | "harm") {
                assert!(delta + margin < 0.);
            }
        }
    }
}
