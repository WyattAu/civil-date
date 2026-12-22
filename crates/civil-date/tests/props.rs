//! Property ladder: the laws REQUIREMENTS.md claims, sampled by proptest
//! with TWO differential oracles — chrono (an independent, mature
//! implementation, dev-dependency only) and the crate's own naive
//! `oracle` module (forever-reference). The kani harnesses in
//! `src/verify.rs` verify the same laws exhaustively over symbolic
//! domains.

#![forbid(unsafe_code)]
// Tests are not hot paths: they assert with panic-backed macros. The
// lib target keeps every deny.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use chrono::NaiveDate;
use civil_date::oracle::{civil_from_days_naive, days_from_civil_naive};
use civil_date::{
    civil_from_days, days_from_civil, days_in_month, is_leap, CivilDate, InvalidDate, MAX_DAYS,
    MAX_YEAR, MIN_DAYS, MIN_YEAR,
};
use proptest::prelude::*;

/// The epoch as chrono sees it.
fn epoch() -> NaiveDate {
    NaiveDate::from_ymd_opt(1970, 1, 1).unwrap()
}

/// A *valid* civil date in ±4000: existing month/day only.
fn ymd() -> impl Strategy<Value = (i64, u32, u32)> {
    (-4000i64..=4000, 1u32..=12, 1u32..=31).prop_filter_map("date must exist", |(y, m, d)| {
        days_in_month(y, m)
            .filter(|&last| d <= last)
            .map(move |_| (y, m, d))
    })
}

/// Day-number range exactly matching the ±4000 year window.
fn days() -> impl Strategy<Value = i64> {
    (days_from_civil(-4000, 1, 1))..=(days_from_civil(4000, 12, 31))
}

// LAW chrono-differential: `days_from_civil` agrees with chrono's day
// arithmetic and `civil_from_days` inverts it, on arbitrary valid dates.
proptest! {
    #[test]
    fn chrono_differential((y, m, d) in ymd()) {
        let expected = NaiveDate::from_ymd_opt(i32::try_from(y).unwrap(), m, d)
            .unwrap()
            .signed_duration_since(epoch())
            .num_days();
        prop_assert_eq!(days_from_civil(y, m, d), expected);
        prop_assert_eq!(civil_from_days(expected), (y, m, d));
    }

    /// LAW oracle-differential: the naive forever-reference agrees with
    /// the Hinnant core in both directions.
    #[test]
    fn oracle_differential((y, m, d) in ymd(), z in days()) {
        prop_assert_eq!(days_from_civil(y, m, d), days_from_civil_naive(y, m, d));
        prop_assert_eq!(civil_from_days(z), civil_from_days_naive(z));
    }

    /// LAW roundtrip: exact inverse on every valid date.
    #[test]
    fn roundtrip((y, m, d) in ymd()) {
        prop_assert_eq!(civil_from_days(days_from_civil(y, m, d)), (y, m, d));
    }

    /// LAW monotonicity: strictly increasing in (y, m, d) lexicographic
    /// order over valid dates.
    #[test]
    fn monotone(a in ymd(), b in ymd()) {
        let (lo, hi) = if a < b { (a, b) } else { (b, a) };
        if lo < hi {
            prop_assert!(days_from_civil(lo.0, lo.1, lo.2) < days_from_civil(hi.0, hi.1, hi.2));
        }
    }

    /// LAW successor: the next civil date is exactly one day later.
    #[test]
    fn successor_day((y, m, d) in ymd()) {
        let next = if d < days_in_month(y, m).unwrap() {
            (y, m, d + 1)
        } else if m < 12 {
            (y, m + 1, 1)
        } else {
            (y + 1, 1, 1)
        };
        prop_assert_eq!(days_from_civil(next.0, next.1, next.2), days_from_civil(y, m, d) + 1);
    }

    /// LAW normalize: wrapped month/day lands on an existing date whose
    /// day number is the original result (wrap is deterministic).
    #[test]
    fn wrap_normalizes(y in -4000i64..=4000, m in 0u32..=14, d in 0u32..=40) {
        let z = days_from_civil(y, m, d);
        let norm = civil_from_days(z);
        prop_assert!(norm.2 <= days_in_month(norm.0, norm.1).unwrap_or(0));
        prop_assert_eq!(days_from_civil(norm.0, norm.1, norm.2), z);
    }

    /// LAW civil-date-struct-roundtrip: the `CivilDate` round-trip equals
    /// the `(y, m, d)` tuple round-trip on every valid date, and the tuple
    /// conversions are inverses on it.
    #[test]
    fn civil_date_struct_roundtrip((y, m, d) in ymd()) {
        let date = CivilDate::new(y, m, d).expect("valid date constructs");
        prop_assert_eq!(date.to_days(), days_from_civil(y, m, d));
        prop_assert_eq!(CivilDate::from_days(date.to_days()), date);
        let (ty, tm, td) = civil_from_days(days_from_civil(y, m, d));
        let tuple: (i64, i64, i64) = date.into();
        prop_assert_eq!(tuple, (ty, i64::from(tm), i64::from(td)));
        prop_assert_eq!(CivilDate::try_from(tuple).ok(), Some(date));
    }

    /// LAW civil-date-tryfrom: `TryFrom<(i64, i64, i64)>` accepts exactly
    /// the tuples naming an existing date (month `1..=12`, day
    /// `1..=days_in_month`) and rejects every other shape — month 0/13+,
    /// day 0/32+, negative components, non-existent dates.
    #[test]
    fn civil_date_tryfrom_acceptance((y, m, d) in (-4000i64..=4000, -2i64..=14, -2i64..=34)) {
        let expected = match (u32::try_from(m), u32::try_from(d)) {
            (Ok(m), Ok(d)) => days_in_month(y, m).is_some_and(|last| (1..=last).contains(&d)),
            _ => false,
        };
        prop_assert_eq!(CivilDate::try_from((y, m, d)).is_ok(), expected);
    }
}

/// chrono differential over the Gregorian seam window EVERY day
/// (1899..=2101: the 1900/2100 non-leap centurials and the 2000 leap
/// centurial) plus a prime stride over the rest of the Excel window
/// (years 1..=9999). Debug-CI budget: ~120k chrono constructions.
#[test]
fn chrono_differential_excel_window() {
    let epoch = epoch();
    let start = days_from_civil(1, 1, 1);
    let end = days_from_civil(9999, 12, 31);
    let seam_start = days_from_civil(1899, 1, 1);
    let seam_end = days_from_civil(2101, 12, 31);
    let mut z = start;
    while z <= end {
        let in_seam = (seam_start..=seam_end).contains(&z);
        if !in_seam && (z - start) % 79 != 0 {
            z += 1;
            continue;
        }
        let (y, m, d) = civil_from_days(z);
        let chrono_days = NaiveDate::from_ymd_opt(i32::try_from(y).unwrap(), m, d)
            .unwrap_or_else(|| panic!("civil_from_days returned a non-existent date at z={z}"))
            .signed_duration_since(epoch)
            .num_days();
        assert_eq!(chrono_days, z, "forward mismatch at z={z}");
        assert_eq!(days_from_civil(y, m, d), z, "inverse mismatch at z={z}");
        z += 1;
    }
    assert_eq!(start, -719_162);
    assert_eq!(end, 2_932_896);
}

/// Crate-internal sweep over the ±4000 window: EVERY day round-trips,
/// is valid, and has an exact +1 successor (pure integer math, cheap in
/// debug); the naive oracle differential runs on a prime stride plus
/// the window edges (a full-stride oracle walk is release-only cost).
#[test]
fn exhaustive_roundtrip_sweep_wide_window() {
    const ORACLE_STRIDE: i64 = 997;
    let start = days_from_civil(-4000, 1, 1);
    let end = days_from_civil(4000, 12, 31);
    let mut z = start;
    while z <= end {
        let (y, m, d) = civil_from_days(z);
        assert!(
            (1..=12).contains(&m) && d <= days_in_month(y, m).unwrap(),
            "valid ymd at z={z}"
        );
        assert_eq!(days_from_civil(y, m, d), z, "roundtrip at z={z}");
        let next = if d < days_in_month(y, m).unwrap() {
            (y, m, d + 1)
        } else if m < 12 {
            (y, m + 1, 1)
        } else {
            (y + 1, 1, 1)
        };
        assert_eq!(
            days_from_civil(next.0, next.1, next.2),
            z + 1,
            "successor at z={z}"
        );
        if (z - start) % ORACLE_STRIDE == 0 || z >= end - 1 {
            assert_eq!(days_from_civil_naive(y, m, d), z, "oracle agrees at z={z}");
            assert_eq!(
                civil_from_days_naive(z),
                (y, m, d),
                "oracle inverts at z={z}"
            );
        }
        z += 1;
    }
    assert_eq!(end - start + 1, 2_922_306);
}

/// Anchor pins: the values every consumer README/REQUIREMENTS cites.
#[test]
fn epoch_anchors() {
    assert_eq!(days_from_civil(1970, 1, 1), 0);
    assert_eq!(civil_from_days(0), (1970, 1, 1));
    assert_eq!(days_from_civil(1900, 1, 1), -25_567);
    assert_eq!(days_from_civil(2000, 2, 29), 11_016);
    assert_eq!(days_from_civil(2024, 2, 29), 19_782);
    assert!(is_leap(2000));
    assert!(!is_leap(1900));
    assert!(!is_leap(2100));
    assert!(is_leap(-4)); // proleptic: the mod-4 rule holds for negative years
    assert_eq!(days_in_month(2026, 2), Some(28));
    assert_eq!(days_in_month(2024, 2), Some(29));
    assert_eq!(days_in_month(2026, 13), None);
    assert_eq!(days_in_month(2026, 0), None);
    // Domain constants: the reachable extremes stay inside the window.
    assert!(days_from_civil(MIN_YEAR, 1, 1) >= MIN_DAYS);
    assert!(days_from_civil(MAX_YEAR, 12, 31) <= MAX_DAYS);
}

/// `CivilDate` surface pins: the year-window edges, the accessors, and
/// the `InvalidDate` error's `Display`.
#[test]
fn civil_date_anchors() {
    // The documented year window is the constructor's domain: one past
    // either edge is rejected, the edges themselves exist.
    assert!(CivilDate::new(MIN_YEAR, 1, 1).is_some());
    assert!(CivilDate::new(MAX_YEAR, 12, 31).is_some());
    assert_eq!(CivilDate::new(MIN_YEAR - 1, 1, 1), None);
    assert_eq!(CivilDate::new(MAX_YEAR + 1, 1, 1), None);
    // Calendar invalidity is rejected, not wrapped.
    assert_eq!(CivilDate::new(2026, 13, 1), None);
    assert_eq!(CivilDate::new(2026, 0, 1), None);
    assert_eq!(CivilDate::new(2026, 2, 30), None);
    assert_eq!(CivilDate::new(2024, 2, 30), None);
    assert_eq!(
        CivilDate::new(2024, 2, 29).map(CivilDate::to_days),
        Some(19_782)
    );

    let date = CivilDate::new(2024, 2, 29).unwrap();
    assert_eq!((date.year(), date.month(), date.day()), (2024, 2, 29));
    assert_eq!(CivilDate::from_days(date.to_days()), date);

    // Components outside the stored types are rejected with the same error.
    assert_eq!(
        CivilDate::try_from((2026, i64::from(u32::MAX) + 1, 1)),
        Err(InvalidDate)
    );
    assert_eq!(
        CivilDate::try_from((2026, 1, i64::from(u32::MAX) + 1)),
        Err(InvalidDate)
    );
    let err = CivilDate::try_from((2026, 2, 30)).unwrap_err();
    assert_eq!(err, InvalidDate);
    assert!(err.to_string().contains("civil date"));
}

/// jiff differential under the `jiff` feature: the same shape as the
/// chrono oracle above, sampled over the ±4000 window (every day in the
/// Gregorian seam window, prime stride elsewhere) plus named edges.
/// jiff is a dev-dependency only; the crate itself stays zero-dep.
#[cfg(feature = "jiff")]
#[test]
fn jiff_differential_4000_window() {
    use jiff::civil::Date;
    use jiff::tz::TimeZone;

    fn jiff_days(y: i64, m: u32, d: u32) -> i64 {
        let date = Date::new(
            i16::try_from(y).unwrap(),
            i8::try_from(m).unwrap(),
            i8::try_from(d).unwrap(),
        )
        .unwrap_or_else(|e| panic!("non-existent date y={y} m={m} d={d}: {e}"));
        date.to_zoned_datetime(TimeZone::UTC)
            .unwrap()
            .timestamp()
            .as_second()
            .div_euclid(86_400)
    }

    // Named edges: the anchors every consumer cites.
    for (y, m, d) in [
        (1970, 1, 1),
        (1900, 1, 1),
        (2000, 2, 29),
        (2024, 2, 29),
        (-4000, 1, 1),
        (4000, 12, 31),
    ] {
        assert_eq!(
            jiff_days(y, m, d),
            days_from_civil(y, m, d),
            "edge {y}-{m}-{d}"
        );
    }

    let start = days_from_civil(-4000, 1, 1);
    let end = days_from_civil(4000, 12, 31);
    let seam_start = days_from_civil(1899, 1, 1);
    let seam_end = days_from_civil(2101, 12, 31);
    let mut z = start;
    while z <= end {
        let in_seam = (seam_start..=seam_end).contains(&z);
        if !in_seam && (z - start) % 79 != 0 {
            z += 1;
            continue;
        }
        let (y, m, d) = civil_from_days(z);
        assert_eq!(jiff_days(y, m, d), z, "jiff mismatch at z={z}");
        assert_eq!(days_from_civil(y, m, d), z, "inverse mismatch at z={z}");
        z += 1;
    }
}
