# AGENTS.md

Total civil-calendar math: Howard Hinnant's `days_from_civil`/`civil_from_days` as `const fns` over `i64`. Absorbs the 3 hand-rolled copies the 2026-12-04 algorithm survey found (worklist #7): formula-lang `src/date.rs:28`, skygauge `crates/sg-ingest/src/date.rs:5`, chisel-doc `crates/js/src/formcalc.rs:1835`. Leaf crate (L0): zero runtime deps, `no_std`, core-only (pure integer arithmetic — no alloc), tier-A lints.

## The contract

- One conversion core, UTC epoch only. **Epoch offsets stay in the consumers** — Excel-1900 (`+25_569`, with the Lotus phantom-day shift handled around the core), UTC (`0`), FormCalc-1900 (`+25_568`, 1900-01-01 = day 1). Never bake an epoch constant into the API and never add an epoch-flavored constructor; the README documents the three variants as worked examples.
- The domain constants are load-bearing: `MIN_YEAR`/`MAX_YEAR`/`MIN_DAYS`/`MAX_DAYS` are the exact `i64`-derived windows inside which every intermediate of both functions fits (the binding intermediate is `era * 146_097 + doe`, evaluated *before* the `- 719_468`). Do not widen them without re-deriving the bounds and a fresh kani pass; do not add runtime checks around them without a survey note (the infallible `const fn` signature is the point).
- Month/day wrap semantics are Hinnant's original: out-of-range `m`/`d` never panic, they wrap deterministically and the inverse normalizes. The round-trip law holds exactly for valid dates only. Do not switch to `Option`-returning or asserting forms without migrating all three consumers.
- Kani harnesses (`src/verify.rs`) are the totality + round-trip + monotonicity + window evidence; rerun `make verify` after touching the core or the constants and update `crates/civil-date/REQUIREMENTS.md`.
- Do not add dependencies (runtime or estate). chrono is a dev-dependency only, as the differential oracle; the published crate stays zero-dep.
- Do not weaken inherited lints; `#[allow]` needs a one-line justification (see the two `cast_sign_loss` allows — both proven-range casts).
- Behavior pins: `tests/edges.rs` locks the three replaced originals' exact semantics. Change those tests only alongside consumer migrations.
- `src/oracle.rs` is the naive forever-reference (year/month walk, no era arithmetic): never delete, never optimize; differential disagreements are bugs in the core, not the oracle.
- CI pins rust-kit@`1f5402b` (tier a, `kani: true`, kani 0.67.0); the kani job is green iff every harness verifies.
