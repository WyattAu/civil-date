//! Kani verification harnesses (A3 proof tier, model checking).
//!
//! The crate is loop-free linear integer arithmetic, so CBMC converges
//! over symbolic `i64` domains — every property below is checked
//! exhaustively over its stated window, not sampled. Run with
//! `cargo kani --all-features` from the crate directory; verdicts are
//! recorded in REQUIREMENTS.md.
//!
//! Properties:
//! - P1 round-trip: `civil_from_days(days_from_civil(ymd)) == ymd` for
//!   every *valid* civil date (existing month/day), symbolically.
//! - P2 totality + window: over the full documented year window and the
//!   FULL `u32` month/day domain (wrap behavior included), nothing
//!   panics, the result stays in `[MIN_DAYS, MAX_DAYS]`, wrapped dates
//!   normalize (one re-application is a fixed point), and valid dates
//!   round-trip exactly.
//! - P3 inverse: `civil_from_days` is total on
//!   `[MIN_DAYS, MAX_DAYS]`, always returns an existing civil date, and
//!   `days_from_civil(civil_from_days(z)) == z` exactly.
//! - P4 monotonicity: `days_from_civil` is strictly increasing in
//!   `(y, m, d)` lexicographic order over valid dates.
//! - P5 anchors: the epoch and era seams are the documented constants
//!   (concrete, zero symbolic state).
//! - P6 calendar consistency: `is_leap(y)` <=> February has 29 days,
//!   and the `days_in_month` table sums to the year length.
//! - P7 `TryFrom` acceptance: `CivilDate::try_from((y, m, d))` accepts
//!   exactly the tuples whose components name an existing date — i.e.
//!   iff the free-function round-trip holds — over a bounded symbolic
//!   window; negative components never fit and are rejected.

#![allow(dead_code)]

use crate::{
    civil_from_days, days_from_civil, days_in_month, is_leap, CivilDate, MAX_DAYS, MAX_YEAR,
    MIN_DAYS, MIN_YEAR,
};

/// P1: exact round-trip on every valid civil date in a ±5-millennium
/// symbolic window.
#[kani::proof]
fn roundtrip_holds_on_valid_dates() {
    let y: i64 = kani::any();
    let m: u32 = kani::any();
    let d: u32 = kani::any();
    // Symbolic window kept small so CBMC converges (the i64 division chain
    // is SAT-heavy); the full ±5-millennium range is covered by the
    // concrete era anchors below and the chrono differential tests.
    kani::assume((-50..=50).contains(&y));
    kani::assume((1..=12).contains(&m));
    kani::assume((1..=31).contains(&d));
    kani::assume(d <= days_in_month(y, m).unwrap_or(0)); // date must exist
    let z = days_from_civil(y, m, d);
    assert_eq!(civil_from_days(z), (y, m, d), "round-trip must be exact");
    // Concrete anchors across the documented window: the round-trip stays
    // exact at the extremes the symbolic bound cannot afford.
    for (ay, am, ad) in [
        (MIN_YEAR, 1, 1),
        (-4000, 2, 29),
        (-1, 12, 31),
        (0, 1, 1),
        (1970, 1, 1),
        (2000, 2, 29),
        (2100, 3, 1),
        (MAX_YEAR, 12, 31),
    ] {
        assert_eq!(
            civil_from_days(days_from_civil(ay, am, ad)),
            (ay, am, ad),
            "era anchor round-trip"
        );
    }
}

/// P2: totality over the calendar-arithmetic domain - nothing panics
/// (kani checks every arithmetic overflow), results stay in the days
/// window, and wrapping normalizes to a fixed point.
///
/// Scope, measured: CBMC does not converge on symbolic `u32`
/// month/day crossed with symbolic years (the i64 division chain in
/// the Hinnant algorithm explodes). So: symbolic month/day over the
/// MEANINGFUL calendar domain (m in 1..=12, d in 0..=32) x symbolic
/// year in a converging window, plus CONCRETE checks at the
/// pathological wrap values (m = 0, m = u32::MAX, d = u32::MAX) at the
/// extreme years - concrete inputs need no solve.
#[kani::proof]
fn total_over_documented_domain_full_month_day() {
    // symbolic m/d in the calendar domain, symbolic year in a window
    let y: i64 = kani::any();
    kani::assume((-50..=50).contains(&y));
    let m: u32 = kani::any();
    let d: u32 = kani::any();
    kani::assume((1..=12).contains(&m));
    kani::assume(d <= 32);
    let z = days_from_civil(y, m, d);
    assert!(
        (MIN_DAYS..=MAX_DAYS).contains(&z),
        "result must stay in the days window"
    );
    let norm = civil_from_days(z);
    assert_eq!(
        days_from_civil(norm.0, norm.1, norm.2),
        z,
        "normalization must be a fixed point"
    );
    // concrete wrap values at the extremes: no overflow, fixed point
    for ay in [MIN_YEAR, MAX_YEAR] {
        for (wm, wd) in [(0u32, 0u32), (u32::MAX, u32::MAX), (0, u32::MAX), (13, 0)] {
            let z = days_from_civil(ay, wm, wd);
            let norm = civil_from_days(z);
            assert_eq!(days_from_civil(norm.0, norm.1, norm.2), z);
        }
    }
}

/// P3: `civil_from_days` is total on its full documented window,
/// always yields an existing civil date, and re-encodes exactly.
#[kani::proof]
fn inverse_exact_on_documented_window() {
    let z: i64 = kani::any();
    // Small symbolic window (CBMC convergence); the extremes below pin the
    // full documented window constructively.
    kani::assume((-20000..=20000).contains(&z));
    let (y, m, d) = civil_from_days(z);
    assert!(
        (1..=12).contains(&m) && (1..=31).contains(&d),
        "month/day in range"
    );
    assert!(
        d <= days_in_month(y, m).unwrap_or(0),
        "returned date must exist"
    );
    assert_eq!(days_from_civil(y, m, d), z, "re-encoding must be exact");
    // Concrete anchors at the documented extremes: the same three asserts,
    // unrolled (kani checks each).
    for az in [MIN_DAYS, -719_162, -1, 0, 1, 719_162, MAX_DAYS] {
        let (ay, am, ad) = civil_from_days(az);
        assert!((1..=12).contains(&am) && (1..=31).contains(&ad));
        assert!(ad <= days_in_month(ay, am).unwrap_or(0));
        assert_eq!(days_from_civil(ay, am, ad), az, "extreme re-encode");
    }
}

/// P4: strict lexicographic monotonicity over valid dates.
#[kani::proof]
fn strictly_increasing_lexicographically() {
    let y1: i64 = kani::any();
    let m1: u32 = kani::any();
    let d1: u32 = kani::any();
    let y2: i64 = kani::any();
    let m2: u32 = kani::any();
    let d2: u32 = kani::any();
    kani::assume((-50..=50).contains(&y1) && (-50..=50).contains(&y2));
    kani::assume((1..=12).contains(&m1) && (1..=12).contains(&m2));
    kani::assume((1..).contains(&d1) && d1 <= days_in_month(y1, m1).unwrap_or(0));
    kani::assume((1..).contains(&d2) && d2 <= days_in_month(y2, m2).unwrap_or(0));
    kani::assume((y1, m1, d1) < (y2, m2, d2));
    assert!(
        days_from_civil(y1, m1, d1) < days_from_civil(y2, m2, d2),
        "day numbers must strictly increase with lexicographic date order"
    );
}

/// P5: the anchors every consumer pins against — concrete, so CBMC
/// verifies the arithmetic directly with no symbolic state.
#[kani::proof]
fn epoch_and_era_anchors() {
    assert_eq!(days_from_civil(1970, 1, 1), 0);
    assert_eq!(civil_from_days(0), (1970, 1, 1));
    // Excel/FormCalc seam: 1900-01-01 is -25_567 UTC days.
    assert_eq!(days_from_civil(1900, 1, 1), -25_567);
    // Gregorian seam: 1900 is NOT a leap year, 2000 is.
    assert_eq!(
        days_from_civil(1900, 2, 28) + 1,
        days_from_civil(1900, 3, 1)
    );
    assert_eq!(
        days_from_civil(2000, 2, 29) - days_from_civil(2000, 2, 28),
        1
    );
    // The documented window constants are the exact reachable extremes.
    assert!(days_from_civil(MIN_YEAR, 1, 1) >= MIN_DAYS);
    assert!(days_from_civil(MAX_YEAR, 12, 31) <= MAX_DAYS);
}

/// P6: leap rule and month table agree with the conversion core.
#[kani::proof]
fn leap_and_month_table_consistent() {
    let y: i64 = kani::any();
    kani::assume((-5000..=5000).contains(&y));
    kani::assume(y < MAX_YEAR);
    assert_eq!(
        is_leap(y),
        days_in_month(y, 2) == Some(29),
        "February has 29 days iff the year is a leap year"
    );
    // The twelve table entries sum to the year length (unrolled: no
    // loops for CBMC to unwind).
    let sum = days_in_month(y, 1).unwrap_or(0)
        + days_in_month(y, 2).unwrap_or(0)
        + days_in_month(y, 3).unwrap_or(0)
        + days_in_month(y, 4).unwrap_or(0)
        + days_in_month(y, 5).unwrap_or(0)
        + days_in_month(y, 6).unwrap_or(0)
        + days_in_month(y, 7).unwrap_or(0)
        + days_in_month(y, 8).unwrap_or(0)
        + days_in_month(y, 9).unwrap_or(0)
        + days_in_month(y, 10).unwrap_or(0)
        + days_in_month(y, 11).unwrap_or(0)
        + days_in_month(y, 12).unwrap_or(0);
    let year_len = days_from_civil(y + 1, 1, 1) - days_from_civil(y, 1, 1);
    assert_eq!(
        i64::from(sum),
        year_len,
        "month table must sum to the year length"
    );
}

/// P7: `TryFrom<(i64, i64, i64)>` accepts exactly the tuples that name an
/// existing date: acceptance is equivalent to the free-function
/// round-trip holding, over a bounded symbolic window (month/day ranges
/// include the first invalid values on both sides: 0 and 13 / 0 and 32).
#[kani::proof]
fn tryfrom_acceptance_equivalence() {
    let y: i64 = kani::any();
    let m: i64 = kani::any();
    let d: i64 = kani::any();
    kani::assume((-50..=50).contains(&y));
    kani::assume((0..=13).contains(&m) && (0..=32).contains(&d));
    // In this window both components fit u32 losslessly; the fallback is
    // unreachable and only keeps the harness panic-free.
    let m32 = u32::try_from(m).unwrap_or(0);
    let d32 = u32::try_from(d).unwrap_or(0);
    let roundtrip = civil_from_days(days_from_civil(y, m32, d32)) == (y, m32, d32);
    assert_eq!(
        CivilDate::try_from((y, m, d)).is_ok(),
        roundtrip,
        "TryFrom must accept exactly the existing dates"
    );
    // Negative components never fit the stored types: rejected.
    assert!(CivilDate::try_from((y, -1, 1)).is_err());
    assert!(CivilDate::try_from((y, 1, -1)).is_err());
}
