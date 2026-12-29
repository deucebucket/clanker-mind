//! Output-only journal for the shared idle worker. The memory crate never
//! opens it. A cursor is an exclusive byte position, stable across appends.
use super::{list, quote, Activity, IdleOutput, Origin, Reflection, ReflectionSample, Review};
use std::fs::{File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

const WINDOW: u64 = 32 * 1024;
const PAGE: usize = 30;

pub(super) fn review_fields(r: &Review, version: &str) -> String {
    format!(
        r#""checked":0,"inferred":0,"strength":0,"path":[],"fragment":[],"phase":"review","source":"feedback","continued":false,"version":{},"review":{{"alternatives":{},"miss":{:.2},"shift":{:.2},"margin":{:.4}}}"#,
        quote(version),
        r.alternatives,
        r.miss,
        r.shift,
        r.margin
    )
}

pub(super) fn fields(out: &IdleOutput, endings: u32, version: &str) -> String {
    let r = &out.thought;
    let details = evidence(out, endings, version);
    format!(
        r#""checked":{},"inferred":{},"strength":{},"path":{},"fragment":{},{details}"#,
        r.checked,
        r.inferred,
        r.strength,
        list(r.path.iter().map(|w| quote(w))),
        list(r.fragment.iter().map(|w| quote(w)))
    )
}

fn evidence(out: &IdleOutput, endings: u32, version: &str) -> String {
    let phase = if out.dreaming { "dream" } else { "idle" };
    let source = out.origin.name();
    let continued = out.origin == Origin::Thread;
    let grounded = out.grounded();
    let version = quote(version);
    let triples = out
        .triples
        .as_ref()
        .map_or_else(|| "null".to_owned(), |n| format!("{n:?}"));
    format!(
        r#""phase":"{phase}","source":"{source}","continued":{continued},"grounded":{grounded},"version":{version},"evidence":{{"endings":{endings},"links":{:?},"orders":{:?},"support":{},"prior_at":{},"triples":{triples}}}"#,
        out.links, out.orders, out.thought.strength, out.prior_at
    )
}

pub(super) fn append(file: &Path, now: u64, sample: &ReflectionSample) -> io::Result<()> {
    let line = match &sample.output {
        Activity::Review(r) => format!(
            "{}\treview\t{}\t{:.2}\t{:.2}\t{:.4}\t{}\n",
            now, r.alternatives, r.miss, r.shift, r.margin, sample.version
        ),
        Activity::Association(out, endings) => {
            let r = &out.thought;
            format!(
                "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
                now,
                r.checked,
                r.inferred,
                r.path.join(" "),
                r.fragment.join(" "),
                out.origin.name(),
                out.prior_at,
                r.strength,
                out.links[0],
                out.links[1],
                out.orders
                    .iter()
                    .map(u32::to_string)
                    .collect::<Vec<_>>()
                    .join(" "),
                endings,
                sample.version,
                out.triples
                    .as_deref()
                    .unwrap_or_default()
                    .iter()
                    .map(u32::to_string)
                    .collect::<Vec<_>>()
                    .join(" ")
            )
        }
    };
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

fn valid_version(version: &str) -> bool {
    !version.is_empty()
        && version.len() <= 96
        && version
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".+-_".contains(&b))
}

fn decode(line: &str) -> Option<String> {
    let fields: Vec<_> = line.split('\t').collect();
    if let [at, "review", count, miss, shift, margin, version] = fields.as_slice() {
        let at = at.parse::<u64>().ok()?;
        let r = Review {
            key: None,
            alternative: 0,
            alternatives: count.parse().ok()?,
            miss: miss.parse().ok()?,
            shift: shift.parse().ok()?,
            margin: margin.parse().ok()?,
        };
        if at > 8_640_000_000_000_000
            || !(1..=24).contains(&r.alternatives)
            || !(0.0..=255.0).contains(&r.miss)
            || !(0.0..=255.0).contains(&r.shift)
            || !r.margin.is_finite()
            || r.margin < 0.0
            || !valid_version(version)
        {
            return None;
        }
        return Some(format!(r#"{{"at":{at},{}}}"#, review_fields(&r, version)));
    }
    let [at, checked, inferred, path, fragment, extra @ ..] = fields.as_slice() else {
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
    // Old entries cannot be reconstructed honestly from today's weights.
    let metadata = match extra {
        [] => r#""phase":"idle","source":"legacy","continued":false"#.to_owned(),
        [source, time, support, first, second, pairs, endings, version, tail @ ..] => {
            let triples = match tail {
                [] => None,
                [raw] => {
                    let counts = raw
                        .split_whitespace()
                        .map(str::parse::<u32>)
                        .collect::<Result<Vec<_>, _>>()
                        .ok()?;
                    if counts.len() != fragment.len().saturating_sub(2) {
                        return None;
                    }
                    Some(counts)
                }
                _ => return None,
            };
            let origin = match *source {
                "explore" => Origin::Explore,
                "thread" => Origin::Thread,
                "recent" => Origin::Recent,
                "revisit" => Origin::Revisit,
                _ => return None,
            };
            let dreaming = matches!(origin, Origin::Recent | Origin::Revisit);
            let prior_at = time.parse::<u64>().ok()?;
            let strength = support.parse::<f64>().ok()?;
            let links = [first.parse::<u32>().ok()?, second.parse::<u32>().ok()?];
            let orders = pairs
                .split_whitespace()
                .map(str::parse::<u32>)
                .collect::<Result<Vec<_>, _>>()
                .ok()?;
            if !strength.is_finite()
                || strength < 0.
                || links.contains(&0)
                || !valid_version(version)
                || (prior_at != 0) != matches!(origin, Origin::Thread | Origin::Revisit)
                || orders.len() != fragment.len().saturating_sub(1)
                || prior_at > 8_640_000_000_000_000
            {
                return None;
            }
            let out = IdleOutput {
                origin,
                dreaming,
                prior_at,
                links,
                orders,
                triples,
                thought: Reflection {
                    checked,
                    inferred,
                    strength,
                    path: path.iter().map(|w| w.to_string()).collect(),
                    fragment: fragment.iter().map(|w| w.to_string()).collect(),
                },
            };
            if !fragment.is_empty() && !out.grounded() {
                return None;
            }
            evidence(&out, endings.parse().ok()?, version)
        }
        _ => return None,
    };
    let path = list(path.into_iter().map(quote));
    let fragment = list(fragment.into_iter().map(quote));
    Some(format!(
        r#"{{"at":{at},"checked":{checked},"inferred":{inferred},"path":{path},"fragment":{fragment},{metadata}}}"#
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
    fn legacy_and_invalid_observations() {
        let old = decode("41\t18\t2\tsky air sun\tblue moon").unwrap();
        assert!(old.contains(r#""source":"legacy""#));
        assert!(!old.contains("evidence"));
        let v2 = "41\t18\t2\tsky air sun\tsky light blue\tthread\t32\t0.1\t3\t5\t7 8\t4\tv2";
        assert!(decode(v2).unwrap().contains(r#""triples":null"#));
        assert!(decode(&format!("{v2}\t6"))
            .unwrap()
            .contains(r#""triples":[6]"#));
        assert!(decode(&format!("{v2}\t6 7")).is_none());
        for bad in ["NaN", "inf", "-7"] {
            assert!(decode(&format!(
                "41\t18\t2\tsky air sun\tsky light\tthread\t32\t{bad}\t3\t5\t7\t0\tv1"
            ))
            .is_none());
        }
        assert!(
            decode("41\t18\t2\tsky air sun\tsky light\tthread\t32\t0.1\t3\t5\t1\t0\tv1").is_none()
        );
    }
    #[test]
    fn two_pages_survive_append_restart_and_bad_tail() {
        let file = std::env::temp_dir().join(format!(
            "mind-thoughts-{}-{}",
            std::process::id(),
            super::super::since_1970()
        ));
        assert_eq!(page(&file, None).unwrap(), r#"{"rows":[],"before":null}"#);
        let sample = ReflectionSample {
            recorded: 1234,
            tick: 12,
            at: std::time::Instant::now(),
            version: "0.1.0+abcd".into(),
            output: Activity::Association(
                IdleOutput {
                    origin: Origin::Revisit,
                    prior_at: 1,
                    dreaming: true,
                    links: [21, 7],
                    orders: vec![4],
                    triples: Some(vec![]),
                    thought: Reflection {
                        checked: 12,
                        inferred: 2,
                        strength: 0.4,
                        path: ["sun", "rain", "cloud"].map(String::from).to_vec(),
                        fragment: vec!["cloud".into(), "blue".into()],
                    },
                },
                3,
            ),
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
        assert!(latest.starts_with(r#"{"rows":[{"at":61,"checked":12,"inferred":2,"path":["sun","rain","cloud"],"fragment":["cloud","blue"],"#));
        assert!(latest.contains(r#""phase":"dream","source":"revisit""#));
        assert!(latest.contains(r#""links":[21, 7],"orders":[4],"support":0.4,"prior_at":1"#));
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
