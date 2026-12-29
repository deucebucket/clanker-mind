//! Synthetic evaluation only. One fresh chat per group. No persistence.
#[cfg(not(feature = "experimental-presence"))]
fn main() {
    eprintln!("enable experimental-presence");
}
#[cfg(feature = "experimental-presence")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use clanker_mind::{Disposition, DreamBank, EngineProcess, Mind};
    use std::io::{self, BufRead};
    let args: Vec<_> = std::env::args().collect();
    let mut m = Mind::open(
        &args[1],
        EngineProcess::start(args[2].as_ref())?,
        Disposition::HALF_FULL,
        false,
    )
    .map_err(|e| format!("{e:?}"))?;
    let bank = DreamBank::default();
    let mut forms = clanker_memory::PastForms::default();
    if let Some(path) = std::env::var_os("CLANKER_REVIEWED_FORMS") {
        for (i, line) in std::fs::read_to_string(path)?.lines().enumerate() {
            let (emphatic, simple) = line.split_once('\t').ok_or("invalid school contrast")?;
            if !forms.contrast(i as u64, emphatic, simple) {
                return Err(format!("invalid contrast {}", i + 1).into());
            }
        }
    }
    let fresh = |m: &Mind<EngineProcess>| {
        let mut chat = m.presence("fresh");
        chat.use_forms(&forms);
        chat.freeze_weights();
        if args.get(3).is_some_and(|s| s == "roles") {
            chat.enable_roles();
        }
        chat
    };
    let mut chat = fresh(&m);
    eprintln!("settled={} ties={:?}", m.memory().len(), m.memory().ties());
    for line in io::stdin().lock().lines() {
        let text = line?;
        if text.is_empty() {
            chat = fresh(&m);
            continue;
        }
        let paths = args.get(4).is_some_and(|s| s == "paths");
        let gaps = paths || args.get(4).is_some_and(|s| s == "gaps");
        let trace = gaps || args.get(4).is_some_and(|s| s == "trace");
        let listen = trace && text.starts_with("~ ");
        m.compose_replies(!listen);
        let text = if listen { &text[2..] } else { &text };
        let reply = m.hear_present(&mut chat, &bank, text)?;
        if listen {
            continue;
        }
        if gaps {
            let gap = chat.role_inquiry();
            let overlap = |text: &str| gap.as_ref().map_or(0, |i| m.question_overlap(i, text));
            let reason = gap.as_ref().map_or("-", |i| i.gap);
            let any = reply
                .drafts
                .iter()
                .map(|d| overlap(&d.text))
                .max()
                .unwrap_or(0);
            let said = reply.said.as_ref().map_or("", |d| d.text.as_str());
            let names = chat
                .role_receipt()
                .map(|r| r.witnesses.clone())
                .unwrap_or_default();
            if paths {
                let start = std::time::Instant::now();
                let questions = chat
                    .role_receipt()
                    .map(|r| {
                        m.memory()
                            .question_paths(r, text, args.get(5).is_none_or(|s| s != "local"))
                    })
                    .unwrap_or_default();
                println!("{reason}\t{}\t{questions:?}", start.elapsed().as_micros());
                continue;
            }
            println!("{names:?}\t{reason}\t{any}\t{}\t{said:?}", overlap(said));
            continue;
        }
        if args.get(4).is_some_and(|s| s == "trace") {
            let receipt = chat.role_receipt();
            let support = receipt.map(|r| r.witnesses.clone()).unwrap_or_default();
            let terms: Vec<_> = reply
                .drafts
                .iter()
                .map(|d| (d.text.clone(), d.worth(), d.contributions().to_vec()))
                .collect();
            println!("{support:?}\t{terms:?}");
            continue;
        }
        let drafts: Vec<_> = reply.drafts.iter().map(|d| d.text.as_str()).collect();
        let said = reply.said.as_ref().map_or("", |d| d.text.as_str());
        let filled = u8::from(reply.filled.is_some());
        println!("{said:?}\t{drafts:?}\t{filled}");
    }
    Ok(())
}
