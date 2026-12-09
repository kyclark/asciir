# asciir

Rust CLI that prints the ASCII table, or converts between characters and
codepoints. The logic is in `src/lib.rs`; `src/main.rs` only parses the
arguments and calls `run()`. Only `Args` and `run` are public: the crate
also publishes a library, and anything `pub` becomes API others can
depend on.

## Behavior

- A value that is a single character, including a digit, is a
  character: `asciir 5` prints `5 = 53`. A value of two or more digits
  is a codepoint from 0 to 127, so codepoints below 10 need a leading
  zero (`05`). The user chose these rules; keep them.
- Codepoints with no visible form (0-32, 127) are shown by their
  standard names (`NAMES` and `name()`), in both directions and in the
  table.
- A bad value is reported on STDERR, the rest are still converted, and
  the exit status is 1. A broken pipe ends quietly with success.
- The table shows codepoints 33-127 in five columns.

## Development

- `cargo test` runs the unit tests in `src/lib.rs` and the CLI tests in
  `tests/cli.rs`. `tests/expected/table.txt` is the table output.
- `.gitattributes` keeps `tests/expected` byte for byte; without it, git
  on Windows converts it to `\r\n` and the tests fail.
- CI (`.github/workflows/ci.yml`) runs `cargo fmt --check`, then tests,
  clippy (`-D warnings`), and `cargo install --locked` on Linux, macOS,
  and Windows. Run `cargo fmt` (80 columns, `rustfmt.toml`) and
  `cargo clippy --all-targets -- -D warnings` before committing.
- `Cargo.lock` is committed; use `--locked` so it is what gets tested.
- The README's examples are real output; rerun them after changing
  output.

## Releases

Read `RELEASING.md` before changing the version, tags, or
`.github/workflows/`. Pushing a `vX.Y.Z` tag runs `release.yml`, which
publishes to crates.io and creates the GitHub release with binaries;
commits to `main` publish nothing. A release needs a matching
`CHANGELOG.md` entry, or the workflow stops. Do not push tags or run
`cargo publish` without the user's explicit go-ahead: crates.io never
allows a version to be re-uploaded.
