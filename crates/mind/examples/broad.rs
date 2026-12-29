//! How well the mind tells the reply somebody really got from nine others.
//!
//! `broad <words> <repo> <set>`: each line of the set has, between tabs, a
//! source, the place in its talk, the lines before the remark (0x1F between
//! them), the remark, the reply it really got, and others. Prints for each
//! line how good or bad the remark felt, then for each reply its worth as the
//! mind weighs it and how well it answers by its words alone.
//!
//! Not in the worth: how likely the mind was to put the reply together, where
//! it leaves the listener, and how well it holds together. The last tells
//! whole sentences from broken ones; here all are whole, and it would only
//! mark down people who write loosely. Choosing between the mind's own drafts
//! has to be tested on those.
//!
//! `tools/broad_set.py` makes the set and `tools/broad_table.py` reads this.

use std::fs;

use clanker_memory::{Cue, MemoryStore, Subject};
use clanker_mind::{read_all, Composed};
use clanker_vadugwi::Vadugwi;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [words, repo, set] = args.as_slice() else {
        return Err("broad <words> <repo> <set>".into());
    };
    let store = MemoryStore::open(words).map_err(|e| format!("{e:?}"))?;
    let set = fs::read_to_string(set)?;
    let rows: Vec<Vec<&str>> = set.lines().map(|l| l.split('\t').collect()).collect();
    let remarks: Vec<&str> = rows.iter().map(|r| r[3]).collect();
    let readings = read_all(repo.as_ref(), &remarks, 4)?;
    for (row, reading) in rows.iter().zip(&readings) {
        let before: Vec<&str> = row[2].split('\u{1F}').filter(|l| !l.is_empty()).collect();
        let mut subject = Subject::default();
        for line in before.iter().chain([&row[3]]) {
            subject.hear(line);
        }
        let prior = before.last().map(|s| clanker_memory::TurnWords::heard(s));
        let cue = Cue {
            text: row[3],
            felt: reading.felt,
            earlier: prior.as_ref(),
            subject: &subject,
            state: reading.felt,
            target: Vadugwi::NEUTRAL,
        };
        print!("{}", reading.felt.v);
        for reply in &row[4..] {
            let [taught, called] = store.taught(&cue, reply);
            let answers = store.answering(&cue, reply);
            let weighed = Composed {
                text: (*reply).to_owned(),
                reading: Vadugwi::NEUTRAL,
                predicted: Vadugwi::NEUTRAL,
                progress: 0.0,
                steers: 0.0,
                fit: 0.0,
                suits: 0.0,
                answers,
                holds: 0.0,
                taught,
                called,
                worn: store.worn(&cue, reply),
                recites: store.recites(&cue, reply),
                attuned: store.attuned(&cue, reply),
                keeps: store.keeps(&cue, reply),
                agrees: 0.0,
                repeats: 0.0,
            };
            print!("\t{:.6};{answers:.6}", weighed.worth());
        }
        println!();
    }
    Ok(())
}
