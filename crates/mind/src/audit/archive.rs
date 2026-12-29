//! Owner-only review. Cursors refer to immutable byte positions, including
//! records from before replies were numbered. No learner opens these files.
use super::{name, now, Audit, KEPT};
use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io::{self, BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::os::unix::fs::OpenOptionsExt;

const PAGE: usize = 40;
const WINDOW: u64 = 2 << 20;

/// A single original JSON line with the owner's latest annotation.
pub struct ArchiveRow {
    /// UTC day and offset, stable through append and restart.
    pub key: String,
    /// Original JSON, never interpolated directly into a response.
    pub line: String,
    /// Last saved decision for this exact turn.
    pub vote: Option<String>,
    /// A numeric replay attached privately to the original decision.
    pub review: Option<String>,
}

/// A bounded slice of the review archive, newest first.
pub struct ArchivePage {
    /// Rows on this page.
    pub rows: Vec<ArchiveRow>,
    /// Exclusive cursor for loading older records.
    pub before: Option<String>,
}

fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, "invalid archive request")
}
fn parse(key: &str, today: u64) -> io::Result<(u64, u64)> {
    let (day, offset) = key.split_once('-').ok_or_else(invalid)?;
    let day: u64 = day.parse().map_err(|_| invalid())?;
    let offset: u64 = offset.parse().map_err(|_| invalid())?;
    if day > today || today - day >= KEPT || format!("{day}-{offset}") != key {
        return Err(invalid());
    }
    Ok((day, offset))
}

// Old rows contain an array of strings. New rows contain full draft objects,
// including nested scores. Only top-level separators count.
fn draft_count(line: &str) -> Option<usize> {
    let (_, tail) = line.split_once("\"drafts\"")?;
    let tail = tail
        .trim_start()
        .strip_prefix(':')?
        .trim_start()
        .strip_prefix('[')?;
    let (mut quoted, mut escape, mut depth, mut n) = (false, false, 0usize, 0usize);
    for byte in tail.bytes() {
        if quoted {
            if escape {
                escape = false
            } else if byte == b'\\' {
                escape = true
            } else if byte == b'"' {
                quoted = false
            }
            continue;
        }
        match byte {
            b'"' => {
                if depth == 0 {
                    n += 1
                }
                quoted = true
            }
            b'{' => {
                if depth == 0 {
                    n += 1
                }
                depth += 1
            }
            b'[' => depth += 1,
            b']' if depth == 0 => return Some(n),
            b'}' | b']' => depth = depth.checked_sub(1)?,
            _ => {}
        }
    }
    None
}

fn boundary(f: &mut File, at: u64) -> io::Result<()> {
    if at > f.metadata()?.len() {
        return Err(invalid());
    }
    if at > 0 {
        f.seek(SeekFrom::Start(at - 1))?;
        let mut c = [0];
        f.read_exact(&mut c)?;
        if c[0] != b'\n' {
            return Err(invalid());
        }
    }
    Ok(())
}

impl Audit {
    fn annotations(&self, day: u64, extension: &str) -> io::Result<HashMap<String, String>> {
        let mut votes = HashMap::new();
        let path = self.0.join(name(day)).with_extension(extension);
        let f = match File::open(path) {
            Ok(f) => f,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(votes),
            Err(e) => return Err(e),
        };
        for line in BufReader::new(f).lines() {
            if let Some((key, v)) = line?.split_once('\t') {
                votes.insert(key.to_owned(), v.to_owned());
            }
        }
        Ok(votes)
    }
    /// Read up to forty original records. Skip incomplete tails and expire
    /// by UTC day even if no new writes have triggered file housekeeping.
    pub fn page(&self, cursor: &str) -> io::Result<ArchivePage> {
        let today = now() / 86400;
        let (start, limit) = if cursor.is_empty() {
            (today, None)
        } else {
            let (d, p) = parse(cursor, today)?;
            (d, Some(p))
        };
        let mut rows = Vec::new();
        let mut before = None;
        let mut size = 0;
        'days: for day in (today.saturating_sub(KEPT - 1)..=start).rev() {
            let mut f = match File::open(self.0.join(name(day))) {
                Ok(f) => f,
                Err(e) if e.kind() == io::ErrorKind::NotFound => {
                    if day == start && limit.is_some() {
                        return Err(invalid());
                    }
                    continue;
                }
                Err(e) => return Err(e),
            };
            let mut end = f.metadata()?.len();
            if let Some(pos) = limit.filter(|_| day == start) {
                boundary(&mut f, pos)?;
                end = pos;
            }
            let mut votes = self.annotations(day, "votes")?;
            let mut supplied = self.annotations(day, "extra")?;
            while end > 0 {
                let from = end.saturating_sub(WINDOW);
                f.seek(SeekFrom::Start(from))?;
                let mut buf = vec![0; (end - from) as usize];
                f.read_exact(&mut buf)?;
                let mut offset = end;
                for chunk in buf.split_inclusive(|c| *c == b'\n').rev() {
                    let after = offset;
                    offset -= chunk.len() as u64;
                    if from > 0 && offset == from {
                        break;
                    }
                    end = offset;
                    if !chunk.ends_with(b"\n") {
                        continue;
                    }
                    let Ok(line) = std::str::from_utf8(chunk) else {
                        continue;
                    };
                    let line = line.trim();
                    if !line.starts_with('{') || !line.ends_with('}') {
                        continue;
                    }
                    if rows.len() == PAGE || size + line.len() > WINDOW as usize {
                        before = Some(format!("{day}-{after}"));
                        break 'days;
                    }
                    let key = format!("{day}-{offset}");
                    size += line.len();
                    rows.push(ArchiveRow {
                        review: votes.remove(&format!("review:{key}")),
                        vote: votes.remove(&key),
                        line: if line.contains("\"heard\"") {
                            line.to_owned()
                        } else {
                            supplied.remove(&key).unwrap_or_else(|| line.to_owned())
                        },
                        key,
                    });
                }
                if end - from == WINDOW {
                    return Err(io::Error::other("oversize archive record"));
                }
            }
        }
        Ok(ArchivePage { rows, before })
    }

    /// Link a private decision comparison to a turn without exposing its identifier in Thoughts.
    pub fn decision(&self, key: &str, at: u64, index: usize, metrics: [f64; 4]) -> io::Result<()> {
        let (day, _) = parse(key, now() / 86400)?;
        let mut f = OpenOptions::new()
            .create(true)
            .append(true)
            .mode(0o600)
            .open(self.0.join(name(day)).with_extension("votes"))?;
        let [count, miss, shift, margin] = metrics;
        f.write_all(
            format!("review:{key}\t[{at},{index},{count},{miss},{shift},{margin}]\n").as_bytes(),
        )
    }

    /// Append a reversible annotation. Draft indices always use original order.
    pub fn vote(&self, key: &str, choice: &str) -> io::Result<()> {
        let (day, offset) = parse(key, now() / 86400)?;
        let path = self.0.join(name(day));
        let mut f = File::open(&path).map_err(|_| invalid())?;
        boundary(&mut f, offset)?;
        let mut row = String::new();
        BufReader::new(f.take(WINDOW)).read_line(&mut row)?;
        if !row.ends_with('\n') {
            return Err(invalid());
        }
        let count = if row.contains("\"heard\"") {
            draft_count(&row).filter(|n| *n > 0).ok_or_else(invalid)?
        } else if self.annotations(day, "extra")?.contains_key(key) {
            0
        } else {
            return Err(invalid());
        };
        if !matches!(choice, "good" | "bad" | "none") {
            let n: usize = choice
                .strip_prefix("prefer ")
                .ok_or_else(invalid)?
                .parse()
                .map_err(|_| invalid())?;
            if n >= count || choice != format!("prefer {n}") {
                return Err(invalid());
            }
        }
        let mut votes = OpenOptions::new()
            .create(true)
            .append(true)
            .mode(0o600)
            .open(path.with_extension("votes"))?;
        votes.write_all(format!("{key}\t{choice}\n").as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    #[test]
    fn draft_arrays_count_only_candidates() {
        assert_eq!(
            draft_count(r#"{"heard":"\"drafts\":[", "drafts": ["first ]", "second, \"one\""]}"#),
            Some(2)
        );
        assert_eq!(
            draft_count(
                r#"{"drafts":[{"text":"hi","scores":{"x":1},"reading":[1,2]},{"text":"two"}]}"#
            ),
            Some(2)
        );
        assert_eq!(draft_count(r#"{"drafts":[}"#), None);
        assert_eq!(draft_count(r#"{"drafts":[]}"#), Some(0));
    }
    #[test]
    fn old_and_new_rows_across_days() {
        let root = std::env::temp_dir().join(format!("archive-{}", std::process::id()));
        let audit = Audit::open(root.clone()).unwrap();
        let today = now() / 86400;
        for i in 0..125 {
            audit
                .write_at(
                    (today - 2 + i / 50) * 86400,
                    &format!(r#""heard":"{i}","drafts":["a", "b"]"#),
                )
                .unwrap();
        }
        let mut page = audit.page("").unwrap();
        let key = page.rows[0].key.clone();
        audit.vote(&key, "prefer 1").unwrap();
        for bad in ["prefer -1", "prefer 2", "bad\n", "prefer 0\tgood", "none "] {
            assert!(audit.vote(&key, bad).is_err())
        }
        audit.write(r#""heard":"extra","drafts":["x"]"#).unwrap();
        let mut n = 0;
        loop {
            for r in page.rows {
                assert!(r.line.contains(&format!(r#""heard":"{}""#, 124 - n)));
                n += 1;
            }
            let Some(before) = page.before else { break };
            page = audit.page(&before).unwrap();
        }
        assert_eq!(n, 125);
        let reopened = Audit::open(root.clone()).unwrap();
        assert_eq!(
            reopened.page("").unwrap().rows[1].vote.as_deref(),
            Some("prefer 1")
        );
        reopened.vote(&key, "none").unwrap();
        assert_eq!(
            reopened.page("").unwrap().rows[1].vote.as_deref(),
            Some("none")
        );
        assert!(audit.page("../bad").is_err());
        audit.forget(today + KEPT).unwrap();
        assert_eq!(fs::read_dir(&root).unwrap().count(), 0);
        fs::remove_dir(root).unwrap();
    }
}
