//! Say whole conversations to a mind, each as a stranger, and print what it
//! answers and what it took the talk to be about.
//!
//! `chat <store> <repo> <conversations> [drafts]`: what is said, one line per
//! turn, and a blank line between conversations.

use std::fs;

use clanker_mind::{Disposition, EngineProcess, Mind};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [store, repo, talks, rest @ ..] = args.as_slice() else {
        return Err("chat <store> <repo> <conversations> [drafts]".into());
    };
    let shown = rest.first().map_or(Ok(0), |n| n.parse())?;
    let engine = EngineProcess::start(repo.as_ref())?;
    let mut mind =
        Mind::open(store, engine, Disposition::HALF_FULL, false).map_err(|e| format!("{e:?}"))?;
    for (n, talk) in fs::read_to_string(talks)?.split("\n\n").enumerate() {
        println!("\n# {n}");
        for line in talk.lines().filter(|l| !l.trim().is_empty()) {
            let reply = mind.hear(&format!("stranger {n}"), line)?;
            println!("> {line}");
            let said = reply.said.as_ref().map_or("(nothing)", |s| s.text.as_str());
            let minded: Vec<&str> = reply.minded.iter().map(|m| m.0.as_str()).collect();
            println!("< {said}   [{}]", minded.join(" "));
            let mut drafts = reply.drafts;
            drafts.sort_by(|a, b| b.worth().total_cmp(&a.worth()));
            for d in drafts.iter().take(shown) {
                println!("    {:.2} keeps {:.2}  {}", d.worth(), d.keeps, d.text);
            }
        }
    }
    Ok(())
}
