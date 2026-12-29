//! Durable reviewed evidence for frozen trials. No visitor or teaching values.
use super::*;

const MAGIC: &[u8] = b"CLATTR01";

#[derive(Clone, PartialEq, Eq)]
struct Vote {
    predicate: String,
    subject: String,
    attribute: String,
}

type Record = (u64, Option<Vote>);

/// Latest review per stable source. A withdrawn source keeps its revision only.
#[derive(Default)]
pub struct AttributeSchool {
    records: BTreeMap<u64, Record>,
    active: Attributes,
}

fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "invalid attribute school")
}

impl AttributeSchool {
    /// Update one source from two reviewed equivalent declarations.
    /// Stale reviews and exact replays are inert. Equal-revision conflicts fail.
    pub fn review(
        &mut self,
        source: u64,
        revision: u64,
        statement: &str,
        equivalent: &str,
    ) -> io::Result<bool> {
        let mut sample = Attributes::default();
        if !sample.contrast(source, statement, equivalent) {
            return Err(invalid());
        }
        let (predicate, mut entries) = sample.votes.pop_first().ok_or_else(invalid)?;
        let (subject, attribute) = entries.remove(&source).ok_or_else(invalid)?;
        self.apply(
            source,
            (
                revision,
                Some(Vote {
                    predicate,
                    subject,
                    attribute,
                }),
            ),
        )
    }

    /// Remove the current vote without permitting replay of its old evidence.
    pub fn withdraw(&mut self, source: u64, revision: u64) -> io::Result<bool> {
        self.apply(source, (revision, None))
    }

    /// The supported attribute, if independent subjects agree.
    pub fn resolve(&self, predicate: &str) -> Option<&str> {
        self.active.resolve(predicate)
    }

    /// Frozen conversations receive only the reviewed weights, never another chat.
    pub fn snapshot(&self) -> &Attributes {
        &self.active
    }

    fn apply(&mut self, source: u64, record: Record) -> io::Result<bool> {
        if record.0 == 0 {
            return Err(invalid());
        }
        if let Some(old) = self.records.get(&source) {
            if old.0 > record.0 || old == &record {
                return Ok(false);
            }
            if old.0 == record.0 {
                return Err(invalid());
            }
            if let Some(v) = &old.1 {
                let entries = self
                    .active
                    .votes
                    .get_mut(&v.predicate)
                    .ok_or_else(invalid)?;
                entries.remove(&source);
                if entries.is_empty() {
                    self.active.votes.remove(&v.predicate);
                }
            }
        }
        if let Some(v) = &record.1 {
            self.active
                .votes
                .entry(v.predicate.clone())
                .or_default()
                .insert(source, (v.subject.clone(), v.attribute.clone()));
        }
        self.records.insert(source, record);
        Ok(true)
    }

    fn bytes(&self) -> Vec<u8> {
        let mut out = Pack(MAGIC.to_vec());
        for (&source, (revision, vote)) in &self.records {
            for n in [source, *revision] {
                out.0.extend_from_slice(&n.to_le_bytes());
            }
            out.u32(u32::from(vote.is_some()));
            if let Some(v) = vote {
                for word in [&v.predicate, &v.subject, &v.attribute] {
                    out.text(word);
                }
            }
        }
        let hash = fnv1a64(&out.0);
        out.0.extend_from_slice(&hash.to_le_bytes());
        out.0
    }

    fn decode(bytes: &[u8]) -> Option<Self> {
        let (body, checksum) = bytes.split_at_checked(bytes.len().checked_sub(8)?)?;
        if fnv1a64(body).to_le_bytes() != checksum {
            return None;
        }
        let mut data = Unpack(body.strip_prefix(MAGIC)?);
        let number = |input: &mut Unpack<'_>| -> Option<u64> {
            Some(u64::from(input.u32()?) | (u64::from(input.u32()?) << 32))
        };
        let mut school = Self::default();
        while !data.0.is_empty() {
            let source = number(&mut data)?;
            if school
                .records
                .last_key_value()
                .is_some_and(|(&k, _)| source <= k)
            {
                return None;
            }
            let revision = number(&mut data)?;
            let vote = match data.u32()? {
                0 => None,
                1 => {
                    let mut word = || {
                        data.text()
                            .filter(|s| !s.is_empty() && s.chars().all(char::is_alphabetic))
                    };
                    Some(Vote {
                        predicate: word()?,
                        subject: word()?,
                        attribute: word()?,
                    })
                }
                _ => return None,
            };
            school.apply(source, (revision, vote)).ok()?;
        }
        Some(school)
    }

    /// Open an existing school. Never replace missing or damaged evidence with defaults.
    pub fn load(path: &Path) -> io::Result<Self> {
        Self::decode(&fs::read(path)?).ok_or_else(invalid)
    }

    /// Atomically publish only a successor to the currently stored reviews.
    /// An exclusive staging file serializes writers and protects unrelated files.
    pub fn save(&self, path: &Path) -> io::Result<()> {
        let mut name = path.file_name().ok_or_else(invalid)?.to_owned();
        name.push(".pending");
        let tmp = path.with_file_name(name);
        let mut options = fs::OpenOptions::new();
        options.create_new(true).write(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options.open(&tmp)?;
        let result = (|| {
            match Self::load(path) {
                Ok(prior) => {
                    for (source, old) in prior.records {
                        let new = self.records.get(&source).ok_or_else(invalid)?;
                        if new.0 <= old.0 && new != &old {
                            return Err(invalid());
                        }
                    }
                }
                Err(e) if e.kind() == io::ErrorKind::NotFound => (),
                Err(e) => return Err(e),
            }
            file.write_all(&self.bytes())?;
            file.sync_all()?;
            drop(file);
            fs::rename(&tmp, path)
        })();
        if result.is_err() {
            let _ = fs::remove_file(tmp);
        }
        #[cfg(unix)]
        if result.is_ok() {
            let parent = path
                .parent()
                .filter(|p| !p.as_os_str().is_empty())
                .unwrap_or(Path::new("."));
            fs::File::open(parent)?.sync_all()?;
        }
        result
    }
}
