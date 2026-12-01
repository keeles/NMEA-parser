# AGENTS.md

`no_std`, currently zero-dependency NMEA 0183 parser library. It is the data-ingestion layer for an ESP32-C6 cycling computer that reads NMEA from an external GPS over UART. There is no README or CI; the code and inline tests are the source of truth.

## Hard constraints

- Library code must build without `std` or `alloc`. Use `core::`, fixed arrays, and stack buffers; no `Vec`, `String`, `format!`, or `println!` in library code.
- `cargo test` builds with `std` because `src/lib.rs` uses `#![cfg_attr(not(test), no_std)]`. A `std::` import can pass tests and still break `cargo build`; always run both.
- Keep parsing integer/fixed-point only. Coordinates are degrees x 1e7, speed is mm/s, course/heading is millidegrees, time is milliseconds since UTC midnight, and dates keep the raw two-digit year.
- Never panic on untrusted input. Malformed, truncated, overlong, and non-ASCII input must return errors, and arithmetic must use checked operations.
- Keep the parser independent of ESP HAL, UART, async runtime, and UI code. The firmware layer should feed bytes in and consume parsed values.
- Do not add dependencies casually; anything added must support `no_std` and ideally no allocation.

## Commands

- `cargo build` — required check for `no_std` compatibility.
- `cargo test` — currently 9 of 82 lib tests fail intentionally, plus 1 passing integration test. The failures mark known unfinished fixes; do not weaken assertions to make them green.
- `cargo test rmc::tests::coord_known_values` — run one test by module path.
- `cargo test --test pipeline` — run only `tests/pipeline.rs`.
- `cargo fmt --check` / `cargo clippy --all-targets` — useful, but clippy already has warnings (unused imports/dead code, discarded `Result` in `sentence.rs`). Don't clean unrelated warnings.
- `cargo run --example replay` — print checksum-verified payloads from `tests/data/sample.nmea`.

## Architecture

Data flow: bytes -> `LineAssembler` (82-byte NMEA line limit, resyncs on `$` and drops overlong lines) -> `verify_checksum` (XOR, requires `$...*HH`) -> per-type `build_*_struct` parsers.

- `verify_checksum` returns the full payload between `$` and `*` (`GPGGA,123519,...`). The `build_*_struct` functions expect only the fields after the sentence ID (`123519,...` for GGA/RMC, `A,3,...` for GSA), so strip the first comma field before calling them.
- `sentence.rs::parse_sentence` is unfinished: it discards its `match` result and always returns `Sentence::Unknown`; it is not re-exported.
- `lib.rs` re-exports only `verify_checksum`, `LineAssembler`, `MAX_LINE`, `NmeaData`, `ParseError`, and `build_rmc_struct`. The GGA/GSA builders and all parsed struct fields are private; tests live inside each module to access them.
- `data.rs::NmeaData` is an unused placeholder.

## NMEA specifics

- Talker IDs vary (`GP`, `GN`, `GL`, ...). Identify the sentence type from the three characters after the talker; do not hardcode `$GP`.
- `tests/data/sample.nmea` contains GP/GN variants of RMC, GGA, and GSA, plus currently unsupported VTG, GLL, ZDA, and GSV sentences.
- Empty comma fields mean “unavailable” and are currently skipped, leaving defaults. A default of `0` is not always distinguishable from a real zero fix.
- GSA has 12 PRN fields, so its PDOP/HDOP/VDOP fields are at comma columns 14/15/16; a trailing system ID may follow.

## Known-red tests

- GGA negative altitude/geoid fail because `parse_decimal_to_int` does not accept `-`; `GGA::new` and `GGA::default` also disagree.
- GSA reads DOPs from columns 3–5, but the 12 PRN fields put them at columns 14–16, leaving DOPs at 0 and silently ignoring invalid values.
