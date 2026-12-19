//! Local, opt-in TPS control. The observer never writes this path.
use std::{
    fs::{self, File},
    io::Read,
    os::unix::fs::{MetadataExt, PermissionsExt},
    path::Path,
};

pub const MAX: u32 = 30;
pub const MIN: u32 = 5;

pub fn canonical(path: &Path) -> bool {
    // Reject ambiguous spelling, dot/dot-dot, relative paths and directory inputs.
    let raw = path.as_os_str().as_encoded_bytes();
    raw.first() == Some(&b'/')
        && raw[1..].split(|&b| b == b'/').all(|s| {
            !s.is_empty() && s != b"." && s != b".." && !s.contains(&0)
        })
}

fn protected(m: &fs::Metadata) -> bool {
    m.uid() == 0 && m.permissions().mode() & 0o022 == 0
}

pub fn read(path: &Path) -> Result<u32, &'static str> {
    if !canonical(path) {
        return Err("bad_path");
    }
    // Each parent is root-owned and not writable by the service or public.
    // Without a writable ancestor an unprivileged actor cannot redirect either
    // open or traversal between these checks. Symlinks fail symlink_metadata.
    for parent in path.ancestors().skip(1).collect::<Vec<_>>().into_iter().rev() {
        let m = fs::symlink_metadata(parent).map_err(|_| "unavailable")?;
        if !m.is_dir() || !protected(&m) {
            return Err("unsafe_parent");
        }
    }
    let prior = fs::symlink_metadata(path).map_err(|_| "unavailable")?;
    if !prior.is_file() || !protected(&prior) || prior.nlink() != 1 {
        return Err("unsafe_file");
    }
    if !(2..=3).contains(&prior.len()) {
        return Err("invalid_value");
    }
    let f = File::open(path).map_err(|_| "unavailable")?;
    let m = f.metadata().map_err(|_| "unavailable")?;
    if m.dev() != prior.dev() || m.ino() != prior.ino() || !m.is_file()
        || !protected(&m) || m.nlink() != 1 {
        return Err("changed_during_read");
    }
    let mut bytes = Vec::with_capacity(4);
    f.take(4).read_to_end(&mut bytes).map_err(|_| "unavailable")?;
    let after = fs::symlink_metadata(path).map_err(|_| "unavailable")?;
    if !after.is_file() || !protected(&after) || after.nlink() != 1
        || (m.dev(),m.ino(),m.len(),m.mtime(),m.mtime_nsec(),m.ctime(),m.ctime_nsec())
            != (after.dev(),after.ino(),after.len(),after.mtime(),after.mtime_nsec(),after.ctime(),after.ctime_nsec())
        || bytes.len() as u64 != m.len() {
        return Err("changed_during_read");
    }
    parse(&bytes).ok_or("invalid_value")
}

fn parse(bytes: &[u8]) -> Option<u32> {
    let n = match bytes {
        [a, b'\n'] if a.is_ascii_digit() => (a-b'0') as u32,
        [a, b, b'\n'] if (b'1'..=b'9').contains(a) && b.is_ascii_digit()
            => (a-b'0') as u32*10+(b-b'0') as u32,
        _ => return None,
    };
    (MIN..=MAX).contains(&n).then_some(n)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_ascii_and_complete_newline_only() {
        for n in MIN..=MAX {
            assert_eq!(parse(format!("{n}\n").as_bytes()), Some(n));
        }
        for b in ["", "1\n", "4\n", "31\n", "5", "05\n", "020\n", "+5\n", "5 \n", "5\n\n", "5\r\n", "٣٠\n", "999\n"] {
            assert_eq!(parse(b.as_bytes()), None, "{b:?}");
        }
    }
    #[test]
    fn unambiguous_absolute_paths_only() {
        assert!(canonical(Path::new("/run/dot-test/tps")));
        for p in ["", "rate", "/", "/run//tps", "//tps", "/run/../tps", "/./tps", "/run/tps/"] {
            assert!(!canonical(Path::new(p)), "{p}");
        }
    }
}
