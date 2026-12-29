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
    let fresh = |m: &Mind<EngineProcess>| {
        let mut chat = m.presence("fresh");
        chat.freeze_weights();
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
        let reply = m.hear_present(&mut chat, &bank, &text)?;
        let drafts: Vec<_> = reply.drafts.iter().map(|d| d.text.as_str()).collect();
        let said = reply.said.as_ref().map_or("", |d| d.text.as_str());
        let filled = u8::from(reply.filled.is_some());
        println!("{said:?}\t{drafts:?}\t{filled}");
    }
    Ok(())
}
