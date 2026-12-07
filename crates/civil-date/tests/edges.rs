//! Unit tests pinning the semantics of the three hand-rolled originals
//! this crate replaces (algo-survey-2026-12-04, worklist #7), so the
//! consumer migrations are provably behavior-compatible. The epoch
//! offsets stay in the consumers; these pins reproduce each original's
//! observable behavior as one local addition on the UTC core.

#![forbid(unsafe_code)]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use civil_date::{civil_from_days, days_from_civil};

/// formula-lang `src/date.rs`: Excel serials, epoch `+25_569` with the
/// Lotus phantom-day shift handled around the core (serial < 61 is one
/// behind). Pins its `serial_anchors` in core terms: `ymd_to_serial`
/// reduces to `days_from_civil(y, m, d) + 25_569` above the seam.
#[test]
fn ports_formula_lang_excel_serials() {
    const EXCEL_OFFSET: i64 = 25_569;
    let ymd_to_serial_above_seam = |y: i64, m: u32, d: u32| days_from_civil(y, m, d) + EXCEL_OFFSET;
    // 1970-01-01 = serial 25569; 9999-12-31 = serial 2_958_465.
    assert_eq!(ymd_to_serial_above_seam(1970, 1, 1), 25_569);
    assert_eq!(ymd_to_serial_above_seam(9999, 12, 31), 2_958_465);
    assert_eq!(ymd_to_serial_above_seam(2000, 1, 1), 36_526);
    assert_eq!(ymd_to_serial_above_seam(2026, 10, 4), 46_299);
    // The pre-seam rule: serial = unix + 25_569 - 1 for serials < 61.
    assert_eq!(days_from_civil(1900, 1, 1) + EXCEL_OFFSET - 1, 1);
    assert_eq!(days_from_civil(1900, 3, 1) + EXCEL_OFFSET, 61);
    // Its `civil_roundtrip` fixtures.
    for &(y, m, d) in &[
        (1900, 1, 1),
        (1970, 1, 1),
        (2000, 2, 29),
        (2026, 10, 4),
        (9999, 12, 31),
    ] {
        assert_eq!(
            civil_from_days(days_from_civil(y, m, d)),
            (y, m, d),
            "{y}-{m}-{d}"
        );
    }
    // Its `hinnant_roundtrip_sweep`: 1900..=2300, prime step 17.
    let mut days = days_from_civil(1900, 1, 1);
    let end = days_from_civil(2300, 1, 1);
    let mut prev = days;
    while days <= end {
        let (y, m, d) = civil_from_days(days);
        assert_eq!(days_from_civil(y, m, d), days, "{days}");
        assert!(
            days == prev || days == prev + 17,
            "strict 17-step ordering at {days}"
        );
        prev = days;
        days += 17;
    }
}

/// skygauge `crates/sg-ingest/src/date.rs`: UTC only, `unix_at_midnight
/// = days * 86_400`, and its `midnight_matches_iso` fixture
/// (2026-11-06). Pins the core math its ISO8601 helpers stand on.
#[test]
fn ports_skygauge_utc_midnight() {
    // civil_from_days(20_763) == (2026, 11, 6) and midnight = days * 86_400.
    let days = days_from_civil(2026, 11, 6);
    assert_eq!(days, 20_763);
    assert_eq!(civil_from_days(days), (2026, 11, 6));
    assert_eq!(days * 86_400, 1_793_923_200); // 2026-11-06T00:00:00Z
                                              // iso8601(0) renders civil_from_days(0): the epoch anchor.
    assert_eq!(civil_from_days(0), (1970, 1, 1));
    // parse_iso8601 reduces to days_from_civil(y, mo, d) * 86_400 + secs.
    assert_eq!(
        days_from_civil(2023, 11, 14) * 86_400 + 22 * 3600 + 13 * 60 + 20,
        1_700_000_000
    );
}

/// chisel-doc `crates/js/src/formcalc.rs`: `FormCalc` day numbers,
/// epoch `+25_568` so 1900-01-01 is day 1 (no phantom day). Pins its
/// `dates_round_trip_through_formcalc_day_numbers` fixtures.
#[test]
fn ports_chisel_doc_formcalc_day_numbers() {
    const FORMCALC_OFFSET: i64 = 25_568;
    assert_eq!(days_from_civil(1900, 1, 1) + FORMCALC_OFFSET, 1);
    assert_eq!(days_from_civil(1970, 1, 1) + FORMCALC_OFFSET, 25_568);
    let formcalc_from_days = |n: i64| civil_from_days(n - FORMCALC_OFFSET);
    assert_eq!(
        formcalc_from_days(days_from_civil(2024, 2, 29) + FORMCALC_OFFSET),
        (2024, 2, 29)
    );
    assert_eq!(formcalc_from_days(1), (1900, 1, 1));
    assert_eq!(formcalc_from_days(25_568), (1970, 1, 1));
}
