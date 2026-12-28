// CLAUDE 28-12-26 :: "where did my disk go?" Totals each thing directly inside the
// folder, then lists the biggest single files anywhere under it.
use crate::walk::{self, human};
use std::collections::HashMap;
use std::ffi::OsString;
use std::path::Path;

pub fn run(folder: &Path) -> std::io::Result<()> {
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
    let mut top: Vec<_> = top.into_iter().collect();
    top.sort_by_key(|t| std::cmp::Reverse(t.1));
    files.sort_by_key(|f| std::cmp::Reverse(f.size));

    println!("{}: {} in {} files", folder.display(), human(files.iter().map(|f| f.size).sum()), files.len());
    println!("\nBiggest things inside:");
    for (name, size) in top.iter().take(12) {
        println!("  {:>10}  {}", human(*size), name.to_string_lossy());
    }
    println!("\nBiggest files:");
    for f in files.iter().take(10) {
        println!("  {:>10}  {}", human(f.size), f.path.strip_prefix(folder).unwrap_or(&f.path).display());
    }
    if cloud > 0 {
        println!("\n{} more is in the cloud only and not counted.", human(cloud));
    }
    if skipped > 0 {
        println!("{skipped} items could not be read.");
    }
    Ok(())
}
