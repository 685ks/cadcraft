//! How drawings, exports and settings reach the disk: through `craft-atomic`. It stages the bytes
//! in a uniquely named temporary file beside the destination, flushes it to stable storage,
//! renames it over the destination (retrying while a virus scanner or the indexer holds the file
//! on Windows) and removes the temporary file when anything fails. A failed save, or a power cut
//! in the middle of one, leaves the old file whole and nothing else beside it.
//!
//! The web has no file system, so this module is not built for `wasm32`.

use std::path::Path;

/// Atomically replace (or create) `path` with `bytes`.
pub(crate) fn write(path: impl AsRef<Path>, bytes: &[u8]) -> std::io::Result<()> {
    craft_atomic::atomic_write(path.as_ref(), bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fresh, empty folder for one test.
    fn folder(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("cadcraft-atomic-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn names(dir: &Path) -> Vec<String> {
        let mut v: Vec<String> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
        v.sort();
        v
    }

    #[test]
    fn replaces_and_creates_without_leftovers() {
        let dir = folder("replace");
        let path = dir.join("plan.dxf");
        write(&path, b"first").unwrap();
        write(&path, b"second, longer").unwrap();
        write(&path, b"3").unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"3");
        assert_eq!(names(&dir), ["plan.dxf"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A save that cannot replace its destination (here a folder of the same name) fails, and
    /// leaves no temporary file beside it. The old code left `plan.dxf.cadcraft-tmp` behind.
    #[test]
    fn a_failed_save_leaves_no_temporary_file() {
        let dir = folder("failed");
        let path = dir.join("plan.dxf");
        std::fs::create_dir(&path).unwrap();
        std::fs::write(path.join("inside"), b"kept").unwrap();
        assert!(write(&path, b"drawing").is_err());
        assert_eq!(names(&dir), ["plan.dxf"]);
        assert_eq!(std::fs::read(path.join("inside")).unwrap(), b"kept");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
