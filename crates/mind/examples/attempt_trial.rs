//! Paired simulated outcomes. No prediction or generated reply supplies a label.
//! All turns pass through normal presence hearing, with speech disabled for timing.
#[cfg(not(feature = "experimental-presence"))]
fn main() {
    eprintln!("requires experimental-presence");
}
#[cfg(feature = "experimental-presence")]
fn main() {
    use clanker_mind::{Disposition, DreamBank, EngineProcess, Mind};
    use std::path::Path;
    let args: Vec<_> = std::env::args().collect();
    let mut mind = Mind::open(
        &args[2],
        EngineProcess::start(Path::new(&args[1])).unwrap(),
        Disposition::EVEN,
        false,
    )
    .unwrap();
    mind.compose_replies(false);
    let bank = DreamBank::default();
    for arm in ["aligned", "shuffled", "reversed", "neutral"] {
        let mut n = 0;
        let mut accepted = 0;
        let mut losses = [[0.; 5]; 2];
        let seeds = args.get(3).map_or(1, |v| v.parse::<u64>().unwrap());
        for seed in 0..seeds {
            for (index, task) in ["engine", "radio", "pump", "printer", "compressor", "motor"]
                .into_iter()
                .enumerate()
            {
                let mut chat = mind.presence(task);
                let mut random = 187_u64 + index as u64 + seed * 71;
                let mut prior = [0u32; 2];
                let mut last = false;
                let mut trials = [0; 2];
                for step in 0..120 {
                    random = random.wrapping_mul(6364136223846793005).wrapping_add(1);
                    let change = random >> 63 == 1;
                    let changed = match arm {
                        "shuffled" => random & (1 << 31) != 0,
                        "reversed" if step >= 60 => !change,
                        _ => change,
                    };
                    if step > 0 && changed {
                        let text = if step < 60 {
                            format!("I replaced the {task} battery.")
                        } else {
                            format!("The technician replaced the {task} battery.")
                        };
                        mind.hear_present(&mut chat, &bank, &text).unwrap();
                        assert!(mind.review_attempt(&mut chat, task, None));
                        accepted += 1;
                    }
                    let next = chat.forecast(task);
                    let probability = if arm == "neutral" {
                        0.5
                    } else if change {
                        0.85
                    } else if last {
                        0.75
                    } else {
                        0.15
                    };
                    let success = ((random >> 32) & 0xffff) as f64 / 65536. < probability;
                    if step >= 60 {
                        let f = next.unwrap();
                        assert_eq!(f.observed, last);
                        let baseline = (1. + prior[last as usize] as f64)
                            / (2. + trials[last as usize] as f64);
                        assert_eq!(baseline, f.baseline);
                        let row = &mut losses[usize::from(step >= 90)];
                        row[4] += f.context_trust;
                        for (sum, p) in row.iter_mut().zip([0.5, baseline, f.next, f.adapted]) {
                            *sum += (p - f64::from(success as u8)).powi(2);
                        }
                        n += 1;
                    }
                    if step > 0 {
                        prior[last as usize] += u32::from(success);
                        trials[last as usize] += 1;
                    }
                    let line = if success {
                        format!("The {task} started.")
                    } else {
                        format!("The {task} won't start.")
                    };
                    mind.hear_present(&mut chat, &bank, &line).unwrap();
                    assert!(mind.review_attempt(&mut chat, task, Some(success)));
                    last = success;
                }
            }
        }
        println!(
            "arm={arm} n={n} accepted_changes={accepted} halves_unknown_previous_context_adapted_trust={:?}",
            losses.map(|row| row.map(|x| 2. * x / n as f64))
        );
    }
}
