# dstat-lines

Compare two text files and report line-level additions and removals.

## Quick start

```sh
cargo run -- fixtures/before.txt fixtures/after.txt
```

Example output:

```text
before.txt -> after.txt
  added:     4
  removed:   2
  unchanged: 11
```

The command exits 0 after printing the counts. It exits 1 when a file cannot be read or when the arguments are wrong.

## What it counts

The tool compares files by line. A line that appears only in the second file is counted as added; a line that appears only in the first file is counted as removed. The unchanged count is the size of the longest common subsequence of lines.

This means repeated lines are handled positionally rather than by a simple set comparison. For example:

```text
before: alpha beta alpha
after:  alpha alpha gamma
```

The result is 1 added, 1 removed, and 2 unchanged.

## Input rules

- Files are read as UTF-8 text.
- Empty files are valid and produce zero counts.
- A trailing newline does not create an extra line.
- Windows and Unix line endings are both accepted.
- Only two path arguments are accepted; `-h` prints usage.

## How it works

The comparison uses a dynamic-programming longest-common-subsequence pass over the line arrays. Memory use is reduced to two rows, so large-ish files are still practical. Added and removed counts are derived from the LCS length:

```text
added   = right.len() - lcs
removed = left.len()  - lcs
```

The formatter keeps output stable for scripts and tests.

## Development

```sh
cargo test
cargo fmt --check
cargo clippy -- -D warnings
```

The crate has no third-party dependencies. `src/lib.rs` contains the comparison logic, `src/report.rs` formats the summary, and `src/main.rs` handles argument parsing.

## Limits and license

The diff is line-based only: it does not show inline character changes or generate patch files. Very large inputs use O(min(n, m)) memory but still require O(n * m) time.

Released under the MIT license. See `LICENSE`.
