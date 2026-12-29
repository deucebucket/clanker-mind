//! Compare dialogue groups and book passages without writing any training data.
//! Give the reference first. Each following source is compared with all earlier
//! sources. Normalization preserves speaker boundaries, punctuation and order.
use clanker_memory::{boundary, passages, Boundary};
use clanker_mind::training::groups;
use std::{collections::HashSet, env, fs};

#[derive(Default, Debug, PartialEq)]
struct Report {
    scanned: usize,
    passed: usize,
    local_repeats: usize,
    earlier: usize,
    new_groups: usize,
    new_lines: usize,
    lengths: [usize; 4],
    clips: usize,
    closed_clips: usize,
}

type Seen = HashSet<String>;
impl Report {
    fn check(&mut self, group: &[&str], min: usize, local: &mut Seen, earlier: &Seen) {
        self.scanned += 1;
        if group.len() < min || group.iter().any(|s| boundary(s) != Boundary::Closed) {
            return;
        }
        self.passed += 1;
        let key = group
            .iter()
            .map(|s| {
                s.split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ")
                    .to_lowercase()
            })
            .collect::<Vec<_>>()
            .join("\n");
        let repeated = earlier.contains(&key);
        if !local.insert(key) {
            self.local_repeats += 1;
            return;
        }
        if repeated {
            self.earlier += 1;
            return;
        }
        self.new_groups += 1;
        for line in group {
            self.new_lines += 1;
            let words: Vec<_> = line.split_whitespace().collect();
            self.lengths[match words.len() {
                0..=3 => 0,
                4..=12 => 1,
                13..=29 => 2,
                _ => 3,
            }] += 1;
            // Stress test only. A clipped prefix may itself be a complete thought.
            if words.len() >= 12 {
                let prefix = words[..words.len() / 2].join(" ");
                if prefix.ends_with(char::is_alphabetic) {
                    self.clips += 1;
                    self.closed_clips += usize::from(boundary(&(prefix + ".")) == Boundary::Closed);
                }
            }
        }
    }
}

fn main() -> std::io::Result<()> {
    let mut seen = Seen::new();
    let mut book = false;
    for path in env::args().skip(1) {
        if path == "--books" {
            book = true;
            continue;
        }
        let text = fs::read_to_string(&path)?;
        let mut local = Seen::new();
        let mut report = Report::default();
        if book {
            for passage in passages(&text) {
                report.check(&[&passage], 1, &mut local, &seen);
            }
        } else {
            for g in groups(&text) {
                report.check(&g, 2, &mut local, &seen);
            }
        }
        assert_eq!(
            report.passed,
            report.local_repeats + report.earlier + report.new_groups
        );
        assert_eq!(report.new_lines, report.lengths.iter().sum::<usize>());
        seen.extend(local);
        println!("{path} {report:?}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn boundaries_duplicates_and_scope() {
        let earlier = Seen::from(["one.\ntwo.".into()]);
        for separator in ["\n\n", "\r\n \r\n", "\n\t\n"] {
            let text = [
                "One.\nTwo.",
                "One.\nTWO.",
                "Two.\nOne.",
                "Three.\nA broken",
                "One.",
                "Many   words.\nAll here!",
                "Many words.\nAll here!",
            ]
            .join(separator);
            let mut report = Report::default();
            let mut local = Seen::new();
            for g in groups(&text) {
                report.check(&g, 2, &mut local, &earlier);
            }
            assert_eq!(
                report,
                Report {
                    scanned: 7,
                    passed: 5,
                    local_repeats: 2,
                    earlier: 1,
                    new_groups: 2,
                    new_lines: 4,
                    lengths: [4, 0, 0, 0],
                    ..Report::default()
                }
            );
        }
    }
}
