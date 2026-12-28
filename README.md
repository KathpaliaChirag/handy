# handy

Small command-line tools for everyday PC annoyances, in one program. Rust,
standard library only. Written by Claude (Anthropic's AI) for Chirag to study.

| Problem | Command |
|---|---|
| "Where did my disk space go?" | `handy space [folder]` |
| "Do I have this file twice?" | `handy dupes [folder]` |
| "My Downloads folder is a mess" | `handy tidy [folder]`, then add `--go` |
| "I did not want that" | `handy undo` |
| "Port 3000 is already in use" | `handy port 3000` |

With no folder given, Downloads is used.

## What it will not do

- `space`, `dupes` and `port` change nothing.
- `tidy` only previews until you add `--go`. It moves loose files only, never
  overwrites, and records each move first so `undo` can reverse it.
- It refuses to tidy a folder that looks like a code project.
- `dupes` skips `.git`, `.venv`, `venv`, `node_modules` and `target`, where
  copies are normal and deleting one can break things.
- Links and junctions are not followed. OneDrive files that are only in the
  cloud are not opened, so nothing gets downloaded behind your back.

`undo` covers the most recent tidy. `port` uses `netstat` and `tasklist`, so it
is for Windows.

## Build

```
cargo build --release
target\release\handy.exe
```

## Reading order

`main.rs`, `walk.rs`, `space.rs`, `dupes.rs`, `tidy.rs`, `port.rs`.
