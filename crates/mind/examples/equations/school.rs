//! Review a pair of complete demonstrations differing by one insertion.
//! The label records whether it preserved the roles. Never store either line.
use super::*;
use std::fs::OpenOptions;
use std::path::{Path, PathBuf};

pub(super) fn options() -> io::Result<(Lexicon, Option<PathBuf>)> {
    let mut args = std::env::args().skip(2);
    let mut lex = Lexicon::default();
    let mut save = None;
    while let Some(option) = args.next() {
        let path = PathBuf::from(args.next().ok_or(io::ErrorKind::InvalidInput)?);
        match option.as_str() {
            "--load" => lex = Lexicon::load(&std::fs::read_to_string(path)?)?,
            "--save" => save = Some(path),
            _ => return Err(io::ErrorKind::InvalidInput.into()),
        }
    }
    Ok((lex, save))
}
impl Lexicon {
    pub(super) fn contrast(
        &mut self,
        store: &MemoryStore,
        base: &str,
        extended: &str,
        preserved: bool,
    ) {
        if [base, extended].iter().any(|s| {
            boundary(s) != Boundary::Closed
                || !s.ends_with('.')
                || s[..s.len() - 1]
                    .chars()
                    .any(|c| !c.is_alphanumeric() && !c.is_whitespace())
        }) {
            return;
        }
        let parsed = store.parse(base);
        let longer = store.parse(extended);
        let original = analyze(self, base, &parsed);
        let [(actor, verb, object, _)] = original.frames.as_slice() else {
            return;
        };
        if parsed.question
            || longer.question
            || original.alternatives != 1
            || longer.words.len() != parsed.words.len() + 1
        {
            return;
        }
        let possible = [Some(*actor), Some(*verb), *object];
        let mut matches = possible.into_iter().flatten().filter(|pos| {
            parsed.words.iter().map(|t| &t.word).eq(longer
                .words
                .iter()
                .enumerate()
                .filter(|(i, _)| i != pos)
                .map(|(_, t)| &t.word))
        });
        let Some(at) = matches.next() else { return };
        if matches.next().is_some() {
            return;
        }
        let extra = &longer.words[at];
        if !matches!(extra.part, Part::Thing | Part::Describer | Part::Action) {
            return;
        }
        let map = if at == *verb {
            &mut self.1
        } else {
            &mut self.2
        };
        let counts = map.entry(extra.word.clone()).or_default();
        let i = usize::from(!preserved);
        counts[i] = counts[i].saturating_add(1);
    }
    pub(super) fn save(&self, path: &Path) -> io::Result<()> {
        let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
        writeln!(file, "CLANKER-ROLES-1")?;
        for (key, map) in [("V", &self.0), ("M", &self.1), ("N", &self.2)] {
            for (word, [a, b]) in map {
                writeln!(file, "{key}\t{word}\t{a}\t{b}")?;
            }
        }
        file.sync_all()
    }
    fn load(text: &str) -> io::Result<Self> {
        let bad = io::ErrorKind::InvalidData;
        let mut rows = text.lines();
        if rows.next() != Some("CLANKER-ROLES-1") || !text.ends_with('\n') {
            return Err(bad.into());
        }
        let mut lex = Lexicon::default();
        for row in rows {
            let fields: Vec<_> = row.split('\t').collect();
            let [kind, word, a, b] = fields.as_slice() else {
                return Err(bad.into());
            };
            if word.is_empty() || !word.chars().all(|c| c.is_alphanumeric() || c == '\'') {
                return Err(bad.into());
            }
            let counts = [
                a.parse::<usize>().map_err(|_| bad)?,
                b.parse::<usize>().map_err(|_| bad)?,
            ];
            let map = match *kind {
                "V" => &mut lex.0,
                "M" => &mut lex.1,
                "N" => &mut lex.2,
                _ => return Err(bad.into()),
            };
            if counts[0].checked_add(counts[1]).is_none_or(|n| n == 0)
                || map.insert(word.to_string(), counts).is_some()
            {
                return Err(bad.into());
            }
        }
        Ok(lex)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reject_truncated_duplicate_or_multiword_rows() {
        for row in [
            "V\tred bird\t1\t1\n",
            "M\tfast\t1\t0",
            "V\twrite\t0\t0\n",
            "M\tonce\t2\t1\nM\tonce\t3\t1\n",
        ] {
            assert!(Lexicon::load(&format!("CLANKER-ROLES-1\n{row}")).is_err());
        }
    }
}
