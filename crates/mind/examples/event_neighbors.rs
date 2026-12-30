//! Offline question for #87. Does the existing web distinguish the last noun
//! in matched frames? No sentence, neighbor, visitor word or draft is printed.
#[cfg(feature = "experimental-presence")]
mod audit {
    use clanker_memory::MemoryStore;
    use std::collections::{BTreeMap, BTreeSet};

    type Profile = BTreeMap<String, f64>;
    fn profile(store: &MemoryStore, word: &str) -> Profile {
        let links = store.links(word, None, usize::MAX);
        let norm = links.iter().map(|l| l.strength.powi(2)).sum::<f64>().sqrt();
        links
            .into_iter()
            .map(|l| (l.word, l.strength / norm))
            .collect()
    }
    fn cosine(a: &Profile, b: &Profile) -> f64 {
        a.iter()
            .filter_map(|(word, x)| b.get(word).map(|y| x * y))
            .sum()
    }
    fn pairs(data: &str) -> Vec<(&str, &str)> {
        data.lines()
            .map(|line| {
                let (l, r) = line.split_once('\t').unwrap();
                let (a, x) = l.strip_suffix('.').unwrap().rsplit_once(' ').unwrap();
                let (b, y) = r.strip_suffix('.').unwrap().rsplit_once(' ').unwrap();
                assert_eq!(a, b);
                assert_ne!(x, y);
                assert!([x, y].iter().all(|w| w.chars().all(char::is_alphabetic)));
                (x, y)
            })
            .collect()
    }
    fn totals(values: &[(Vec<f64>, Vec<f64>)], mask: usize) -> [usize; 4] {
        let score = |v: &[f64]| {
            v.iter()
                .enumerate()
                .map(|(i, x)| if mask & (1 << i) == 0 { *x } else { -x })
                .sum::<f64>()
        };
        let mut result = [0; 4];
        for (place, event) in values {
            let (p, e) = (score(place), score(event));
            result[0] += usize::from(p < 0. && e > 0.);
            result[1] += usize::from(p < 0.) + usize::from(e > 0.);
            result[2] += usize::from(p == 0.) + usize::from(e == 0.);
            result[3] += usize::from(e > p);
        }
        result
    }
    #[test]
    fn labels_ties_and_comparisons_are_separate() {
        let v = vec![
            (vec![-1.], vec![2.]),
            (vec![1.], vec![3.]),
            (vec![0.], vec![0.]),
        ];
        assert_eq!(totals(&v, 0), [1, 3, 2, 2]);
        assert_eq!(totals(&v, 1), [0, 1, 2, 0]);
        let a = Profile::from([("one".into(), 0.8), ("two".into(), 0.6)]);
        assert_eq!(cosine(&a, &a), 1.);
        assert_eq!(cosine(&a, &Profile::new()), 0.);
    }
    pub(super) fn run() {
        let path = std::path::PathBuf::from(std::env::args_os().nth(1).unwrap());
        assert!(path.is_file());
        let store = MemoryStore::open(path).unwrap();
        let lessons = pairs(include_str!("../../../tools/event_place_lessons.tsv"));
        assert_eq!(lessons.len(), 7);
        let mut seen = BTreeSet::new();
        let anchors: Vec<_> = lessons
            .into_iter()
            .map(|(event, place)| {
                assert!(seen.insert(event) && seen.insert(place));
                (profile(&store, event), profile(&store, place))
            })
            .collect();
        println!(
            "anchors_without_links={}",
            anchors
                .iter()
                .map(|(a, b)| usize::from(a.is_empty()) + usize::from(b.is_empty()))
                .sum::<usize>()
        );
        for (name, data, n) in [
            (
                "matched",
                include_str!("../../../tools/event_minimal_pairs.tsv"),
                8,
            ),
            (
                "transfer",
                include_str!("../../../tools/event_neighbor_transfer.tsv"),
                16,
            ),
        ] {
            let mut empty = 0;
            let mut contrasts = |word| {
                let p = profile(&store, word);
                empty += usize::from(p.is_empty());
                anchors
                    .iter()
                    .map(|(e, l)| cosine(&p, e) - cosine(&p, l))
                    .collect::<Vec<_>>()
            };
            let values: Vec<_> = pairs(data)
                .into_iter()
                .filter_map(|(place, event)| {
                    if seen.contains(event) || seen.contains(place) {
                        return None;
                    }
                    assert!(seen.insert(event) && seen.insert(place));
                    Some((contrasts(place), contrasts(event)))
                })
                .collect();
            assert_eq!(values.len(), if name == "matched" { 7 } else { n });
            let actual = totals(&values, 0);
            let masks = 1 << anchors.len();
            let equal_or_better = (0..masks)
                .filter(|m| totals(&values, *m)[0] >= actual[0])
                .count();
            println!("{name} reserved={n} disjoint={} empty={empty} joint={} correct={} ties={} ordered={} swaps_ge_joint={equal_or_better}/{masks}",values.len(),actual[0],actual[1],actual[2],actual[3]);
        }
    }
}
#[cfg(feature = "experimental-presence")]
fn main() {
    audit::run()
}
#[cfg(not(feature = "experimental-presence"))]
fn main() {
    eprintln!("enable experimental-presence")
}
