//! Read-only occurrence audit on isolated weights. No labels or target words enter the parser.
use clanker_memory::{MemoryStore, Part};
use std::io::{self, BufRead};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args().nth(1).ok_or("missing bank")?;
    let store = MemoryStore::open(path).map_err(|e| format!("{e:?}"))?;
    #[cfg(feature = "experimental-presence")]
    let slots = store.slot_evidence();
    for line in io::stdin().lock().lines() {
        let text = line?;
        let mut rows = Vec::new();
        for (clause, s) in text.split_inclusive(['.', '!', '?', ';']).enumerate() {
            let parsed = store.parse(s);
            for (index, t) in parsed.words.iter().enumerate() {
                let counts = store.could_be(&t.word);
                let count = |p| counts.iter().find(|(k, _)| *k == p).map_or(0, |(_, n)| *n);
                #[cfg(feature = "experimental-presence")]
                let odds = slots.odds(
                    &t.word,
                    index.checked_sub(1).map(|j| parsed.words[j].word.as_str()),
                    parsed.words.get(index + 1).map(|n| n.word.as_str()),
                );
                #[cfg(not(feature = "experimental-presence"))]
                let odds = [0.0, 0.0];
                rows.push((
                    clause,
                    index,
                    t.word.clone(),
                    t.part.name(),
                    u8::from(t.sure),
                    count(Part::Thing),
                    count(Part::Action),
                    count(Part::Describer),
                    odds,
                ));
            }
        }
        println!("{rows:?}");
    }
    Ok(())
}
