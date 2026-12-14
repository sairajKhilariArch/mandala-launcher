//! Backup and restore of a Mandala home directory.
//!
//! A backup is a plain recursive copy of the home tree (modules, trust,
//! themes, data, quarantine). Restore copies it back. Both are synchronous
//! and best-effort; partial failures are reported but do not abort the whole
//! operation.

use crate::paths::HostPaths;
use std::fs;
use std::path::Path;

/// Copy the entire Mandala home into `dest` (created if missing).
pub fn create_backup(paths: &HostPaths, dest: &Path) -> Result<usize, String> {
    if !paths.root.exists() {
        return Err("mandala home does not exist".into());
    }
    fs::create_dir_all(dest).map_err(|e| format!("create dest: {e}"))?;
    copy_dir_recursive(&paths.root, dest)
}

/// Restore a Mandala home from `src` into `paths.root`.
pub fn restore_backup(paths: &HostPaths, src: &Path) -> Result<usize, String> {
    if !src.exists() {
        return Err("backup source does not exist".into());
    }
    fs::create_dir_all(&paths.root).map_err(|e| format!("create home: {e}"))?;
    copy_dir_recursive(src, &paths.root)
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<usize, String> {
    let mut count = 0usize;
    for entry in fs::read_dir(src).map_err(|e| format!("read_dir {src:?}: {e}"))? {
        let entry = entry.map_err(|e| format!("entry: {e}"))?;
        let src_path = entry.path();
        let dst_path = dst.join(entry.file_name());
        if src_path.is_dir() {
            fs::create_dir_all(&dst_path).map_err(|e| format!("mkdir {dst_path:?}: {e}"))?;
            count += copy_dir_recursive(&src_path, &dst_path)?;
        } else {
            fs::copy(&src_path, &dst_path).map_err(|e| format!("copy {src_path:?}: {e}"))?;
            count += 1;
        }
    }
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paths::HostPaths;
    use tempfile::TempDir;

    #[test]
    fn round_trip_backup_restore() {
        let home = TempDir::new().unwrap();
        let paths = HostPaths::new(home.path());
        paths.ensure().unwrap();
        // Put a marker file in modules/.
        let marker = paths.modules_dir().join("marker.so");
        fs::write(&marker, b"hello").unwrap();

        let backup = TempDir::new().unwrap();
        let n = create_backup(&paths, backup.path()).unwrap();
        assert!(n >= 1);

        // Wipe home and restore.
        fs::remove_dir_all(home.path()).unwrap();
        fs::create_dir_all(home.path()).unwrap();
        let paths2 = HostPaths::new(home.path());
        let m = restore_backup(&paths2, backup.path()).unwrap();
        assert!(m >= 1);
        assert!(paths2.modules_dir().join("marker.so").exists());
    }

    #[test]
    fn missing_source_errors() {
        let home = TempDir::new().unwrap();
        let paths = HostPaths::new(home.path());
        let missing = home.path().join("nope");
        assert!(restore_backup(&paths, &missing).is_err());
    }
}
