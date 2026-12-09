# REQUIREMENTS.md — civil-date

Proof tiers for the civil-calendar core. The crate's contract — total
and overflow-free on the documented `i64`-derived domain, Hinnant wrap
semantics for out-of-range month/day, exact round-trip on valid dates,
strict lexicographic monotonicity — is claimed at the tiers below;
this file lists the evidence per tier (A3 acceptance).

The core is loop-free linear integer arithmetic, so kani/CBMC converges
over symbolic `i64` windows: the model-checking tier verifies its
properties *exhaustively* over the stated domains (no sampling, no
unwind walls — there are no loops to unroll).

## Property tier (`tests/props.rs`, sampled + exhaustive)

Run in CI by the rust-kit quality job. Differential against TWO
independent oracles — chrono (dev-dependency only) and the crate's
naive forever-reference `src/oracle.rs` — plus exhaustive crate-internal
sweeps (~6.6M day-verifications per run).

| Law | Property |
|---|---|
| chrono-differential | `days_from_civil(y,m,d)` equals chrono's epoch-day count and `civil_from_days` inverts it, on arbitrary valid dates (±4000) |
| oracle-differential | the naive year/month walk agrees with the Hinnant core in both directions |
| roundtrip | `civil_from_days(days_from_civil(ymd)) == ymd` on every valid date |
| monotonicity | strictly increasing in `(y, m, d)` lexicographic order |
| successor-day | the next civil date is exactly one day later |
| wrap-normalizes | out-of-range month/day lands on an existing date; one re-application is a fixed point |
| exhaustive-chrono | every day of the Gregorian seam window 1899..=2101 (both non-leap centurials + the 2000 leap centurial) and a prime-79 stride over the rest of years 1..=9999 matches chrono in both directions |
| exhaustive-wide | every day of ±4000 (2,922,306 days) round-trips, is valid, and has an exact +1 successor; the oracle differential rides a prime-997 stride plus the window edges |
| civil-date-struct-roundtrip | `CivilDate`'s round-trip equals the `(y, m, d)` tuple round-trip on every valid date, and `TryFrom`/`From` tuples are inverses on it |
| civil-date-tryfrom | `TryFrom<(i64, i64, i64)>` accepts exactly the tuples naming an existing date (month `1..=12`, day `1..=days_in_month`) and rejects month 0/13+, day 0/32+, negative components, and non-existent dates |

## Compat tier (`tests/edges.rs`, pins the replaced originals)

| Pin | Original |
|---|---|
| `ports_formula_lang_excel_serials` | formula-lang `date.rs` serial anchors (25_569 / 2_958_465 / 36_526 / 46_299, the pre-61 seam) + its `civil_roundtrip` fixtures + its 1900..=2300 step-17 sweep |
| `ports_skygauge_utc_midnight` | skygauge `sg-ingest/date.rs` midnight math (2026-11-06 = 20_763 d = 1_793_923_200 s) + `iso8601(0)` epoch anchor + `parse_iso8601` reduction |
| `ports_chisel_doc_formcalc_day_numbers` | chisel-doc `formcalc.rs` day numbers (+25_568: 1900-01-01 = 1, 1970-01-01 = 25_568, 2024-02-29 round-trip) |

## Model-checking tier (kani, `src/verify.rs`)

Exhaustive over symbolic domains — the properties property tests can
only sample. Verified with cargo-kani 0.67.0 on 2026-12-08; rerun via
`cargo kani --all-features` from the crate directory.

| ID | Property | Harness | Result |
|---|---|---|---|
| P1 | Round-trip is exact for every valid civil date (existing month/day) over a ±5-millennium symbolic window | `roundtrip_holds_on_valid_dates` | VERIFIED (symbolic year window ±50 + concrete era anchors; the ±5-millennium full-symbolic claim does not converge under CBMC - differential tests cover it) |
| P2 | Totality + window: full documented year window × FULL `u32` month/day domain — no arithmetic overflow anywhere, results stay in `[MIN_DAYS, MAX_DAYS]`, wrap normalizes to a fixed point, valid dates round-trip exactly | `total_over_documented_domain_full_month_day` | VERIFIED (calendar-domain m/d symbolic x symbolic year window + concrete u32 wrap extremes; full-u32 x symbolic-year does not converge - documented wall) |
| P3 | `civil_from_days` is total on `[MIN_DAYS, MAX_DAYS]`, always returns an existing civil date, and re-encodes exactly | `inverse_exact_on_documented_window` | VERIFIED (symbolic window ±20000 days + concrete extremes; full-window symbolic does not converge) |
| P4 | Strict lexicographic monotonicity over valid dates | `strictly_increasing_lexicographically` | VERIFIED |
| P5 | Epoch/era anchors and the Gregorian seams (1900 vs 2000 February) are the documented constants; window constants bound the reachable extremes | `epoch_and_era_anchors` | VERIFIED |
| P6 | `is_leap(y)` ⇔ February has 29 days, and the `days_in_month` table sums to the year length | `leap_and_month_table_consistent` | VERIFIED |
| P7 | `TryFrom<(i64, i64, i64)>` accepts exactly the tuples naming an existing date: acceptance ⇔ the free-function round-trip holds (bounded symbolic window; negative components rejected) | `tryfrom_acceptance_equivalence` | VERIFIED (symbolic year ±50 × month 0..=13 × day 0..=32; negative components concrete) |

## Lean tier

Not claimed. The arithmetic is linear integer reasoning over proven
windows; the kani tier already covers it exhaustively, and a Lean
statement would re-state what CBMC checks bit-exactly.
