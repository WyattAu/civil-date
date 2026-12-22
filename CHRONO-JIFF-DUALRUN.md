# CHRONO-JIFF-DUALRUN: YY1 tier-1 batch 2 on civil-date

Date: 2026-12-22. Lane YY1. Source inventory:
`engineering-standards/docs/CHRONO-INVENTORY.md` (civil-date is tier 1,
effort S). Precedents: clock-kit `CHRONO-JIFF-PILOT.md` (83b1d7d),
time-kit `CHRONO-JIFF-DUALRUN.md` (30ceda1), XX2 batch 1 (billing-kit
c7f0996).

## Verdict

civil-date's product code has no chrono: the crate is zero-dependency.
chrono is a dev-dependency acting as a differential oracle for the
property tier. The jiff oracle now runs beside it under the `jiff` feature
and agrees with the Hinnant core on every sampled date: **0 mismatches**.
chrono stays the default oracle for one release, and the crate stays zero
runtime dependencies either way.

## Inventory (before this change)

| file:line | item | kind |
|---|---|---|
| crates/civil-date/Cargo.toml:18 | `chrono = { version = "0.4", default-features = false, features = ["alloc"] }` (dev-dependency) | dependency edge |
| crates/civil-date/tests/props.rs:13 | `use chrono::NaiveDate` | import |
| crates/civil-date/tests/props.rs:21 | `epoch()` anchor, `NaiveDate` 1970-01-01 | anchor |
| crates/civil-date/tests/props.rs:44 | proptest `chrono_differential` (`days_from_civil` and `civil_from_days` against chrono) | oracle law |
| crates/civil-date/tests/props.rs:133 | `chrono_differential_excel_window` (every seam day plus stride 79 to year 9999) | oracle sweep |

Classification: 0 production sites; 5 test-only sites; 0 timezone-aware;
0 parse/format in the crate (the oracle does date arithmetic only); 1
dependency edge.

## What was built (strangler phase 0 to 2)

- `jiff = "1.1"` as a dev-dependency plus a plain `jiff = []` feature. The
  feature is test-only: there is no optional dependency to toggle, so it
  merely selects which oracle the property tier reads.
- `tests/props.rs`: `jiff_differential_4000_window`, gated on the feature.
  It mirrors the chrono sweep shape: 6 named edges plus the ±4000 window
  (every day in the 1899..=2101 Gregorian seam, stride 79 elsewhere),
  comparing `days_from_civil` and `civil_from_days` against jiff's civil
  `Date` anchored at UTC midnight.

## Differential corpus

110,203 dates: 74,144 seam days, 36,053 stride days, 6 named edges. Each
date is checked forward (civil-date day number equals jiff's) and inverse
(civil-date reconstructs the date jiff anchors).

## Differential result

- 0 mismatches: any disagreement panics with the day number.
- `tests/props.rs`: 12 tests pass by default, 13 with `--features jiff`
  (the jiff differential is the extra test).
- Other gates: clippy `-D warnings` and fmt pass with and without the
  feature.

## Switch and deletion step

- The oracle read switches behind the feature in this commit. chrono stays
  the default for one release.
- Deletion step (next release, after the chrono to jiff ADR): remove the
  chrono dev-dependency, the two chrono oracle laws, and the `epoch()`
  anchor, keep the jiff oracle, delete the `jiff` feature toggle, and drop
  the chrono exemption in `supply-chain/config.toml` together with the
  `deny.toml` note that calls chrono the unmaintained oracle. If the ADR is
  no-go, delete the jiff oracle and dev-dependency instead. The chrono path
  is not deleted in this lane.
