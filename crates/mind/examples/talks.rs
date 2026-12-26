//! Teach a mind that already has its words which of them share a talk.
//!
//! `talks <store> <repo> <conversations>`: one turn per line and a blank line
//! between conversations.

use std::fs;

use clanker_mind::{Disposition, EngineProcess, Mind};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [store, repo, talk] = args.as_slice() else {
        return Err("talks <store> <repo> <conversations>".into());
    };
    let engine = EngineProcess::start(repo.as_ref())?;
    let mut mind =
        Mind::open(store, engine, Disposition::HALF_FULL, false).map_err(|e| format!("{e:?}"))?;
    let talk = fs::read_to_string(talk)?;
    for conversation in talk.split("\n\n") {
        mind.overhear_talk(conversation.lines().filter(|l| !l.trim().is_empty()));
    }
    mind.rest()?;
    println!("{} ties between words", mind.memory().talk_ties());
    Ok(())
}
