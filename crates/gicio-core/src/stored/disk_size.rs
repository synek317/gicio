//! How much disk space a file or directory takes, links not followed.

use std::fs::Metadata;
use std::path::Path;

/// In bytes; what cannot be read counts as nothing.
pub fn disk_size(path: &Path) -> u64 {
    let Ok(meta) = std::fs::symlink_metadata(path) else { return 0 };
    let own = allocated(&meta);
    if !meta.is_dir() {
        return own;
    }
    let Ok(entries) = std::fs::read_dir(path) else { return own };
    own + entries.flatten().map(|e| disk_size(&e.path())).sum::<u64>()
}

/// Blocks actually used (sparse and compressed files take less than their length).
#[cfg(unix)]
fn allocated(meta: &Metadata) -> u64 {
    use std::os::unix::fs::MetadataExt;
    meta.blocks() * 512
}

#[cfg(not(unix))]
fn allocated(meta: &Metadata) -> u64 {
    meta.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_up_a_tree_without_following_links() {
        let base = std::env::temp_dir().join(format!("gicio-test-size-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("tree/sub")).unwrap();
        std::fs::write(base.join("tree/a"), vec![1u8; 10_000]).unwrap();
        std::fs::write(base.join("tree/sub/b"), vec![1u8; 20_000]).unwrap();
        std::fs::write(base.join("big"), vec![1u8; 1_000_000]).unwrap();
        let size = disk_size(&base.join("tree"));
        assert!(size >= 30_000, "{size}");
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(base.join("big"), base.join("tree/link")).unwrap();
            assert!(disk_size(&base.join("tree")) < 1_000_000);
        }
        assert_eq!(disk_size(&base.join("missing")), 0);
        std::fs::remove_dir_all(&base).unwrap();
    }
}
