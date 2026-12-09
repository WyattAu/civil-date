# Changelog

All notable changes to civil-date. Format: Keep a Changelog; versioning: semver.

## [0.2.0] - 2026-12-09

### Added

- `CivilDate` struct (`year: i64`, `month: u32`, `day: u32`) with `new` (validated: existing month/day inside the documented year window), `to_days`, `from_days`, and `year`/`month`/`day` accessors. The i64-friendly surface for callers that carry `(i64, i64, i64)` triples; it delegates to the existing free functions (one implementation).
- `TryFrom<(i64, i64, i64)> for CivilDate` (error `InvalidDate`) and `From<CivilDate> for (i64, i64, i64)`: convert once at the boundary instead of writing cast wrappers.
- Evidence: proptest laws `civil_date_struct_roundtrip` / `civil_date_tryfrom_acceptance` and kani harness P7 `tryfrom_acceptance_equivalence`.

## [0.1.0] - 2026-12-05

### Added

- `days_from_civil(y: i64, m: u32, d: u32) -> i64` and `civil_from_days(z: i64) -> (i64, u32, u32)`: Howard Hinnant's conversion pair as total `const fns`, `no_std`, core-only, zero runtime dependencies.
- `is_leap` / `days_in_month` conveniences (total; `None` outside `1..=12`).
- Documented domain constants `MIN_YEAR`/`MAX_YEAR`/`MIN_DAYS`/`MAX_DAYS` — derived exactly from `i64` (every intermediate fits; binding intermediate `era * 146_097 + doe`).
- Wrap semantics for out-of-range month/day per Hinnant's original: deterministic, panic-free, inverse normalizes to an existing date (fixed point).
- Evidence ladder: proptest laws with chrono + naive-oracle differential (`tests/props.rs`), exhaustive sweeps (years 1..=9999 vs chrono, ±4000 vs oracle), compat pins for the three replaced originals (`tests/edges.rs`), kani harnesses P1-P6 (`src/verify.rs`, verdicts in `crates/civil-date/REQUIREMENTS.md`), iai benches.
- Absorbs the 3 hand-rolled duplicates from docs/algo-survey-2026-12-04.md worklist #7 (formula-lang `date.rs:28`, skygauge `sg-ingest/date.rs:5`, chisel-doc `formcalc.rs:1835`). Epoch offsets stay local to consumers (README documents UTC / Excel-1900 +25_569 / FormCalc-1900 +25_568).
