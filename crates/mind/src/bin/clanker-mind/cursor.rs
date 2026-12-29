//! The idle worker's last published search position. No words, paths,
//! outcomes or clock data. The journal is never read back into the worker.
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

pub(super) fn load(file: &Path) -> io::Result<u64> {
    match fs::read(file) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(0),
        Err(e) => Err(e),
        Ok(bytes) => {
            let data: [u8; 8] = bytes
                .try_into()
                .map_err(|_| io::Error::other("invalid idle cursor"))?;
            let tick = u64::from_le_bytes(data);
            if tick >= (1 << 53) - 1 {
                return Err(io::Error::other("idle cursor outside display range"));
            }
            Ok(tick)
        }
    }
}

pub(super) fn save(file: &Path, tick: u64) -> io::Result<()> {
    let tmp = file.with_extension("cursor.tmp");
    let mut out = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .mode(0o600)
        .open(&tmp)?;
    out.write_all(&tick.to_le_bytes())?;
    drop(out);
    fs::rename(tmp, file)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restart_resumes_positions_even_when_the_latest_write_is_interrupted() {
        let folder = std::env::temp_dir().join(format!("idle-cursor-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let path = folder.join("bank.words.cursor");
        let _ = fs::remove_file(&path);
        assert_eq!(load(&path).unwrap(), 0);
        for tick in [1, 2, 29, 30, 31, 9000, 1 << 40] {
            save(&path, tick).unwrap();
            fs::write(folder.join("bank.words.cursor.tmp"), [3, 4, 5]).unwrap();
            assert_eq!(load(&path).unwrap(), tick);
            assert_eq!(fs::metadata(&path).unwrap().len(), 8);
        }
        for bad in [vec![], vec![1; 7], vec![1; 9], vec![255; 8]] {
            fs::write(&path, bad).unwrap();
            assert!(load(&path).is_err());
        }
        fs::remove_file(&path).unwrap();
        fs::remove_file(folder.join("bank.words.cursor.tmp")).unwrap();
        fs::remove_dir(folder).unwrap();
    }
}
