//! Apply a batch of reviewed lessons to an isolated school. Each tab-separated
//! line contains a stable source ID, revision and two equivalent declarations,
//! or the single operation "withdraw" in place of the declarations.
#[cfg(not(feature = "experimental-presence"))]
fn main() {
    eprintln!("enable experimental-presence");
}

#[cfg(feature = "experimental-presence")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use clanker_memory::AttributeSchool;
    use std::io::{self, BufRead};
    let mut args = std::env::args_os().skip(1);
    let path = std::path::PathBuf::from(args.next().ok_or("missing school path")?);
    if args.next().is_some() {
        return Err("expected one school path".into());
    }
    let mut school = match AttributeSchool::load(&path) {
        Ok(s) => s,
        Err(e) if e.kind() == io::ErrorKind::NotFound => AttributeSchool::default(),
        Err(e) => return Err(e.into()),
    };
    let mut changed = 0;
    let mut rows = 0;
    for line in io::stdin().lock().lines() {
        let line = line?;
        let fields: Vec<_> = line.split('\t').collect();
        let update = match fields.as_slice() {
            [id, rev, "withdraw"] => school.withdraw(id.parse()?, rev.parse()?)?,
            [id, rev, a, b] => school.review(id.parse()?, rev.parse()?, a, b)?,
            _ => return Err("invalid school input".into()),
        };
        rows += 1;
        changed += usize::from(update);
    }
    if rows == 0 {
        return Err("no reviews".into());
    }
    if changed > 0 {
        school.save(&path)?;
    }
    println!("reviewed={rows} changed={changed}");
    Ok(())
}
