//! Diagnostics for possible name groups, reading frozen weights only.
#[cfg(not(feature = "experimental-presence"))]
fn main() {
    eprintln!("use --features experimental-presence");
}
#[cfg(feature = "experimental-presence")]
fn main() {
    use clanker_memory::MemoryStore;
    let store = MemoryStore::open(std::env::args().nth(1).unwrap()).unwrap();
    for line in std::io::stdin().lines() {
        let line = line.unwrap();
        let p = store.parse(&line);
        let alt = store.parse_with_names(&line);
        let field = |v: &Option<String>| v.clone().unwrap_or_default();
        println!(
            "{}\t{}\t{}\t{}",
            field(&p.actor),
            field(&p.action),
            field(&alt.actor),
            field(&alt.action)
        );
        if !std::env::args().any(|s| s == "--trace") {
            continue;
        }
        let words: Vec<_> = p.words.iter().map(|t| t.word.clone()).collect();
        for t in &p.words {
            print!(
                "{} {:?} {:?} ",
                t.word,
                t.part,
                store.name_evidence(&t.word)
            );
        }
        println!(
            "pairs={:?} actor={:?} action={:?}",
            store.sequence_counts(&words),
            p.actor,
            p.action
        );
    }
}
