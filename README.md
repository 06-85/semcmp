# semcmp

Compare two semantic versions and print the greater one. Rust std only, no
dependencies, one binary.

## Quick start

```
$ cargo run --quiet -- 1.2.3 1.10.0
1.10.0
$ cargo run --quiet -- 2.0.0-rc.1 2.0.0
2.0.0
$ cargo run --quiet -- 1.0.0+build.5 1.0.0
equal
```

Build a release binary when you want the raw speed:

```
git clone https://github.com/06-85/semcmp
cd semcmp
cargo build --release
./target/release/semcmp 1.2.3 1.10.0
```

## How it works

`src/lib.rs` parses each argument into `major.minor.patch`, an optional
prerelease list and optional build metadata. Comparison lives in `Ord`:
numeric fields first, then prerelease identifiers. Build metadata is parsed
and kept for printing but never affects ordering.

`src/main.rs` is a thin wrapper: it validates the two arguments, maps parse
failures to exit code 1 and prints either the winner or `equal`.

## Ordering rules

- major, minor and patch compare as numbers, left to right.
- a version without a prerelease outranks the same version with one.
- prerelease identifiers split on `.`; numeric parts compare numerically and
  rank below alphanumeric parts.
- build metadata after `+` is ignored for ordering.
- leading zeros in numeric fields or numeric identifiers are rejected.

## Exit codes

| code | meaning |
| --- | --- |
| 0 | compared, result printed |
| 1 | one or both arguments failed to parse |
| 2 | wrong argument count |

## Project layout

```
src/lib.rs        parser, Ord impl, VersionIndex cache
src/main.rs       command line entry point
tests/compare.rs  ordering and error cases
```

`VersionIndex` keeps a `HashMap<String, Version>` so repeated lookups skip
re-parsing; the CLI itself parses two strings and does not use it.

## Development and tests

```
cargo check --all-targets
cargo test
```

## Limits and license

Single-token versions only; ranges, caret and tilde operators are out of
scope. Released under the MIT license, see `LICENSE`.
