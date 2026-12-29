//! Output-only journal for the shared idle worker. The memory crate never
//! opens it. A cursor is an exclusive byte position, stable across appends.
use super::{list, quote, ReflectionSample};
use std::fs::{File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

const WINDOW: u64 = 32 * 1024;
const PAGE: usize = 30;

pub(super) fn append(file: &Path, now: u64, sample: &ReflectionSample) -> io::Result<()> {
    let line = format!(
        "{}\t{}\t{}\t{}\t{}\n",
        now,
        sample.checked,
        sample.inferred,
        sample.path.join(" "),
        sample.fragment.join(" ")
    );
    if decode(line.trim_end_matches('\n')).is_none() {
        return Err(io::Error::other("invalid thought"));
    }
    let mut f = OpenOptions::new()
        .create(true)
        .read(true)
        .append(true)
        .mode(0o600)
        .open(file)?;
    // After an interrupted write, separate the incomplete tail from the new entry.
    if f.metadata()?.len() > 0 {
        f.seek(SeekFrom::End(-1))?;
        let mut last = [0];
        f.read_exact(&mut last)?;
        if last[0] != b'\n' {
            f.write_all(b"\t!\n")?;
        }
    }
    f.write_all(line.as_bytes())
}

fn decode(line: &str) -> Option<String> {
    let fields: Vec<_> = line.split('\t').collect();
    let [at, checked, inferred, path, fragment] = fields.as_slice() else {
        return None;
    };
    let at = at.parse::<u64>().ok()?;
    let checked = checked.parse::<usize>().ok()?;
    let inferred = inferred.parse::<usize>().ok()?;
    if checked > 512 || inferred > checked || at > 8_640_000_000_000_000 {
        return None;
    }
    let path: Vec<_> = path.split_whitespace().collect();
    let fragment: Vec<_> = fragment.split_whitespace().collect();
    if path.len() != 3
        || fragment.len() > 7
        || path
            .iter()
            .chain(&fragment)
            .any(|w| w.len() > 48 || !w.chars().all(char::is_alphabetic))
    {
        return None;
    }
    let path = list(path.into_iter().map(quote));
    let fragment = list(fragment.into_iter().map(quote));
    Some(format!(
        r#"{{"at":{at},"checked":{checked},"inferred":{inferred},"path":{path},"fragment":{fragment}}}"#
    ))
}

pub(super) fn page(file: &Path, before: Option<u64>) -> io::Result<String> {
    let mut f = match File::open(file) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            return Ok(r#"{"rows":[],"before":null}"#.into())
        }
        other => other?,
    };
    let len = f.metadata()?.len();
    let end = before.unwrap_or(len).min(len);
    let start = end.saturating_sub(WINDOW);
    f.seek(SeekFrom::Start(start))?;
    let mut bytes = vec![0; (end - start) as usize];
    f.read_exact(&mut bytes)?;
    let mut cursor = end;
    let mut rows = Vec::new();
    for line in bytes.split_inclusive(|&b| b == b'\n').rev() {
        let offset = cursor - line.len() as u64;
        if offset == start && start != 0 {
            break;
        }
        cursor = offset;
        if let Some(row) = line
            .strip_suffix(b"\n")
            .and_then(|s| std::str::from_utf8(s).ok())
            .and_then(decode)
        {
            rows.push(row);
            if rows.len() == PAGE {
                break;
            }
        }
    }
    let next = if cursor == 0 || cursor == end {
        "null".into()
    } else {
        cursor.to_string()
    };
    Ok(format!(
        r#"{{"rows":{},"before":{next}}}"#,
        list(rows.into_iter())
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn two_pages_survive_append_restart_and_bad_tail() {
        let file = std::env::temp_dir().join(format!(
            "mind-thoughts-{}-{}",
            std::process::id(),
            super::super::since_1970()
        ));
        assert_eq!(page(&file, None).unwrap(), r#"{"rows":[],"before":null}"#);
        let sample = ReflectionSample {
            tick: 12,
            at: std::time::Instant::now(),
            checked: 12,
            inferred: 2,
            strength: 0.4,
            path: ["sun", "rain", "cloud"].map(String::from).to_vec(),
            fragment: vec!["sky".into(), "blue".into()],
        };
        for i in 1..=60 {
            append(&file, i, &sample).unwrap();
        }
        let page1 = page(&file, None).unwrap();
        assert_eq!(page1.matches("\"at\"").count(), 30);
        let before = page1
            .rsplit_once(':')
            .unwrap()
            .1
            .trim_end_matches('}')
            .parse()
            .unwrap();
        let mut bad = OpenOptions::new().append(true).open(&file).unwrap();
        bad.write_all(b"0\t1\t0\ta b c\t<script>\n999\t1\t0\ta b c\tpartial")
            .unwrap();
        append(&file, 61, &sample).unwrap();
        let latest = page(&file, Some(u64::MAX)).unwrap();
        assert!(latest.starts_with(r#"{"rows":[{"at":61,"checked":12,"inferred":2,"path":["sun","rain","cloud"],"fragment":["sky","blue"]}"#));
        assert!(!latest.contains("script") && !latest.contains("partial"));
        let page2 = page(&file, Some(before)).unwrap();
        assert_eq!(page2.matches("\"at\"").count(), 30);
        assert!(page2.starts_with(r#"{"rows":[{"at":30,"#));
        assert!(page2.ends_with(r#""before":null}"#));
        for i in 62..1200 {
            append(&file, i, &sample).unwrap();
        }
        assert_eq!(page(&file, None).unwrap().matches("\"at\"").count(), 30);
        std::fs::remove_file(file).unwrap();
    }
}
