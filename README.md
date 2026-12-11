# Codeforces Topic Finder (Rust desktop app)

Open your notes (PDF / txt / md), pick a rating range, and get Codeforces problems on the same topics.

## Features
- Detects topics in your notes (EN / AZ / RU keywords) and pre-selects the top ones
- Tag checkboxes, rating range, number of problems
- Optional Codeforces handle: hides problems you already solved
- Clickable problem links, copy as Markdown, save as `.md`
- Problem list cached for 24 hours

## Download (Windows)
Get the latest installer or portable zip from the
[Releases page](https://github.com/H1ck3rL0rd/CodeforcesProblemFinder/releases/latest).

## Build from source
Install Rust from https://rustup.rs, then:

```bash
cargo run --release
```

The binary is `target/release/cf-topic-finder` (`.exe` on Windows).

On Linux you may need: `sudo apt install libgtk-3-dev libxkbcommon-dev libwayland-dev`.

## Notes
- Scanned (image-only) PDFs have no text; tick tags by hand instead.
- Add your own keywords in `src/keywords.rs`.
