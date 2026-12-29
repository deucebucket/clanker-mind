//! Optional attention beside the independent eight-byte search cursor.
//! Partial writes, a new bank or an intervening conversation lose the
//! thread, never the position. Offline time does not advance the nap clock.
use super::{hold, Shared};
use clanker_memory::{IdleCycle, MemoryStore};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;
use std::time::{Duration, Instant};

pub(super) fn bank(path: &Path) -> Option<u64> {
    Some(check(&[
        trailer(path)?,
        trailer(&path.with_extension("fresh"))?,
    ]))
}

fn trailer(path: &Path) -> Option<u64> {
    let mut file = File::open(path).ok()?;
    file.seek(SeekFrom::End(-8)).ok()?;
    let mut sum = [0; 8];
    file.read_exact(&mut sum).ok()?;
    Some(u64::from_le_bytes(sum))
}

fn check(data: &[u64]) -> u64 {
    data.iter().fold(0xCBF2_9CE4_8422_2325, |a, n| {
        (a ^ n).wrapping_mul(0x0000_0100_0000_01B3)
    })
}

pub(super) fn load(
    path: &Path,
    bank: Option<u64>,
    tick: u64,
    store: &MemoryStore,
    now: u64,
) -> Option<(IdleCycle, Duration)> {
    if tick == 0 {
        return None;
    }
    let mut buf = Vec::new();
    File::open(path)
        .ok()?
        .take(513)
        .read_to_end(&mut buf)
        .ok()?;
    let (chunks, extra) = buf.as_chunks::<8>();
    if !extra.is_empty() {
        return None;
    }
    let values: Vec<_> = chunks.iter().map(|b| u64::from_le_bytes(*b)).collect();
    let (sum, data) = values.split_last()?;
    let &[1, identity, position, quiet, ref cues @ ..] = data else {
        return None;
    };
    if check(data) != *sum
        || identity != bank?
        || position != tick
        || Duration::from_millis(quiet) >= IdleCycle::PERIOD
    {
        return None;
    }
    Some((
        IdleCycle::resume_attention(store, cues, now)?,
        Duration::from_millis(quiet),
    ))
}

pub(super) fn save(
    shared: &Shared,
    epoch: Instant,
    bank: u64,
    tick: u64,
    quiet: Duration,
    cues: Vec<u64>,
) -> io::Result<()> {
    let path = shared.journal.with_extension("attention");
    let tmp = write_checkpoint(&path, bank, tick, quiet, cues)?;
    publish(&shared.last_turn, epoch, &tmp, &path)
}

pub(super) fn write_checkpoint(
    path: &Path,
    bank: u64,
    tick: u64,
    quiet: Duration,
    cues: Vec<u64>,
) -> io::Result<std::path::PathBuf> {
    let tmp = path.with_extension("attention.tmp");
    let mut data = vec![
        1,
        bank,
        tick,
        (quiet.as_millis() % IdleCycle::PERIOD.as_millis()) as u64,
    ];
    data.extend(cues);
    data.push(check(&data));
    let mut out = OpenOptions::new()
        .create(true)
        .truncate(true)
        .write(true)
        .mode(0o600)
        .open(&tmp)?;
    out.write_all(
        &data
            .iter()
            .flat_map(|n| n.to_le_bytes())
            .collect::<Vec<_>>(),
    )?;
    drop(out);
    Ok(tmp)
}

fn publish(
    last_turn: &std::sync::Mutex<Instant>,
    epoch: Instant,
    tmp: &Path,
    path: &Path,
) -> io::Result<()> {
    // Serialize only publication with wake. A delayed write cannot bring
    // the old conversation's attention back after a turn.
    let guard = hold(last_turn);
    if *guard == epoch {
        fs::rename(tmp, path)
    } else {
        fs::remove_file(tmp)
    }
}

pub(super) fn clear(shared: &Shared) {
    if let Err(e) = fs::remove_file(shared.journal.with_extension("attention")) {
        if e.kind() != io::ErrorKind::NotFound {
            eprintln!("cannot clear idle attention: {e}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejected_checkpoints_and_wake_before_publication() {
        let dir = std::env::temp_dir().join(format!("idle-handoff-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("test.attention");
        let tmp = dir.join("test.attention.tmp");
        let store = MemoryStore::open(dir.join("empty.words")).unwrap();
        let words = dir.join("identity.words");
        let fresh = words.with_extension("fresh");
        fs::write(&words, 41u64.to_le_bytes()).unwrap();
        assert!(bank(&words).is_none());
        fs::write(&fresh, 42u64.to_le_bytes()).unwrap();
        let original = bank(&words).unwrap();
        fs::write(&fresh, 43u64.to_le_bytes()).unwrap();
        assert_ne!(bank(&words), Some(original));
        fs::write(&fresh, 42u64.to_le_bytes()).unwrap();
        fs::write(&words, 44u64.to_le_bytes()).unwrap();
        assert_ne!(bank(&words), Some(original));
        fs::remove_file(words).unwrap();
        fs::remove_file(fresh).unwrap();
        let epoch = Instant::now();
        let last = std::sync::Mutex::new(epoch);
        let mut data = vec![1, 777, 93, 61_200];
        data.extend(IdleCycle::default().attention(&store).unwrap());
        data.push(check(&data));
        let bytes: Vec<_> = data.iter().flat_map(|v| v.to_le_bytes()).collect();
        fs::write(&tmp, &bytes).unwrap();
        publish(&last, epoch, &tmp, &path).unwrap();
        let read = |bank, tick| load(&path, bank, tick, &store, 120_000);
        assert!(IdleCycle::dreaming(read(Some(777), 93).unwrap().1));
        for b in [None, Some(776), Some(778)] {
            assert!(read(b, 93).is_none());
        }
        for t in [0, 92, 94] {
            assert!(read(Some(777), t).is_none());
        }
        for n in 0..bytes.len() {
            fs::write(&path, &bytes[..n]).unwrap();
            assert!(read(Some(777), 93).is_none());
            let mut bad = bytes.clone();
            bad[n] ^= 1;
            fs::write(&path, bad).unwrap();
            assert!(read(Some(777), 93).is_none());
        }
        fs::write(&path, vec![1; 1024]).unwrap();
        assert!(read(Some(777), 93).is_none());
        fs::remove_file(&path).unwrap();
        fs::write(&tmp, &bytes).unwrap();
        *hold(&last) = epoch + Duration::from_millis(1);
        publish(&last, epoch, &tmp, &path).unwrap();
        assert!(!path.exists() && !tmp.exists());
        fs::remove_dir(dir).unwrap();
    }
}
