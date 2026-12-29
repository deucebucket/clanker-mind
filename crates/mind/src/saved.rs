//! What a mind keeps beside its memories: its own mood, where each person
//! it knows was left, and what it has learned about how its words land.
//!
//! ```text
//! file = "CLKMIND3" own[7] estimator[120] people:u32le (name_len:u16le name state[7] last[7])* operation_weights fnv1a64:u64le
//! ```
//!
//! Written to a temporary file and renamed into place, so a crash leaves
//! either the old file or the new one.

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Write};
use std::path::Path;

use clanker_dynamics::ContagionEstimator;
use clanker_vadugwi::Vadugwi;

const MAGIC: &[u8; 8] = b"CLKMIND3";

/// One person as the mind left them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Person {
    /// Their smoothed state.
    pub state: Vadugwi,
    /// The reading of the last thing they said.
    pub last_heard: Vadugwi,
}

#[derive(Debug, PartialEq)]
pub(crate) struct Saved {
    pub own: Vadugwi,
    pub estimator: ContagionEstimator,
    pub numbers: crate::numbers::Numbers,
    pub people: BTreeMap<String, Person>,
}

fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "mind state file is damaged")
}

pub(crate) fn save(path: &Path, saved: &Saved, durable: bool) -> io::Result<()> {
    let mut buf = Vec::from(MAGIC.as_slice());
    buf.extend_from_slice(&saved.own.to_bytes());
    buf.extend_from_slice(&saved.estimator.to_bytes());
    buf.extend_from_slice(&(saved.people.len() as u32).to_le_bytes());
    for (name, person) in &saved.people {
        let len = u16::try_from(name.len()).map_err(|_| invalid())?;
        buf.extend_from_slice(&len.to_le_bytes());
        buf.extend_from_slice(name.as_bytes());
        buf.extend_from_slice(&person.state.to_bytes());
        buf.extend_from_slice(&person.last_heard.to_bytes());
    }
    for ((role, word), weights) in &saved.numbers.0 {
        buf.push(*role);
        buf.extend_from_slice(
            &u16::try_from(word.len())
                .map_err(|_| invalid())?
                .to_le_bytes(),
        );
        buf.extend_from_slice(word.as_bytes());
        for weight in weights {
            buf.extend_from_slice(&weight.to_le_bytes());
        }
    }
    let hash = fnv1a64(&buf);
    buf.extend_from_slice(&hash.to_le_bytes());

    let tmp = path.with_extension("mind.tmp");
    // It names the people the mind knows, so only its owner may read it.
    let _ = fs::remove_file(&tmp);
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(&tmp)?;
    file.write_all(&buf)?;
    if durable {
        file.sync_all()?;
    }
    fs::rename(&tmp, path)
}

pub(crate) fn load(path: &Path) -> io::Result<Option<Saved>> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    let body_len = bytes.len().checked_sub(8).ok_or_else(invalid)?;
    let (body, hash) = bytes.split_at(body_len);
    let legacy = body.starts_with(b"CLKMIND1");
    let previous = body.starts_with(b"CLKMIND2");
    if (!legacy && !previous && !body.starts_with(MAGIC)) || fnv1a64(body).to_le_bytes() != hash {
        return Err(invalid());
    }
    let mut at = MAGIC.len();
    let mut take = |n: usize| -> io::Result<&[u8]> {
        let slice = body.get(at..at + n).ok_or_else(invalid)?;
        at += n;
        Ok(slice)
    };
    let own = Vadugwi::from_bytes(take(7)?.try_into().unwrap());
    let estimator = ContagionEstimator::from_bytes(take(120)?.try_into().unwrap());
    let count = u32::from_le_bytes(take(4)?.try_into().unwrap());
    let mut people = BTreeMap::new();
    for _ in 0..count {
        let len = usize::from(u16::from_le_bytes(take(2)?.try_into().unwrap()));
        let name = std::str::from_utf8(take(len)?)
            .map_err(|_| invalid())?
            .to_owned();
        let state = Vadugwi::from_bytes(take(7)?.try_into().unwrap());
        let last_heard = Vadugwi::from_bytes(take(7)?.try_into().unwrap());
        people.insert(name, Person { state, last_heard });
    }
    let mut numbers = crate::numbers::Numbers::default();
    if !legacy {
        let width = if previous { 6 } else { crate::numbers::WIDTH };
        let mut rest = &body[at..];
        while !rest.is_empty() {
            let role = rest[0];
            let size = u16::from_le_bytes(rest.get(1..3).ok_or_else(invalid)?.try_into().unwrap())
                as usize;
            let record = rest.get(..3 + size + width * 4).ok_or_else(invalid)?;
            let word = std::str::from_utf8(&record[3..3 + size]).map_err(|_| invalid())?;
            let mut weights = [0; crate::numbers::WIDTH];
            for (w, b) in weights
                .iter_mut()
                .zip(record[3 + size..].as_chunks::<4>().0)
            {
                *w = u32::from_le_bytes(*b);
            }
            if numbers.0.insert((role, word.to_owned()), weights).is_some() {
                return Err(invalid());
            }
            rest = &rest[record.len()..];
        }
    }
    Ok(Some(Saved {
        numbers,
        own,
        estimator,
        people,
    }))
}

fn fnv1a64(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xCBF2_9CE4_8422_2325, |h, &b| {
        (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01B3)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_operation_records_do_not_invent_direction() {
        let path = std::env::temp_dir().join(format!("clanker-state-{}.mind", std::process::id()));
        let mut bytes = Vec::from(b"CLKMIND1".as_slice());
        bytes.extend_from_slice(&Vadugwi::NEUTRAL.to_bytes());
        bytes.extend_from_slice(&ContagionEstimator::new().to_bytes());
        bytes.extend_from_slice(&0u32.to_le_bytes());
        let write = |data: &[u8]| {
            let mut file = data.to_vec();
            file.extend_from_slice(&fnv1a64(data).to_le_bytes());
            fs::write(&path, file).unwrap();
        };
        write(&bytes);
        assert!(load(&path).unwrap().unwrap().numbers.0.is_empty());
        bytes[7] = b'2';
        for word in ["zilo", "mora"] {
            bytes.push(13);
            bytes.extend_from_slice(&(word.len() as u16).to_le_bytes());
            bytes.extend_from_slice(word.as_bytes());
            for count in [0u32, 2, 0, 0, 0, 0] {
                bytes.extend_from_slice(&count.to_le_bytes());
            }
        }
        write(&bytes);
        let mut state = load(&path).unwrap().unwrap();
        for word in ["zilo", "mora"] {
            assert_eq!(
                state.numbers.0[&(13, word.into())],
                [0, 2, 0, 0, 0, 0, 0, 0]
            );
        }
        state.numbers.resolve("3 tek 21 = 7");
        save(&path, &state, false).unwrap();
        let mut current = load(&path).unwrap().unwrap();
        assert_eq!(current, state);
        let reply = current.numbers.resolve("7 tek 63").unwrap();
        assert_eq!(reply.trace, "63 ÷ 7");
        assert_eq!(reply.value.as_deref(), Some("9"));
        for magic in [b'2', b'3', b'4'] {
            bytes[7] = magic;
            write(&bytes[..bytes.len() - 1]);
            assert!(load(&path).is_err());
        }
        fs::remove_file(path).unwrap();
    }
}
