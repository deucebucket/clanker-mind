//! Count structural evidence in training sources or query a frozen development store.
use clanker_memory::{boundary, passages};
use clanker_mind::training::{conversations, groups, lessons};
use std::{collections::BTreeMap, env, fs};

fn sizes<'a>(text: impl Iterator<Item = &'a str>) -> [usize; 4] {
    let mut n = [0; 4];
    for s in text {
        n[match s.split_whitespace().count() {
            0..=3 => 0,
            4..=12 => 1,
            13..=29 => 2,
            _ => 3,
        }] += 1;
    }
    n
}

fn main() -> std::io::Result<()> {
    let mut args = env::args().skip(1);
    let mode = args.next().expect("talk, lessons or book");
    if mode == "sequence" {
        let path = args.next().expect("development weights");
        let store = clanker_memory::MemoryStore::open(path).expect("weights");
        for phrase in args {
            let words: Vec<String> = phrase.split_whitespace().map(str::to_lowercase).collect();
            println!(
                "{} words, pairs supported {}, triples {:?}, last pair endings {}",
                words.len(),
                store.settled_chain(&words),
                store.triplet_counts(&words),
                store.ending_count(&words)
            );
        }
        return Ok(());
    }
    for path in args {
        let text = fs::read_to_string(&path)?;
        match mode.as_str() {
            "talk" => {
                let mut counts = BTreeMap::new();
                let before = sizes(
                    groups(&text)
                        .flatten()
                        .inspect(|s| *counts.entry(boundary(s).code()).or_insert(0usize) += 1),
                );
                let kept = conversations(&text);
                println!(
                    "{path} groups {} kept {} sizes {:?} => {:?} signals {counts:?}",
                    groups(&text).count(),
                    kept.len(),
                    before,
                    sizes(kept.into_iter().flatten())
                );
            }
            "lessons" => {
                let kept = lessons(&text);
                println!(
                    "{path} groups {} kept {} remarks {:?} drafts {:?}",
                    groups(&text).count(),
                    kept.len(),
                    sizes(kept.iter().map(|l| l.remark.as_str())),
                    sizes(
                        kept.iter()
                            .flat_map(|l| l.drafts.iter().map(|d| d.text.as_str()))
                    )
                );
            }
            "book" => {
                let kept = passages(&text);
                println!(
                    "{path} kept {} sizes {:?}",
                    kept.len(),
                    sizes(kept.iter().map(String::as_str))
                );
            }
            _ => panic!("expected talk, lessons or book"),
        }
    }
    Ok(())
}
