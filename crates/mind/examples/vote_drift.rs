//! Isolate the learned score delta from an owner preference in RAM.
//! Input TSV groups contain prompt, preferred and rejected draft. The first
//! row teaches once. All other rows are probes, never training examples.
use clanker_memory::{Cue, Marked, MemoryStore, Subject};
use clanker_vadugwi::Vadugwi;

fn cue<'a>(text: &'a str, subject: &'a Subject) -> Cue<'a> {
    Cue {
        text,
        subject,
        earlier: None,
        felt: Vadugwi::NEUTRAL,
        state: Vadugwi::NEUTRAL,
        target: Vadugwi::NEUTRAL,
    }
}
fn main() {
    let mut store = MemoryStore::open(std::env::args().nth(1).unwrap()).unwrap();
    let rows: Vec<_> = std::io::stdin()
        .lines()
        .map(|line| {
            let row = line.unwrap();
            let parts: [String; 3] = row
                .split('\t')
                .map(str::to_owned)
                .collect::<Vec<_>>()
                .try_into()
                .unwrap();
            let mut subject = Subject::default();
            subject.hear(&parts[0]);
            (parts, subject)
        })
        .collect();
    let scores = |bank: &MemoryStore| {
        rows.iter()
            .map(|([prompt, a, b], subject)| {
                let c = cue(prompt, subject);
                let x = bank.taught(&c, a);
                let y = bank.taught(&c, b);
                [x[0] - y[0], x[1] - y[1]]
            })
            .collect::<Vec<_>>()
    };
    let before = scores(&store);
    let ([prompt, a, b], subject) = &rows[0];
    for (step, reversed) in [false, true, true].into_iter().enumerate() {
        let drafts = [a, b].map(|text| {
            let good = (text == a) != reversed;
            Marked {
                text: text.clone(),
                good,
                best: good,
                wrong: Vec::new(),
            }
        });
        store.lesson(&cue(prompt, subject), &drafts, &[0., 0.], 1.);
        for (index, (x, y)) in scores(&store).iter().zip(&before).enumerate() {
            println!("{} {} {:.8} {:.8}", step, index, x[0] - y[0], x[1] - y[1]);
        }
    }
}
