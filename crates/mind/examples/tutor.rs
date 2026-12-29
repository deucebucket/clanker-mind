//! Teach a mind from a tutor's marks on its replies.
//!
//! `tutor --reviewed <store> <repo> <lessons> [rounds]`; for the shape of the lessons
//! see [`clanker_mind::Lesson::parse`].

use std::fs;
use std::time::Instant;

use clanker_mind::{Disposition, EngineProcess, Lesson, Mind};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut source = std::env::args().skip(1);
    if source.next().as_deref() != Some("--reviewed") {
        return Err("review the training material for complete sentences in context, then pass --reviewed before the store path".into());
    }
    let args: Vec<String> = source.collect();
    let [store, repo, lessons, how @ ..] = args.as_slice() else {
        return Err("tutor --reviewed <store> <repo> <lessons> [rounds]".into());
    };
    let rounds = how.first().map_or(Ok(8), |r| r.parse())?;
    let engine = EngineProcess::start(repo.as_ref())?;
    let mut mind =
        Mind::open(store, engine, Disposition::HALF_FULL, false).map_err(|e| format!("{e:?}"))?;
    let start = Instant::now();
    let data = fs::read_to_string(lessons)?;
    let supplied = clanker_mind::training::groups(&data).count();
    let lessons = Lesson::parse(&data);
    println!(
        "{} of {supplied} comparisons excluded",
        supplied - lessons.len()
    );
    if lessons.is_empty() {
        return Err("no eligible comparisons".into());
    }
    let taught = mind.tutor(&lessons, rounds)?;
    println!(
        "{taught} of {} lessons taught in {:.1?}",
        lessons.len(),
        start.elapsed()
    );
    Ok(())
}
