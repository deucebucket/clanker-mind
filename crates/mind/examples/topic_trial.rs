//! Compare topic evidence on broad.tsv. Read only, no visitor data or output text.
//! Run once with "reference" and once with "drafts" (every tenth row).
//! "timing" isolates the effect of learning each current turn before versus
//! after selecting from ten responses. Both sides share all previous updates.
//! Reference mode follows broad.rs. Draft mode uses fixed cues and one draft
//! pool, without speaker history, repetition penalties, fact slots or teaching.
use clanker_dynamics::{express, Params};
use clanker_memory::{Cue, MemoryStore, Subject};
use clanker_mind::{Composed, Disposition, EngineProcess, Mind, Reader};
use clanker_vadugwi::Vadugwi;
use std::io::{BufRead, BufReader};

fn candidate(store: &MemoryStore, cue: &Cue<'_>, text: &str) -> Composed {
    let [taught, called] = store.taught(cue, text);
    Composed {
        text: text.to_owned(),
        reading: Vadugwi::NEUTRAL,
        predicted: Vadugwi::NEUTRAL,
        progress: 0.0,
        steers: 0.0,
        fit: 0.0,
        suits: 0.0,
        holds: 0.0,
        agrees: 0.0,
        repeats: 0.0,
        answers: store.answering(cue, text),
        taught,
        called,
        worn: store.worn(cue, text),
        recites: store.recites(cue, text),
        attuned: store.attuned(cue, text),
        keeps: store.keeps(cue, text),
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [weights, repo, set, mode] = args.as_slice() else {
        return Err("topic_trial weights repo broad.tsv reference|drafts|timing".into());
    };
    if mode == "timing" {
        return timing(weights, repo, set);
    }
    let generated = match mode.as_str() {
        "reference" => false,
        "drafts" => true,
        _ => return Err("invalid mode".into()),
    };
    let mut mind = Mind::open(
        weights,
        EngineProcess::start(repo.as_ref())?,
        Disposition::HALF_FULL,
        false,
    )
    .map_err(|e| format!("{e:?}"))?;
    let mut reader = EngineProcess::start(repo.as_ref())?;
    let params = Params::default();
    println!("row,valence,n,baseline,novel,off,prior,no_agreement,old_words,new_words,old_recites,new_recites,old_answers,new_answers");
    for (i, line) in BufReader::new(std::fs::File::open(set)?)
        .lines()
        .enumerate()
    {
        let line = line?;
        if generated && i % 10 != 0 {
            continue;
        }
        let row: Vec<_> = line.split('\t').collect();
        assert_eq!(row.len(), 14);
        let before: Vec<_> = row[2].split('\u{1f}').filter(|s| !s.is_empty()).collect();
        let mut prior = Subject::default();
        for s in &before {
            prior.hear(s)
        }
        let mut subject = prior.clone();
        subject.hear(row[3]);
        let felt = reader.read(row[3])?.felt;
        let state = express(Vadugwi::NEUTRAL, felt, &params);
        let home = Disposition::HALF_FULL.baseline;
        let target = Vadugwi {
            v: home.v.max(state.v),
            d: home.d.max(state.d),
            w: home.w.max(state.w),
            ..home
        };
        let cue = Cue {
            text: row[3],
            earlier: before.last().copied(),
            subject: &subject,
            felt,
            state,
            target,
        };
        let mut pool = if generated {
            let recalled = mind.memory().recall("", &cue, 12, &params);
            mind.weigh_recalled(&cue, &recalled)?
        } else {
            row[4..]
                .iter()
                .map(|t| candidate(mind.memory(), &cue, t))
                .collect()
        };
        let n = pool.len();
        if n == 0 {
            println!("{i},{},0,-1,-1,-1,-1,-1,0,0,0,0,0,0", felt.v);
            continue;
        }
        let mut best = [(0, f64::NEG_INFINITY); 5];
        for (j, d) in pool.iter_mut().enumerate() {
            let normal = d.worth();
            let keeps = d.keeps;
            let agrees = d.agrees;
            d.keeps = mind.memory().keeps_novel(&cue, &d.text);
            assert!(d.keeps >= 0. && d.keeps <= keeps + 1e-12);
            let novel = d.worth();
            d.keeps = 0.;
            let off = d.worth();
            d.keeps = mind.memory().keeps(
                &Cue {
                    subject: &prior,
                    ..cue
                },
                &d.text,
            );
            let historical = d.worth();
            d.keeps = keeps;
            d.agrees = 0.;
            let alone = d.worth();
            d.agrees = agrees;
            for (winner, s) in best.iter_mut().zip([normal, novel, off, historical, alone]) {
                assert!(s.is_finite());
                if s >= winner.1 {
                    *winner = (j, s)
                }
            }
        }
        // Last wins ties, as in Mind::hear. In reference mode this also
        // requires the real answer (index zero) to beat all alternatives.
        let [a, b, c, d, e] = best.map(|p| p.0);
        let old = &pool[a];
        let new = &pool[b];
        println!(
            "{i},{},{n},{a},{b},{c},{d},{e},{},{},{},{},{},{}",
            felt.v,
            old.text.split_whitespace().count(),
            new.text.split_whitespace().count(),
            old.recites,
            new.recites,
            old.answers,
            new.answers
        );
    }
    Ok(())
}

/// Sequential replay. Only the topic graph learns. Prior lines supply context
/// and are not themselves re-taught. No sidecars or generated replies are saved.
fn timing(weights: &str, repo: &str, set: &str) -> Result<(), Box<dyn std::error::Error>> {
    let mut store = MemoryStore::open(weights).map_err(|e| format!("{e:?}"))?;
    let mut reader = EngineProcess::start(repo.as_ref())?;
    println!("row,valence,n,baseline,deferred");
    for (i, line) in BufReader::new(std::fs::File::open(set)?)
        .lines()
        .enumerate()
    {
        let line = line?;
        let row: Vec<_> = line.split('\t').collect();
        assert_eq!(row.len(), 14);
        let before: Vec<_> = row[2].split('\u{1f}').filter(|s| !s.is_empty()).collect();
        let mut seen = Subject::default();
        for s in &before {
            seen.hear(s)
        }
        let mut subject = seen.clone();
        subject.hear(row[3]);
        let felt = reader.read(row[3])?.felt;
        let cue = Cue {
            text: row[3],
            earlier: before.last().copied(),
            subject: &subject,
            felt,
            state: felt,
            target: Vadugwi::NEUTRAL,
        };
        let mut pool: Vec<_> = row[4..]
            .iter()
            .map(|t| candidate(&store, &cue, t))
            .collect();
        let winner = |pool: &[Composed]| {
            pool.iter()
                .enumerate()
                .max_by(|(_, a), (_, b)| a.worth().total_cmp(&b.worth()))
                .unwrap()
                .0
        };
        let deferred = winner(&pool);
        store.overhear_talk(&mut seen, row[3]);
        for d in &mut pool {
            d.keeps = store.keeps(&cue, &d.text)
        }
        let live = winner(&pool);
        println!("{i},{},10,{live},{deferred}", felt.v);
    }
    Ok(())
}
