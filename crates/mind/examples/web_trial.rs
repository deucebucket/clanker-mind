//! Paired, read-only recall and draft comparison on broad.tsv.
//! Prints numeric diagnostics only. Every stride-th row gets full generation.
//! Run against a clean copy of a weights file without sidecars.
use clanker_dynamics::{express, Params};
use clanker_memory::{Cue, Recalled, Subject};
use clanker_mind::{Disposition, EngineProcess, Mind, Reader};
use clanker_vadugwi::Vadugwi;
use std::io::{BufRead, BufReader};

fn words(text: &str) -> impl Iterator<Item = String> + '_ {
    text.split(|c: char| !c.is_alphanumeric() && c != '\'')
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [path, root, set, stride] = args.as_slice() else {
        return Err("web_trial weights repo broad.tsv stride".into());
    };
    let stride: usize = stride.parse()?;
    let mut reader = EngineProcess::start(root.as_ref())?;
    let mut mind = Mind::open(
        path,
        EngineProcess::start(root.as_ref())?,
        Disposition::HALF_FULL,
        false,
    )
    .map_err(|e| format!("{e:?}"))?;
    let params = Params::default();
    println!("row,source,place,length,question,least,valence,changed,old_hit,new_hit,old_top,new_top,generated,drafts_changed,winner_changed,old_len,new_len,old_ref,new_ref,old_recites,new_recites");
    for (i, line) in BufReader::new(std::fs::File::open(set)?)
        .lines()
        .enumerate()
    {
        let line = line?;
        let row: Vec<_> = line.split('\t').collect();
        assert_eq!(row.len(), 14);
        let mut subject = Subject::default();
        let mut state = Vadugwi::NEUTRAL;
        let before: Vec<_> = row[2].split('\u{1f}').filter(|l| !l.is_empty()).collect();
        for (j, l) in before.iter().enumerate() {
            subject.hear(l);
            if (before.len() - j) % 2 == 0 {
                state = express(state, reader.read(l)?.felt, &params);
            }
        }
        let text = row[3];
        subject.hear(text);
        let felt = reader.read(text)?.felt;
        state = express(state, felt, &params);
        let home = Disposition::HALF_FULL.baseline;
        let target = Vadugwi {
            v: home.v.max(state.v),
            d: home.d.max(state.d),
            w: home.w.max(state.w),
            ..home
        };
        let prior = before.last().map(|s| clanker_memory::TurnWords::heard(s));
        let cue = Cue {
            text,
            subject: &subject,
            earlier: prior.as_ref(),
            felt,
            state,
            target,
        };
        let store = mind.memory();
        let least = words(text)
            .map(|w| store.entry(&w).map_or(0, |e| e.weight))
            .min()
            .unwrap_or(0);
        let old = store.recall("", &cue, 12, &params);
        let new = store.recall_with("", &cue, 12, &params, true);
        let reference: Vec<_> = words(row[4]).collect();
        let hit = |r: &[Recalled]| u8::from(r.iter().any(|a| reference.contains(&a.word)));
        let top = |r: &[Recalled]| u8::from(r.first().is_some_and(|a| reference.contains(&a.word)));
        let changed = old.iter().map(|a| &a.word).ne(new.iter().map(|a| &a.word));
        print!(
            "{i},{},{},{},{},{least},{},{},{},{},{},{}",
            row[0],
            row[1],
            words(text).count(),
            u8::from(text.contains('?')),
            felt.v,
            u8::from(changed),
            hit(&old),
            hit(&new),
            top(&old),
            top(&new)
        );
        if stride == 0 || i % stride != 0 {
            println!(",0,,,,,,,,");
            continue;
        }
        let mut draft = |r: &[Recalled]| -> std::io::Result<_> {
            let mut drafts = mind.weigh_recalled(&cue, r)?;
            drafts.sort_by(|a, b| a.worth().total_cmp(&b.worth()));
            Ok(drafts)
        };
        let a = draft(&old)?;
        let b = if old == new { a.clone() } else { draft(&new)? };
        let best = |d: &[clanker_mind::Composed]| {
            d.last()
                .map_or((String::new(), 0.0), |c| (c.text.clone(), c.recites))
        };
        let (x, rx) = best(&a);
        let (y, ry) = best(&b);
        let overlap = |s: &str| words(s).filter(|w| reference.contains(w)).count();
        println!(
            ",1,{},{},{},{},{},{},{rx},{ry}",
            u8::from(a.iter().map(|d| &d.text).ne(b.iter().map(|d| &d.text))),
            u8::from(x != y),
            words(&x).count(),
            words(&y).count(),
            overlap(&x),
            overlap(&y)
        );
    }
    Ok(())
}
