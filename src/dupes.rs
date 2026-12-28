// CLAUDE 28-12-26 :: finds identical files. It only reports; deleting is left to
// you, because only you know which copy matters.
// Cheap test first: only files of equal size can be equal. Then they are
// compared byte by byte, so there are no false matches.
use crate::walk::{self, human};
use std::collections::HashMap;
use std::fs::File;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

/// Folders that tools manage themselves. Copies in there are normal, and
/// deleting one can break a program.
const MANAGED: [&str; 5] = [".git", ".venv", "venv", "node_modules", "target"];

fn managed(root: &Path, path: &Path) -> bool {
    let inside = path.strip_prefix(root).unwrap_or(path);
    inside.parent().is_some_and(|p| p.iter().any(|part| MANAGED.iter().any(|m| part == *m)))
}

/// Reads until the buffer is full or the file ends.
fn fill(f: &mut File, buf: &mut [u8]) -> io::Result<usize> {
    let mut have = 0;
    while have < buf.len() {
        match f.read(&mut buf[have..])? {
            0 => break,
            n => have += n,
        }
    }
    Ok(have)
}

fn same(a: &Path, b: &Path) -> io::Result<bool> {
    let (mut a, mut b) = (File::open(a)?, File::open(b)?);
    let (mut x, mut y) = (vec![0; 1 << 16], vec![0; 1 << 16]);
    loop {
        let (n, m) = (fill(&mut a, &mut x)?, fill(&mut b, &mut y)?);
        if x[..n] != y[..m] {
            return Ok(false);
        }
        if n == 0 {
            return Ok(true);
        }
    }
}

/// Groups of identical files, the most wasteful first.
pub fn find(folder: &Path) -> Vec<(u64, Vec<PathBuf>)> {
    let mut by_size: HashMap<u64, Vec<PathBuf>> = HashMap::new();
    for f in walk::files(folder).0 {
        if !f.cloud_only && f.size > 0 && !managed(folder, &f.path) {
            by_size.entry(f.size).or_default().push(f.path);
        }
    }
    let mut out = vec![];
    for (size, mut paths) in by_size {
        paths.sort();
        let mut groups: Vec<Vec<PathBuf>> = vec![];
        for p in paths {
            match groups.iter_mut().find(|g| same(&g[0], &p).unwrap_or(false)) {
                Some(g) => g.push(p),
                None => groups.push(vec![p]),
            }
        }
        out.extend(groups.into_iter().filter(|g| g.len() > 1).map(|g| (size, g)));
    }
    out.sort_by_key(|(size, g)| (std::cmp::Reverse(size * (g.len() as u64 - 1)), g[0].clone()));
    out
}

pub fn run(folder: &Path) -> io::Result<()> {
    let groups = find(folder);
    let wasted: u64 = groups.iter().map(|(s, g)| s * (g.len() as u64 - 1)).sum();
    println!("{} sets of identical files, {} could be freed", groups.len(), human(wasted));
    for (size, group) in groups.iter().take(20) {
        println!("\n  {} each:", human(*size));
        for p in group {
            println!("    {}", p.strip_prefix(folder).unwrap_or(p).display());
        }
    }
    if groups.len() > 20 {
        println!("\n(showing the 20 biggest sets)");
    }
    println!("\nNothing was changed.");
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn matches_contents_not_names() {
        let dir = std::env::temp_dir().join(format!("handy-dupes-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("sub")).unwrap();
        std::fs::write(dir.join("a.txt"), "same").unwrap();
        std::fs::write(dir.join("sub/b.bin"), "same").unwrap();
        std::fs::write(dir.join("c.txt"), "diff").unwrap();
        std::fs::create_dir_all(dir.join("node_modules")).unwrap();
        std::fs::write(dir.join("node_modules/d.txt"), "same").unwrap();
        let found = super::find(&dir);
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].1.len(), 2);
    }
}
