# civil-date

Total civil-calendar math: Howard Hinnant's `days_from_civil`/`civil_from_days` as `const fns` over `i64`. The 2026-12-04 algorithm survey found this pair hand-rolled 3x across the estate (formula-lang `date.rs:28`, skygauge `sg-ingest/date.rs:5`, chisel-doc `formcalc.rs:1835`); this crate is the one implementation every repo can adopt. `no_std`, core-only (pure integer arithmetic — no alloc needed), zero runtime dependencies, every function `const`.

## Rigor contract

- **Total on the documented domain**: `days_from_civil` is overflow-free for every `y` in `[MIN_YEAR, MAX_YEAR]` (±25,252,734,927,762,399 — derived exactly from `i64`; the binding intermediate is `era * 146_097 + doe`, which Rust evaluates before the epoch shift) and any `u32` month/day. `civil_from_days` is exact and total on `[MIN_DAYS, MAX_DAYS]`. Outside those windows: overflow — panic in debug, wrap in release; the constants make the boundary precise rather than folklore.
- **Wrap, not refuse**: month/day outside `1..=12` / `1..=days_in_month` wrap per Hinnant's original formula — deterministic, panic-free, and `civil_from_days` normalizes the result to an existing civil date (`(2024, 2, 30)` → `(2024, 3, 1)`; normalization is a fixed point). Nothing returns `Option`; the infallible signature is deliberate.
- **Round-trip guarantee**: `civil_from_days(days_from_civil(ymd)) == ymd` for every *valid* civil date, and `days_from_civil` is strictly increasing in `(y, m, d)` lexicographic order.
- **Zero deps**: `no_std` + core, no alloc, no unsafe, tier-A lints (pedantic clippy `-D warnings`, `unsafe_code`/`missing_docs` denied, panics denied).
- **Verified**: proptest laws with two differential oracles — chrono (dev-dependency only) and the crate's own naive forever-reference `src/oracle.rs` — plus exhaustive sweeps (every day of years 1..=9999 against chrono, every day of ±4000 against the oracle, ~6.6M day-verifications) and kani harnesses verifying round-trip, totality, inverse exactness, monotonicity, and calendar consistency over symbolic `i64` domains (`crates/civil-date/REQUIREMENTS.md` records verdicts).
- **Compat**: `tests/edges.rs` pins the exact semantics of all three replaced originals, so migration is behavior-compatible.

## API (v0.2.0)

| Item | Law |
|---|---|
| `days_from_civil(y: i64, m: u32, d: u32) -> i64` | days since 1970-01-01; total on `[MIN_YEAR, MAX_YEAR]`, any `m`/`d` (wrap) |
| `civil_from_days(z: i64) -> (i64, u32, u32)` | exact inverse on `[MIN_DAYS, MAX_DAYS]`; always an existing date |
| `is_leap(y: i64) -> bool` | proleptic Gregorian, total over all `i64` |
| `days_in_month(y: i64, m: u32) -> Option<u32>` | `None` outside `1..=12`; February honors the 400-year rule |
| `CivilDate` | validated date (`new` returns `None` when it does not exist); `to_days`/`from_days` delegate to the pair above |
| `TryFrom<(i64, i64, i64)> for CivilDate` | the tuple shape parsers/DBs carry; `Err(InvalidDate)` exactly when it is not an existing date |
| `From<CivilDate> for (i64, i64, i64)` | the inverse tuple, month/day widened |
| `MIN_YEAR`, `MAX_YEAR`, `MIN_DAYS`, `MAX_DAYS` | the exact documented windows (derived, not guessed) |

```rust
use civil_date::CivilDate;

// A parser or database hands out three i64s; convert once at the boundary.
let date = CivilDate::try_from((2026_i64, 12_i64, 9_i64)).expect("existing date");
let z = date.to_days();
let (y, m, d): (i64, i64, i64) = CivilDate::from_days(z).into();
assert_eq!((y, m, d), (2026, 12, 9));
```

## Epoch offsets (stay in the consumers — do NOT bake into the API)

The crate speaks days since the **UTC epoch** (`1970-01-01 = 0`). The estate's three serial flavors are one addition at the call site:

| Flavor | Offset | Example | Used by |
|---|---|---|---|
| UTC | `+0` | `days_from_civil(1970, 1, 1) == 0` | skygauge `sg-ingest` |
| Excel-1900 (Lotus bug: phantom 1900-02-29 = serial 60) | `+25_569` | `days_from_civil(1970, 1, 1) + 25_569 == 25_569` | formula-lang `date.rs` (phantom-day shift handled around the core: serials < 61 are one behind) |
| FormCalc-1900 (1900-01-01 = day 1, no phantom day) | `+25_568` | `days_from_civil(1900, 1, 1) + 25_568 == 1` | chisel-doc `formcalc.rs` |

(Note: `days_from_civil(1900, 1, 1) == -25_567` — the FormCalc offset is `+25_568` to make that *day 1*, not `+25_567`, which would make it day 0.)

```rust
use civil_date::{civil_from_days, days_from_civil};

// Excel serial → date: subtract the offset, then invert; the Lotus
// phantom day (serial 60) and the pre-March-1900 seam stay in consumer
// code, which wraps this core.
let (y, m, d) = civil_from_days(serial - 25_569);

// FormCalc day number → date.
let (y, m, d) = civil_from_days(day_number - 25_568);
```

## Gates

`make ci` = fmt-check, clippy `-D warnings` (all features, all targets), build, nextest. CI runs the pinned estate rust-kit workflow (tier a: coverage >= 90%, miri, iai counters, machete) with its `kani` input enabled (0.67.0, the version the REQUIREMENTS.md verdicts were recorded with).

Status: v0.2.0 (2026-12-09, additive i64-friendly `CivilDate` surface). License: Apache-2.0.
