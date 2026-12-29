//! Compare exactly the same approved paragraphs with different rest schedules.
//! Use files produced by split_context_review. The probe never opens a live store.
use clanker_memory::{boundary, passages, Boundary, MemoryStore};
use clanker_mind::{Disposition, EngineProcess, Mind};
use std::{fs, path::Path};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [flag, dir, repo, folds] = args.as_slice() else {
        return Err("--reviewed NEW_FOLDER ENGINE FOLDS".into());
    };
    if flag != "--reviewed" {
        return Err("requires reviewed sources".into());
    }
    let pieces = (0..5)
        .map(|n| fs::read_to_string(Path::new(folds).join(format!("{n}.held"))))
        .collect::<Result<Vec<_>, _>>()?;
    let mut unique = std::collections::HashSet::new();
    for piece in &pieces {
        let lines = passages(piece);
        assert!(!lines.is_empty());
        assert_eq!(
            lines.join(" "),
            piece.split_whitespace().collect::<Vec<_>>().join(" ")
        );
        for line in lines {
            assert_eq!(boundary(&line), Boundary::Closed);
            assert!(unique.insert(line.to_lowercase()));
        }
    }
    let root = Path::new(dir);
    fs::create_dir(root)?;
    for reverse in [false, true] {
        for interval in [1, 2, 5] {
            for restart in [false, true] {
                let file = root.join(format!("{reverse}-{interval}-{restart}.words"));
                let engine = EngineProcess::start(repo.as_ref())?;
                let mut mind = Mind::open(&file, engine, Disposition::HALF_FULL, false)
                    .map_err(|e| format!("{e:?}"))?;
                let mut total = 0;
                for i in 0..pieces.len() {
                    let p = if reverse { pieces.len() - i - 1 } else { i };
                    total += mind.read_book(&pieces[p])?;
                    if (i + 1) % interval == 0 || i + 1 == pieces.len() {
                        mind.rest()?;
                    }
                    if restart && i + 1 < pieces.len() {
                        // read_book and rest both settle before returning.
                        drop(mind);
                        let engine = EngineProcess::start(repo.as_ref())?;
                        mind = Mind::open(&file, engine, Disposition::HALF_FULL, false)
                            .map_err(|e| format!("{e:?}"))?;
                    }
                }
                assert_eq!(total, unique.len());
                let before = mind.memory().ties();
                mind.close()?;
                let bank = MemoryStore::open(&file).unwrap();
                assert_eq!(bank.ties(), before);
                if restart {
                    assert!(
                        fs::read(&file)?
                            == fs::read(root.join(format!("{reverse}-{interval}-false.words")))?,
                        "restored weights diverged"
                    );
                }
                println!("restart={restart} reverse={reverse} interval={interval} sentences={total} words={} understood={} ties={before:?}",bank.len(),bank.understood());
            }
        }
    }
    Ok(())
}
