//! Put a mind into the middle of conversations it was not part of, and print
//! every reply it weighs to the last line of each, with what it weighed.
//!
//! `join <store> <repo> <conversations>`: one line per turn, a blank line
//! between conversations. The last line is said to the mind, the one before
//! it counts as the mind's own, and so on back. The remark is printed with
//! the reply it chose, then every draft.

use std::fs;

use clanker_mind::{Disposition, EngineProcess, Mind, Side};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [store, repo, talks] = args.as_slice() else {
        return Err("join <store> <repo> <conversations>".into());
    };
    let engine = EngineProcess::start(repo.as_ref())?;
    let mut mind =
        Mind::open(store, engine, Disposition::HALF_FULL, false).map_err(|e| format!("{e:?}"))?;
    for (n, talk) in fs::read_to_string(talks)?.split("\n\n").enumerate() {
        let lines: Vec<&str> = talk.lines().filter(|l| !l.trim().is_empty()).collect();
        let Some((last, before)) = lines.split_last() else {
            continue;
        };
        let sides = [Side::Mind, Side::Them].into_iter().cycle();
        let mut before: Vec<_> = sides.zip(before.iter().rev().copied()).collect();
        before.reverse();
        let who = format!("stranger {n}");
        mind.join(&who, &before)?;
        let reply = mind.hear(&who, last)?;
        println!(
            "#\t{last}\t{}",
            reply.said.map_or(String::new(), |d| d.text)
        );
        for d in reply.drafts {
            println!(
                "{}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.4}",
                d.text,
                d.answers,
                d.holds,
                d.steers,
                d.fit,
                d.taught,
                d.called,
                d.worn,
                d.attuned,
                d.keeps,
                d.agrees,
                d.recites
            );
        }
    }
    Ok(())
}
