//! Development diagnostics. Read only externally supplied sequences and
//! show the evidence available before attributing a preference to any word.
use clanker_memory::MemoryStore;
fn main() {
    let store = MemoryStore::open(std::env::args().nth(1).unwrap()).unwrap();
    for line in std::io::stdin().lines() {
        let line = line.unwrap();
        let p = store.parse(&line);
        let words: Vec<_> = p.words.iter().map(|w| w.word.clone()).collect();
        println!(
            "action {:?} roles {:?} triples {:?} pairs {:?} endings {}",
            p.action,
            p.words.iter().map(|w| w.part).collect::<Vec<_>>(),
            store.triplet_counts(&words),
            words
                .windows(2)
                .map(|pair| store.settled_chain(pair))
                .collect::<Vec<_>>(),
            store.ending_count(&words)
        );
    }
}
