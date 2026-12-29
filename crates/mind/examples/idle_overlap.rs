//! Count contiguous matches in documented development sources only. This audit
//! keeps temporary word indexes in memory and writes aggregate counts only.
use clanker_memory::{IdleCycle, MemoryStore};
use std::{
    collections::{BTreeMap, HashMap},
    fs, io,
    time::Duration,
};

fn words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric() && c != '\'' && c != '’')
        .map(|w| w.trim_matches(['\'', '’']).to_lowercase().replace('’', "'"))
        .filter(|w| !w.is_empty())
        .collect()
}
#[derive(Default)]
struct Node {
    children: HashMap<String, Node>,
    hits: usize,
    query: bool,
}
impl Node {
    fn find_mut(&mut self, key: &[String]) -> &mut Self {
        let mut p = self;
        for w in key {
            p = p.children.entry(w.clone()).or_default();
        }
        p
    }
    fn add(&mut self, key: &[String]) {
        self.find_mut(key).query = true;
    }
    fn scan(&mut self, unit: &str) {
        let w = words(unit);
        for i in 0..w.len() {
            let mut p = &mut *self;
            for word in &w[i..] {
                let Some(q) = p.children.get_mut(word) else {
                    break;
                };
                if q.query {
                    q.hits += 1
                }
                p = q;
            }
        }
    }
}
fn main() -> io::Result<()> {
    let mut args = std::env::args().skip(1);
    let store = MemoryStore::open(args.next().expect("frozen weights")).expect("open");
    let mut cycle = IdleCycle::default();
    let mut cases = vec![];
    let mut root = Node::default();
    for t in 1..=9600 {
        if let Some(out) = cycle.step(&store, t, t * 3000, Duration::from_secs(t * 3)) {
            let w = words(&out.thought.fragment.join(" "));
            if w.is_empty() {
                continue;
            }
            root.add(&w);
            for part in w.windows(3) {
                root.add(part)
            }
            cases.push((out.dreaming, w));
        }
    }
    let mut probe = String::new();
    io::stdin().read_line(&mut probe)?;
    let selected = words(&probe);
    if !selected.is_empty() {
        root.add(&selected);
        for part in selected.windows(3) {
            root.add(part)
        }
    }
    for (i, path) in args.enumerate() {
        let data = fs::read_to_string(path)?.replace("\r\n", "\n");
        let divider = if i == 0 { "\n" } else { "\n\n" };
        for unit in data.split(divider) {
            root.scan(unit)
        }
        if !selected.is_empty() {
            let triples: Vec<_> = selected.windows(3).map(|w| root.find_mut(w).hits).collect();
            println!(
                "through_source={i} contiguous={} triples={triples:?}",
                root.find_mut(&selected).hits
            );
        }
    }
    let mut rows = BTreeMap::new();
    for (dream, w) in &cases {
        let stats = rows.entry((*dream, w.len())).or_insert([0; 4]);
        let found = root.find_mut(w).hits > 0;
        let supported = w.len() >= 3 && w.windows(3).all(|p| root.find_mut(p).hits > 0);
        stats[0] += 1;
        stats[1] += usize::from(found);
        stats[2] += usize::from(supported);
        stats[3] += usize::from(supported && !found);
    }
    println!("dream length outputs matched all_triples all_triples_without_match");
    for ((d, n), [a, b, c, e]) in rows {
        println!("{d} {n} {a} {b} {c} {e}")
    }
    Ok(())
}
#[test]
fn contiguous_only() {
    let mut n = Node::default();
    let query = words("oak green leaf");
    n.add(&query);
    n.scan("oak green");
    n.scan("leaf");
    n.scan("oak green another leaf");
    assert_eq!(n.find_mut(&query).hits, 0);
    n.scan("An oak GREEN leaf, oak green leaf.");
    assert_eq!(n.find_mut(&query).hits, 2);
}
