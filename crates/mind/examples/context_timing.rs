//! Benchmark raw engine read/lands latency and a cached VADUGWI aggregate.
//!
//! Uses only generated text. Run from the workspace root with
//! `cargo run --release --example context_timing`.

use std::io;
use std::path::Path;
use std::time::{Duration, Instant};

use clanker_mind::{EngineProcess, Reader};

const SIZES: [usize; 4] = [8, 32, 128, 512];
const REPEATS: usize = 3;

struct Run {
    wall: Duration,
    reads: Vec<Duration>,
    lands: Vec<Duration>,
    stream: Vec<Duration>,
    batch: Vec<Duration>,
}

fn synthetic_turn(index: usize) -> String {
    let sentences = [
        "The quiet garden holds a bright flower.",
        "A patient visitor follows the winding path.",
        "Tonight the clear sky settles over the village.",
        "The narrow stream moves gently beside the green field.",
        "Several warm windows shine across the distant hillside.",
        "A careful reader notices small changes in the weather.",
    ];
    let count = 2 + index % 5;
    (0..count)
        .map(|offset| sentences[(index + offset) % sentences.len()])
        .collect::<Vec<_>>()
        .join(" ")
}

fn axes(bytes: [u8; 7]) -> [f64; 7] {
    bytes.map(f64::from)
}

fn mean(total: [f64; 7], count: usize) -> [f64; 7] {
    total.map(|axis| axis / count as f64)
}

fn percentile(samples: &[Duration], percent: usize) -> Duration {
    if samples.is_empty() {
        return Duration::ZERO;
    }
    let mut sorted = samples.to_vec();
    sorted.sort_unstable();
    let at = (sorted.len() - 1) * percent / 100;
    sorted[at]
}

fn show_latency(label: &str, samples: &[Duration]) {
    let micros = |d: Duration| d.as_secs_f64() * 1_000_000.0;
    println!(
        "  {label}: p50={:.1}us p90={:.1}us p95={:.1}us p99={:.1}us max={:.1}us",
        micros(percentile(samples, 50)),
        micros(percentile(samples, 90)),
        micros(percentile(samples, 95)),
        micros(percentile(samples, 99)),
        micros(*samples.iter().max().unwrap_or(&Duration::ZERO)),
    );
}

fn run(reader: &mut impl Reader, turns: &[String]) -> io::Result<Run> {
    let wall_start = Instant::now();
    let mut reads = Vec::with_capacity(turns.len());
    let mut lands = Vec::with_capacity(turns.len());
    let mut stream = Vec::with_capacity(turns.len() * 2);
    let mut batch = Vec::with_capacity(turns.len() * 2);
    let mut history: Vec<[f64; 7]> = Vec::with_capacity(turns.len() * 2);
    let (mut total, mut count) = ([0.0; 7], 0usize);

    for text in turns {
        let at = Instant::now();
        let reading = reader.read(text)?;
        reads.push(at.elapsed());
        let sample = axes(reading.felt.to_bytes());
        let at = Instant::now();
        for (sum, value) in total.iter_mut().zip(sample) {
            *sum += value;
        }
        count += 1;
        let cached = mean(total, count);
        stream.push(at.elapsed());
        history.push(sample);

        let at = Instant::now();
        let mut recomputed = [0.0; 7];
        for row in &history {
            for (sum, value) in recomputed.iter_mut().zip(row) {
                *sum += *value;
            }
        }
        let batch_mean = mean(recomputed, history.len());
        batch.push(at.elapsed());
        assert_eq!(
            cached.map(f64::to_bits),
            batch_mean.map(f64::to_bits),
            "streaming and batch aggregate differ after read"
        );

        let at = Instant::now();
        let reading = reader.lands(text)?;
        lands.push(at.elapsed());
        let sample = axes(reading.felt.to_bytes());
        let at = Instant::now();
        for (sum, value) in total.iter_mut().zip(sample) {
            *sum += value;
        }
        count += 1;
        let cached = mean(total, count);
        stream.push(at.elapsed());
        history.push(sample);

        let at = Instant::now();
        let mut recomputed = [0.0; 7];
        for row in &history {
            for (sum, value) in recomputed.iter_mut().zip(row) {
                *sum += *value;
            }
        }
        let batch_mean = mean(recomputed, history.len());
        batch.push(at.elapsed());
        assert_eq!(
            cached.map(f64::to_bits),
            batch_mean.map(f64::to_bits),
            "streaming and batch aggregate differ after lands"
        );
    }

    Ok(Run {
        wall: wall_start.elapsed(),
        reads,
        lands,
        stream,
        batch,
    })
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let turns: Vec<String> = (0..512).map(synthetic_turn).collect();
    let mut engine = EngineProcess::start(Path::new("clanker"))?;
    let _ = engine.read("A short synthetic warmup. A second sentence follows.")?;
    let _ = engine.lands("A short synthetic warmup. A second sentence follows.")?;

    println!("synthetic raw VADUGWI benchmark; one persistent engine; {REPEATS} repetitions after warmup");
    println!(
        "aggregates combine read and lands axes, in original order; every prefix checked bitwise"
    );
    for size in SIZES {
        println!("{size} turns:");
        for repetition in 1..=REPEATS {
            let result = run(&mut engine, &turns[..size])?;
            println!("  run {repetition}: wall={:.3}s", result.wall.as_secs_f64());
            show_latency("read", &result.reads);
            show_latency("lands", &result.lands);
            show_latency("streaming aggregate", &result.stream);
            show_latency("batch aggregate", &result.batch);
        }
    }
    Ok(())
}
