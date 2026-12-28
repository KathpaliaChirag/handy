// CLAUDE 28-12-26 :: the one place that reads folder trees.
use std::fs;
use std::path::{Path, PathBuf};

pub struct Found {
    pub path: PathBuf,
    pub size: u64,
    /// A OneDrive file that is not on this PC. Opening it would download it.
    pub cloud_only: bool,
}

#[cfg(windows)]
fn cloud_only(m: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    // OFFLINE | RECALL_ON_DATA_ACCESS
    m.file_attributes() & (0x1000 | 0x0040_0000) != 0
}

#[cfg(not(windows))]
fn cloud_only(_: &fs::Metadata) -> bool {
    false
}

// CLAUDE 28-12-26 :: links and junctions are never followed, otherwise a folder
// can be counted twice or loop forever. Unreadable folders are counted, not fatal.
// A list of folders still to visit replaces recursion, so depth cannot overflow.
pub fn files(root: &Path) -> (Vec<Found>, usize) {
    let (mut out, mut skipped) = (vec![], 0);
    let mut todo = vec![root.to_path_buf()];
    while let Some(dir) = todo.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            skipped += 1;
            continue;
        };
        for entry in entries.flatten() {
            let (Ok(kind), Ok(meta)) = (entry.file_type(), entry.metadata()) else {
                skipped += 1;
                continue;
            };
            if kind.is_symlink() {
                continue;
            }
            if kind.is_dir() {
                todo.push(entry.path());
            } else {
                out.push(Found { path: entry.path(), size: meta.len(), cloud_only: cloud_only(&meta) });
            }
        }
    }
    (out, skipped)
}

pub fn human(bytes: u64) -> String {
    let units = ["B", "KB", "MB", "GB", "TB"];
    let (mut n, mut u) = (bytes as f64, 0);
    while n >= 1024.0 && u < units.len() - 1 {
        n /= 1024.0;
        u += 1;
    }
    if u == 0 { format!("{bytes} B") } else { format!("{n:.1} {}", units[u]) }
}

#[cfg(test)]
mod tests {
    #[test]
    fn sizes_read_well() {
        assert_eq!(super::human(12), "12 B");
        assert_eq!(super::human(1536), "1.5 KB");
        assert_eq!(super::human(3 << 30), "3.0 GB");
    }
}
