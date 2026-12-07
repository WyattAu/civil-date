//! The forever-reference for differential testing (estate contract,
//! mirroring type-kit): a naive year-by-year / month-by-month walk from
//! the epoch, with none of Hinnant's era arithmetic. Slow by design;
//! never deleted, never optimized — if the main implementation and this
//! reference ever disagree, the reference wins and the main path is
//! wrong. Valid domain: same year window as the crate; `m`/`d` must be
//! a *valid* civil date (the reference exists to check the valid domain
//! and the inverse; wrapped month/day is pinned by the kani tier and
//! unit tests instead). Overflow-free on the documented window by
//! monotonicity: the running total only moves toward the final value.

/// Naive day count since `1970-01-01`: walk years, then months, then
/// days. Assumes a valid civil date (`m` in `1..=12`,
/// `d` in `1..=days_in_month`).
#[must_use]
pub const fn days_from_civil_naive(y: i64, m: u32, d: u32) -> i64 {
    let mut days = 0i64;
    let mut cur = 1970i64;
    while cur < y {
        days += year_len(cur);
        cur += 1;
    }
    while cur > y {
        cur -= 1;
        days -= year_len(cur);
    }
    let mut mo = 1u32;
    while mo < m {
        days += month_len(y, mo);
        mo += 1;
    }
    days + day_of(d) - 1
}

/// Naive inverse: walk whole years off `z`, then months, then the day
/// remainder. Exact for every `z` that [`days_from_civil_naive`]
/// produces within the crate's documented window.
#[must_use]
pub const fn civil_from_days_naive(z: i64) -> (i64, u32, u32) {
    let mut year = 1970i64;
    let mut days = z;
    while days >= year_len(year) {
        days -= year_len(year);
        year += 1;
    }
    while days < 0 {
        year -= 1;
        days += year_len(year);
    }
    let mut month = 1u32;
    while days >= month_len(year, month) {
        days -= month_len(year, month);
        month += 1;
    }
    // The month walk leaves `days` in [0, 30] and `month` in [1, 12]:
    // both casts are exact.
    #[allow(clippy::cast_sign_loss, clippy::cast_possible_truncation)]
    // remainder proven in [0, 30]
    (year, month, (days + 1) as u32)
}

/// Days in `year`: 366 on a leap year, else 365.
const fn year_len(y: i64) -> i64 {
    if leap_naive(y) {
        366
    } else {
        365
    }
}

/// Days in `month` of `year`; `month` must be in `1..=12`.
const fn month_len(y: i64, month: u32) -> i64 {
    match month {
        2 if leap_naive(y) => 29,
        2 => 28,
        // 31-day months; everything else in 1..=12 has 30
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        _ => 30,
    }
}

/// `d` widened for the day offset; lossless, const-callable.
#[allow(clippy::cast_lossless)] // u32 -> i64 cannot change the value; i64::from is not const
const fn day_of(d: u32) -> i64 {
    d as i64
}

/// The reference's own leap rule (kept textually independent of the
/// crate's `is_leap` factorization; the math is the calendar's).
const fn leap_naive(y: i64) -> bool {
    (y % 4 == 0 && y % 100 != 0) || y % 400 == 0
}
