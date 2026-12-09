# Changelog

## [0.2.0] - 2026-12-09

### Added

- Codepoints 0-32 and 127 can be converted, and characters with no
  visible form are shown by their standard names (`NUL` ... `US`, `SP`,
  `DEL`) in both directions: `asciir 32` prints `32 = SP`, and a space
  prints `SP = 32` instead of a blank.
- Prebuilt binaries for Linux, macOS (Intel and Apple Silicon), and
  Windows are attached to each GitHub release.

### Fixed

- The digits 0-9 could not be looked up: `asciir 5` was read as
  codepoint 5 and rejected. A single character, including a digit, is
  now always a character; give codepoints below 10 with a leading zero
  (`05`).
- A value that could not be converted still exited with success. The
  exit status is now 1, after the other values are converted.
- Output to a closed pipe (e.g., `asciir ... | head`) could panic. It
  now stops quietly.
- The help described the values as "Input file(s)".

### Changed

- License metadata is now `BSD-3-Clause` (unchanged license), and
  `Cargo.lock` is committed so installs use the tested dependency
  versions. `pretty_assertions` is no longer built for users.

## [0.1.0] - 2024-11-19

Initial release.
