//! Teach a new mind and leave it settled in one file, ready to be served.
//!
//! `teach --reviewed <store> <repo> <conversations> [book]...`: conversations have one
//! turn per line and a blank line between them. Books are read after.

use std::fs;

use clanker_mind::{Disposition, EngineProcess, Mind};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut source = std::env::args().skip(1);
    if source.next().as_deref() != Some("--reviewed") {
        return Err("review the training material for complete sentences in context, then pass --reviewed before the store path".into());
    }
    let args: Vec<String> = source.collect();
    let [store, repo, talk, books @ ..] = args.as_slice() else {
        return Err("teach --reviewed <store> <repo> <conversations> [book]...".into());
    };
    let engine = EngineProcess::start(repo.as_ref())?;
    let mut mind =
        Mind::open(store, engine, Disposition::HALF_FULL, false).map_err(|e| format!("{e:?}"))?;
    let data = fs::read_to_string(talk)?;
    let supplied = data.lines().filter(|s| !s.trim().is_empty()).count();
    let turns = mind.overhear_all(repo.as_ref(), &data, 6)?;
    println!(
        "{} of {supplied} turns excluded with their groups",
        supplied - turns
    );
    if supplied > 0 && turns == 0 {
        return Err("no eligible conversations".into());
    }
    println!("{turns} turns, {} words", mind.memory().len());
    for book in books {
        let read = mind.read_book(&fs::read_to_string(book)?)?;
        println!("{book}: {read} sentences, {} words", mind.memory().len());
    }
    mind.rest()?;
    println!("ties {:?}", mind.memory().ties());
    mind.close()?;
    Ok(())
}
