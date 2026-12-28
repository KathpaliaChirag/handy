// CLAUDE 28-12-26 :: sorts the loose files in one folder into "Pictures",
// "Documents" and so on. Rules that keep it safe:
//   - preview unless --go is given
//   - only files directly in the folder; sub-folders are left alone
//   - nothing is ever overwritten
//   - every move is written to a journal BEFORE it happens, so undo always works
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

const KINDS: [(&str, &str); 6] = [
    ("Pictures", "png jpg jpeg gif webp bmp svg heic"),
    ("Videos", "mp4 mkv mov avi webm"),
    ("Music", "mp3 wav flac m4a ogg"),
    ("Documents", "pdf doc docx xls xlsx ppt pptx txt md csv epub"),
    ("Archives", "zip 7z rar gz tar iso"),
    ("Installers", "exe msi msix appx"),
];

/// Which folder a file belongs in, or None to leave it where it is.
fn kind_of(name: &str) -> Option<&'static str> {
    if name.starts_with('.') || name.eq_ignore_ascii_case("desktop.ini") {
        return None;
    }
    let ext = name.rsplit_once('.')?.1.to_ascii_lowercase();
    KINDS.iter().find(|(_, list)| list.split(' ').any(|e| e == ext)).map(|(kind, _)| *kind)
}

/// A name in `dir` that is not taken: "a.txt", then "a (2).txt" and so on.
fn free_name(dir: &Path, name: &str) -> PathBuf {
    let (stem, ext) = name.rsplit_once('.').unwrap_or((name, ""));
    let mut path = dir.join(name);
    let mut n = 2;
    while path.exists() {
        path = dir.join(if ext.is_empty() { format!("{stem} ({n})") } else { format!("{stem} ({n}).{ext}") });
        n += 1;
    }
    path
}

fn plan(folder: &Path) -> io::Result<Vec<(PathBuf, PathBuf)>> {
    let mut moves = vec![];
    for entry in fs::read_dir(folder)?.flatten() {
        if !entry.file_type()?.is_file() {
            continue;
        }
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        if let Some(kind) = kind_of(name) {
            moves.push((entry.path(), free_name(&folder.join(kind), name)));
        }
    }
    moves.sort();
    Ok(moves)
}

fn journal() -> PathBuf {
    let base = std::env::var_os("APPDATA").or_else(|| std::env::var_os("HOME")).unwrap_or_default();
    PathBuf::from(base).join("handy").join("undo.log")
}

fn apply(moves: &[(PathBuf, PathBuf)], journal: &Path) -> io::Result<usize> {
    fs::create_dir_all(journal.parent().unwrap_or(Path::new(".")))?;
    let mut log = fs::File::create(journal)?;
    let mut done = 0;
    for (from, to) in moves {
        writeln!(log, "{}\t{}", from.display(), to.display())?;
        log.flush()?;
        fs::create_dir_all(to.parent().unwrap_or(Path::new(".")))?;
        match fs::rename(from, to) {
            Ok(()) => done += 1,
            // Usually a file that is open in another program.
            Err(e) => println!("  left {}: {e}", from.display()),
        }
    }
    Ok(done)
}

fn reverse(journal: &Path) -> io::Result<usize> {
    let text = fs::read_to_string(journal).map_err(|_| io::Error::other("nothing to undo"))?;
    let (mut done, mut stuck) = (0, 0);
    for (from, to) in text.lines().rev().filter_map(|l| l.split_once('\t')) {
        let (from, to) = (Path::new(from), Path::new(to));
        if !to.exists() {
            continue;
        }
        if from.exists() || fs::rename(to, from).is_err() {
            println!("  could not return {}", to.display());
            stuck += 1;
        } else {
            done += 1;
            // Remove the type folder only if it is now empty.
            if let Some(dir) = to.parent() {
                let _ = fs::remove_dir(dir);
            }
        }
    }
    if stuck == 0 {
        fs::remove_file(journal)?;
    }
    Ok(done)
}

/// How many files would go to each folder. Changes nothing.
pub fn preview(folder: &Path) -> io::Result<Vec<(&'static str, usize)>> {
    // Moving files around inside a code project would break it.
    if folder.join(".git").exists() || folder.join("Cargo.toml").exists() || folder.join("package.json").exists() {
        return Err(io::Error::other("this looks like a code project, not tidying it"));
    }
    let moves = plan(folder)?;
    let count = |kind: &str| moves.iter().filter(|(_, to)| to.parent().and_then(Path::file_name).is_some_and(|d| d == kind)).count();
    Ok(KINDS.iter().map(|(kind, _)| (*kind, count(kind))).filter(|(_, n)| *n > 0).collect())
}

/// Does the move and returns how many files went.
pub fn go(folder: &Path) -> io::Result<usize> {
    if preview(folder)?.is_empty() {
        return Ok(0);
    }
    // Keep the earlier journal if there is one, so it can still be undone by hand.
    if journal().exists() {
        fs::rename(journal(), journal().with_extension("previous.log"))?;
    }
    apply(&plan(folder)?, &journal())
}

pub fn restore() -> io::Result<usize> {
    reverse(&journal())
}

pub fn run(folder: &Path, really: bool) -> io::Result<()> {
    let kinds = preview(folder)?;
    if kinds.is_empty() {
        println!("Nothing to tidy.");
        return Ok(());
    }
    for (kind, n) in &kinds {
        println!("  {n:>4}  -> {kind}");
    }
    if really {
        println!("\nMoved {} files. `handy undo` puts them back.", go(folder)?);
    } else {
        println!("\nPreview only: {} files would move. Add --go to do it.", kinds.iter().map(|k| k.1).sum::<usize>());
    }
    Ok(())
}

pub fn undo() -> io::Result<()> {
    println!("Returned {} files.", restore()?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_and_undoes_without_overwriting() {
        let dir = std::env::temp_dir().join(format!("handy-tidy-{}", std::process::id()));
        fs::create_dir_all(dir.join("Pictures")).unwrap();
        fs::write(dir.join("Pictures/a.png"), "old").unwrap();
        fs::write(dir.join("a.png"), "new").unwrap();
        fs::write(dir.join("notes.unknown"), "x").unwrap();
        let log = dir.join("undo.log");
        assert_eq!(apply(&plan(&dir).unwrap(), &log).unwrap(), 1);
        assert_eq!(fs::read_to_string(dir.join("Pictures/a.png")).unwrap(), "old");
        assert_eq!(fs::read_to_string(dir.join("Pictures/a (2).png")).unwrap(), "new");
        assert_eq!(reverse(&log).unwrap(), 1);
        assert_eq!(fs::read_to_string(dir.join("a.png")).unwrap(), "new");
        assert!(dir.join("notes.unknown").exists());
        fs::remove_dir_all(&dir).unwrap();
    }
}
