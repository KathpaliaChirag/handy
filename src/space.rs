// CLAUDE 28-12-26 :: "where did my disk go?" Totals each thing directly inside the
// folder, then lists the biggest single files anywhere under it.
use crate::walk::{self, human};
use std::collections::HashMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

pub struct Report {
    pub total: u64,
    pub count: usize,
    /// Things directly inside the folder, biggest first.
    pub top: Vec<(String, u64)>,
    /// Biggest single files, as paths relative to the folder.
    pub files: Vec<(PathBuf, u64)>,
    pub cloud: u64,
    pub skipped: usize,
}

pub fn measure(folder: &Path) -> Report {
    let (mut files, skipped) = walk::files(folder);
    // Cloud-only files take no room on this disk.
    let cloud: u64 = files.iter().filter(|f| f.cloud_only).map(|f| f.size).sum();
    files.retain(|f| !f.cloud_only);

    let mut top: HashMap<OsString, u64> = HashMap::new();
    for f in &files {
        if let Some(first) = f.path.strip_prefix(folder).ok().and_then(|p| p.iter().next()) {
            *top.entry(first.to_os_string()).or_default() += f.size;
        }
    }
    let mut top: Vec<(String, u64)> = top.into_iter().map(|(n, s)| (n.to_string_lossy().into_owned(), s)).collect();
    top.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    top.truncate(12);
    files.sort_by_key(|f| std::cmp::Reverse(f.size));

    Report {
        total: files.iter().map(|f| f.size).sum(),
        count: files.len(),
        top,
        files: files.iter().take(10).map(|f| (f.path.strip_prefix(folder).unwrap_or(&f.path).to_path_buf(), f.size)).collect(),
        cloud,
        skipped,
    }
}

pub fn run(folder: &Path) -> std::io::Result<()> {
    let r = measure(folder);
    println!("{}: {} in {} files", folder.display(), human(r.total), r.count);
    println!("\nBiggest things inside:");
    for (name, size) in &r.top {
        println!("  {:>10}  {name}", human(*size));
    }
    println!("\nBiggest files:");
    for (path, size) in &r.files {
        println!("  {:>10}  {}", human(*size), path.display());
    }
    if r.cloud > 0 {
        println!("\n{} more is in the cloud only and not counted.", human(r.cloud));
    }
    if r.skipped > 0 {
        println!("{} items could not be read.", r.skipped);
    }
    Ok(())
}
