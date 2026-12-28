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
| "I prefer clicking to typing" | `handy ui` |

With no folder given, Downloads is used.

## The dashboard

`handy ui` opens a page in your browser with all of the above. The program
serves it itself, to this PC only; nothing is sent anywhere. Each run makes a
new secret key, and requests without it are refused. The page can only work on
the folder you started it with. Press **Quit** on the page when you are done.

## Talk to Claude Code about your screen

`voice/` adds a `/look` command to Claude Code. Copy its three files into
`%USERPROFILE%\.claude\skills\look\`, start Claude Code, turn on dictation with
`/voice`, then hold Space and say "look at my screen, why is this failing?".

It takes one screenshot each time you ask (it is not a live stream), sends it to
Claude as part of your conversation, and reads a short answer aloud. Close
anything private first.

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

`main.rs`, `walk.rs`, `space.rs`, `dupes.rs`, `tidy.rs`, `port.rs`, `ui.rs`, `page.html`.
