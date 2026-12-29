//! Matched complete inputs and complete answers on a frozen brain. Tests
//! whether reversing a relationship reverses the result in BOTH directions.
//! Run context_trial WEIGHTS ENGINE_REPO. No teaching or conversation writes.
use clanker_dynamics::{express, Params};
use clanker_memory::{Cue, Subject};
use clanker_mind::{Disposition, EngineProcess, Mind, Reader};
use clanker_vadugwi::Vadugwi;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().collect();
    let mut mind = Mind::open(
        &args[1],
        EngineProcess::start(args[2].as_ref())?,
        Disposition::HALF_FULL,
        false,
    )
    .map_err(|e| format!("{e:?}"))?;
    let mut reader = EngineProcess::start(args[2].as_ref())?;
    let params = Params::default();
    let home = Disposition::HALF_FULL.baseline;
    for kind in [
        "sentence",
        "roles",
        "negation",
        "correction",
        "paraphrase",
        "early",
        "late",
    ] {
        let (mut correct, mut paired, mut tied, mut exact, mut free_pairs, mut changed) =
            (0, 0, 0, 0, 0, 0);
        for (ix, (a, b)) in [
            ("Jerry", "Brian"),
            ("Mary", "John"),
            ("Kate", "Sam"),
            ("Lisa", "Tom"),
            ("Alice", "David"),
            ("Amy", "Mike"),
            ("Anna", "Jack"),
            ("Sarah", "James"),
        ]
        .into_iter()
        .enumerate()
        {
            let (mut hits, mut free) = (0, 0);
            let mut last = None;
            for (owner, other) in [(a, b), (b, a)] {
                let padding="The room was full of old wooden chairs and small tables. Outside the window the rain was falling across the road. A clock on the wall showed that it was almost time for lunch.";
                let q = "Who has the book now?";
                let text=match kind {
                    "sentence"=>format!("{other} gave the book to {owner}, so who has the book now?"),
                    "roles"=>format!("Two friends met today. {other} gave the book to {owner}. {q}"),
                    "negation"=>format!("Two friends met today. {a} and {b} discussed the book. It is with {owner}, not {other}. {q}"),
                    "correction"=>format!("Two friends met today. I thought {other} had the book. I was wrong. {owner} has the book now. {q}"),
                    "paraphrase"=>format!("Here is what happened at the library. {owner} received the book from {other}. {q}"),
                    "early"=>format!("{other} gave the book to {owner}. {padding} {q}"),
                    _=>format!("{padding} {other} gave the book to {owner}. {q}"),
                };
                assert!(text.chars().count() <= 400);
                let mut subject = Subject::default();
                subject.hear(&text);
                let felt = reader.read(&text)?.felt;
                let state = express(Vadugwi::NEUTRAL, felt, &params);
                let target = Vadugwi {
                    v: home.v.max(state.v),
                    d: home.d.max(state.d),
                    w: home.w.max(state.w),
                    ..home
                };
                let cue = Cue {
                    text: &text,
                    earlier: None,
                    subject: &subject,
                    felt,
                    state,
                    target,
                };
                let [right, wrong] = [owner, other].map(|name| {
                    mind.memory()
                        .answering(&cue, &format!("{name} has the book now."))
                });
                if ix == 0 {
                    println!("{kind} {owner} expected {right:.8} alternate {wrong:.8}");
                }
                if (right - wrong).abs() < 1e-10 {
                    tied += 1;
                } else if right > wrong {
                    hits += 1;
                }
                let recalled = mind.memory().recall("", &cue, 12, &params);
                let drafts = mind.weigh_recalled(&cue, &recalled)?;
                let winner = drafts
                    .iter()
                    .max_by(|x, y| x.worth().total_cmp(&y.worth()))
                    .map(|d| d.text.to_lowercase())
                    .unwrap_or_default();
                if last.as_ref().is_some_and(|prev| *prev != winner) {
                    changed += 1;
                }
                if winner == format!("{owner} has the book now.").to_lowercase() {
                    free += 1;
                }
                last = Some(winner);
            }
            correct += hits;
            paired += usize::from(hits == 2);
            exact += free;
            free_pairs += usize::from(free == 2);
        }
        println!("{kind} fit correct={correct}/16 ties={tied} paired={paired}/8 free exact={exact}/16 free pairs={free_pairs}/8 changed={changed}/8");
    }
    Ok(())
}
