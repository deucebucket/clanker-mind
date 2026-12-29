//! Controlled acquisition on isolated, disposable weights. Every test entity is invented.
//! Run with a new scratch directory and an optional frozen development .words file.
use clanker_mind::{Disposition, EngineProcess, Mind};
use std::{fs, path::Path, time::Instant};
const N: usize = 24;

fn label(n: usize) -> String {
    format!(
        "{}{}",
        ["zav", "lom", "bex", "tir", "mok", "pev", "ruz", "vig"][n % 8],
        ["enna", "ovo", "iki", "aru", "ezi", "uma", "oro", "iva"][n / 8]
    )
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [mode, dir, source @ ..] = args.as_slice() else {
        return Err("mode new_directory [frozen.words]".into());
    };
    assert!(matches!(
        mode.as_str(),
        "empty"
            | "basic"
            | "lesson"
            | "reversed"
            | "primed"
            | "volume"
            | "split"
            | "split-reversed"
            | "split-primed"
            | "incumbent"
            | "adapted"
    ));
    let dir = Path::new(dir);
    fs::create_dir(dir)?;
    let path = dir.join("trial.words");
    let repo = Path::new("clanker");
    if matches!(mode.as_str(), "incumbent" | "adapted") {
        fs::copy(&source[0], &path)?;
    }
    let open = || {
        let mut mind = Mind::open(
            &path,
            EngineProcess::start(repo).unwrap(),
            Disposition::HALF_FULL,
            false,
        )
        .unwrap();
        mind.exclude_chat_examples();
        mind
    };
    let mut mind = open();
    let mut text = String::new();
    let basics = [
        "book", "lamp", "key", "cup", "clock", "ball", "hat", "ring", "scarf", "glove", "coat",
        "bag",
    ];
    let places = [
        "shelf", "desk", "door", "sink", "wall", "window", "chair", "box", "bed", "bench", "rack",
        "table",
    ];
    let pair = |i: usize| {
        if matches!(mode.as_str(), "reversed" | "split-reversed") {
            (i + N / 2) % N
        } else {
            i
        }
    };
    let group = |item: &str, place: &str, r: usize| {
        let question = match r % 3 {
            0 => format!("Where is the {item}?"),
            1 => format!("Have you seen the {item}?"),
            _ => format!(
                "I need the {item} before we leave for the station. Do you know where it is?"
            ),
        };
        let answer = match (r / 3) % 3 {
            0 => format!("The {item} is near the {place}."),
            1 => format!("I left the {item} beside the {place}."),
            _ => format!("I saw the {item} by the {place} this morning."),
        };
        let answer = if mode.starts_with("split") && !basics.contains(&item) {
            match (r / 3) % 3 {
                0 => format!("It is near the {place}."),
                1 => format!("I left it beside the {place}."),
                _ => format!("I saw it by the {place} this morning."),
            }
        } else {
            answer
        };
        format!("{question}\n{answer}\n\n")
    };
    if matches!(
        mode.as_str(),
        "basic" | "primed" | "split-primed" | "volume"
    ) {
        for r in 0..18 {
            for (i, basic) in basics.iter().enumerate() {
                let j = if mode == "volume" { (i + r) % 12 } else { i };
                text.push_str(&group(basic, places[j], r));
            }
        }
    }
    if matches!(
        mode.as_str(),
        "lesson"
            | "reversed"
            | "primed"
            | "volume"
            | "split"
            | "split-reversed"
            | "split-primed"
            | "adapted"
    ) {
        for r in 0..27 {
            for i in 0..N {
                text.push_str(&group(&label(i), &label(N + pair(i)), r));
            }
        }
    }
    let start = Instant::now();
    if !text.is_empty() {
        let total = text.lines().filter(|s| !s.is_empty()).count();
        if mode == "adapted" {
            // On a previously sorted store, sorting on a tiny lesson would erase
            // prior shape counts. Add these reviewed pairs without re-sorting.
            let turns: Vec<_> = text.lines().filter(|s| !s.is_empty()).collect();
            let reads = clanker_mind::read_all(repo, &turns, 2)?;
            let pairs: Vec<_> = turns.iter().copied().zip(&reads).collect();
            for group in pairs.as_chunks::<2>().0 {
                mind.overhear(group)
            }
            mind.rest()?;
        } else {
            assert_eq!(mind.overhear_all(repo, &text, 2)?, total);
        }
        mind.close()?;
        mind = open();
    }
    let elapsed = start.elapsed().as_secs_f64();
    let mut weight = 0;
    let mut shared = 0;
    let mut best = 0;
    let mut strength = 0.;
    let mut replies = 0;
    let mut hits = [0; 2];
    let mut wrong = 0;
    let mut exact = 0;
    let mut recalled = 0;
    let targets: Vec<_> = (N..2 * N).map(label).collect();
    // Inspect the whole bank before the first quiz item can change its counts.
    for i in 0..N {
        let word = label(i);
        let target = &targets[pair(i)];
        weight += mind.memory().entry(&word).map_or(0, |e| e.weight);
        let links = mind.memory().links(&word, None, 100);
        best += usize::from(links.first().is_some_and(|l| &l.word == target));
        if let Some(link) = links.iter().find(|l| &l.word == target) {
            shared += link.shared;
            strength += link.strength;
        }
    }
    let words = mind.memory().len();
    for (k, score) in hits.iter_mut().enumerate() {
        for i in 0..N {
            let word = label(i);
            let target = &targets[pair(i)];
            let ask = if k == 0 {
                format!("Where did you leave the {word}?")
            } else {
                format!("We are leaving soon and I still have a few things to collect before the train arrives. Can you tell me where I should look for the {word}?")
            };
            assert!(!text.lines().any(|line| line == ask));
            let reply = mind.hear(&format!("subject{k}x{i}"), &ask)?;
            recalled += usize::from(reply.recalled.iter().any(|r| &r.word == target));
            if let Some(said) = reply.said {
                replies += 1;
                let answer = said.text.to_lowercase();
                let tokens: Vec<_> = answer.split(|c: char| !c.is_alphabetic()).collect();
                let other = targets
                    .iter()
                    .any(|w| w != target && tokens.contains(&w.as_str()));
                *score += usize::from(!other && tokens.contains(&target.as_str()));
                wrong += usize::from(other);
                exact += usize::from(text.lines().any(|line| line.to_lowercase() == answer));
            }
        }
    }
    println!("{mode} training_and_reopen_s={elapsed:.2} words={words} weight={weight} shared={shared} top1={best}/{N} mean_strength={:.4} recalled={recalled}/48 answered={replies}/48 short={} long={} wrong_target={wrong} verbatim_lesson={exact}",strength/N as f64,hits[0],hits[1]);
    Ok(())
}
