//! Total civil-calendar arithmetic: Howard Hinnant's
//! `days_from_civil`/`civil_from_days` pair as [`const fn`]s over `i64`.
//!
//! One conversion core for every estate consumer: UTC day numbers in,
//! civil dates out, both directions total on the documented domain with
//! a guaranteed round-trip. Absorbs the three hand-rolled copies the
//! 2026-12-04 algorithm survey found (formula-lang `date.rs`,
//! skygauge `sg-ingest/date.rs`, chisel-doc `formcalc.rs`) — their
//! epoch offsets stay local to them (see "Epoch offsets" below).
//!
//! # Domain and totality
//!
//! [`days_from_civil`] is total and overflow-free for every
//! `y` in `[MIN_YEAR, MAX_YEAR]` and *any* `u32` month/day: the
//! constants are derived from `i64` so that every intermediate of both
//! functions fits (the binding intermediate is `era * 146_097 + doe`,
//! which Rust evaluates before the `- 719_468` epoch shift). Years
//! outside the window overflow: panic in debug builds, wrap in release.
//!
//! Month/day handling follows Hinnant's original formula: `m` outside
//! `1..=12` and `d` outside `1..=days_in_month(y, m)` do not panic —
//! they wrap deterministically and [`civil_from_days`] normalizes the
//! result to an existing civil date (e.g. `(2024, 2, 30)` lands on
//! `(2024, 3, 1)`). The round-trip law
//! `civil_from_days(days_from_civil(ymd)) == ymd` holds exactly for
//! *valid* civil dates: `1 <= m <= 12` and `1 <= d <= days_in_month(y, m)`.
//!
//! # Epoch offsets (stay in the consumers)
//!
//! The crate speaks days since `1970-01-01` (UTC) only. The estate's
//! three epoch flavors are one addition at the call site, never baked
//! in here — see the README for the worked Excel-1900 / UTC /
//! FormCalc-1900 examples.
//!
//! ```
//! use civil_date::{civil_from_days, days_from_civil};
//!
//! // UTC epoch: 1970-01-01 is day 0, and the pair is an exact inverse.
//! let z = days_from_civil(2026, 12, 5);
//! assert_eq!(civil_from_days(z), (2026, 12, 5));
//!
//! // Excel-1900 flavor (with the Lotus phantom leap day): +25_569.
//! assert_eq!(days_from_civil(1970, 1, 1) + 25_569, 25_569);
//!
//! // FormCalc-1900 flavor (1900-01-01 = day 1, no phantom day): +25_568.
//! assert_eq!(days_from_civil(1900, 1, 1) + 25_568, 1);
//! ```

#![no_std]

pub mod oracle;

#[cfg(kani)]
mod verify;

/// Lowest civil year for which [`days_from_civil`] is overflow-free for
/// every `u32` month/day. Derived from `i64`: one era below would make
/// an intermediate of the era arithmetic underflow.
pub const MIN_YEAR: i64 = -25_252_734_927_762_399;

/// Highest civil year for which [`days_from_civil`] is overflow-free for
/// every `u32` month/day (`400 * MAX_ERA + 399`; era is the binding unit).
pub const MAX_YEAR: i64 = 25_252_734_916_007_199;

/// Lowest day number [`civil_from_days`] inverts exactly: the minimum
/// [`days_from_civil`] can return at `MIN_YEAR` (including wrapped
/// month/day corners, where the month/day remainder can reach `-1`).
pub const MIN_DAYS: i64 = -9_223_372_036_853_977_851;

/// Highest day number [`civil_from_days`] inverts exactly: the maximum
/// [`days_from_civil`] can return at `MAX_YEAR` over the full `u32`
/// month/day domain.
pub const MAX_DAYS: i64 = 9_223_372_036_854_007_543;

/// Days since `1970-01-01` for a proleptic-Gregorian civil date
/// (Howard Hinnant's `days_from_civil`).
///
/// Total and overflow-free for `MIN_YEAR <= y <= MAX_YEAR` and any
/// `m: u32, d: u32`. Valid dates (`m` in `1..=12`, `d` in
/// `1..=[days_in_month]`) satisfy the round-trip law with
/// [`civil_from_days`]; out-of-range month/day wrap per the original
/// formula (documented at the crate root). The result is strictly
/// increasing in `(y, m, d)` lexicographic order over valid dates.
///
/// Years outside `[MIN_YEAR, MAX_YEAR]` overflow: panic in debug
/// builds, wrap in release.
#[must_use]
pub const fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    // Shift January/February into the previous year so the era math is
    // leap-day-neutral; `(m + 9) % 12` then maps March..February to
    // month positions 0..11.
    let yy = if m <= 2 { y - 1 } else { y };
    // floor(y/400) via the shift trick: Rust `/` truncates toward zero,
    // and the -399 correction turns that into floor for negative years.
    let era = if yy >= 0 { yy } else { yy - 399 } / 400;
    let yoe = yy - era * 400; // [0, 399]
                              // u32 -> i64 is lossless; `as` because i64::from is not const-callable yet.
    #[allow(clippy::cast_lossless)] // u32 -> i64 cannot change the value
    let (m, d) = (m as i64, d as i64);
    let mp = (m + 9) % 12; // [0, 11], March = 0
    let doy = (153 * mp + 2) / 5 + d - 1; // [0, 4294967631] over full u32 d
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    // The intermediate `era * 146_097 + doe` is the widest value in the
    // whole crate; MIN_YEAR/MAX_YEAR are derived so it fits `i64`.
    era * 146_097 + doe - 719_468
}

/// The inverse of [`days_from_civil`]: day number to
/// `(year, month, day)` (Howard Hinnant's `civil_from_days`).
///
/// Exact and total on `[MIN_DAYS, MAX_DAYS]` — the full window
/// [`days_from_civil`] can produce — and always returns an existing
/// civil date. Outside the window the leading `z + 719_468` overflows:
/// panic in debug builds, wrap in release.
#[must_use]
pub const fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let zz = z + 719_468;
    // floor(z/146097) via the same truncating-division shift trick.
    let era = if zz >= 0 { zz } else { zz - 146_096 } / 146_097;
    let doe = zz - era * 146_097; // [0, 146096]
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; // [0, 399]
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // [0, 365]
    let mp = (5 * doy + 2) / 153; // [0, 11]
    let d = doy - (153 * mp + 2) / 5 + 1; // [1, 31]
    let m = if mp < 10 { mp + 3 } else { mp - 9 }; // [1, 12]
    let y = if m <= 2 { y + 1 } else { y };
    // mp ∈ [0, 11] and doy ∈ [0, 365] prove m ∈ [1, 12], d ∈ [1, 31]:
    // both casts are exact, never truncating.
    #[allow(clippy::cast_sign_loss, clippy::cast_possible_truncation)]
    // m, d proven in [1, 12] / [1, 31]
    (y, m as u32, d as u32)
}

/// Proleptic-Gregorian leap year: `y % 4 == 0` except centuries unless
/// divisible by 400. Total over all `i64`.
#[must_use]
pub const fn is_leap(y: i64) -> bool {
    y % 4 == 0 && (y % 100 != 0 || y % 400 == 0)
}

/// Days in `month` of `year` (proleptic Gregorian: February honors the
/// 400-year leap rule). `None` for `m` outside `1..=12` — the core
/// conversion functions never call this on a wrapped month.
#[must_use]
pub const fn days_in_month(y: i64, m: u32) -> Option<u32> {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => Some(31),
        4 | 6 | 9 | 11 => Some(30),
        2 if is_leap(y) => Some(29),
        2 => Some(28),
        _ => None,
    }
}

/// A validated civil date: proleptic-Gregorian year, month, and day.
///
/// The i64-friendly surface over the free conversion functions: callers
/// that carry `(i64, i64, i64)` triples from parsers or databases convert
/// once at the boundary instead of writing cast wrappers. Construction
/// validates (an existing month/day inside the documented year window),
/// after which [`to_days`](Self::to_days) is total.
///
/// ```
/// use civil_date::CivilDate;
///
/// let date = CivilDate::new(2024, 2, 29).expect("leap day exists");
/// assert_eq!(date.to_days(), 19_782);
/// assert_eq!(CivilDate::from_days(19_782), date);
/// let (y, m, d): (i64, i64, i64) = date.into();
/// assert_eq!((y, m, d), (2024, 2, 29));
/// assert!(CivilDate::try_from((2024, 2, 30)).is_err()); // no such date
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CivilDate {
    year: i64,
    month: u32,
    day: u32,
}

impl CivilDate {
    /// The existing date `year-month-day`, or `None` when it does not
    /// exist: `month` outside `1..=12`, `day` outside
    /// `1..=days_in_month(year, month)`, or `year` outside
    /// `[MIN_YEAR, MAX_YEAR]` (where the day-number arithmetic is
    /// overflow-free).
    #[must_use]
    pub const fn new(year: i64, month: u32, day: u32) -> Option<Self> {
        if year < MIN_YEAR || year > MAX_YEAR {
            return None;
        }
        match days_in_month(year, month) {
            Some(last) if day != 0 && day <= last => Some(Self { year, month, day }),
            _ => None,
        }
    }

    /// The proleptic-Gregorian year.
    #[must_use]
    pub const fn year(self) -> i64 {
        self.year
    }

    /// The month, `1..=12`.
    #[must_use]
    pub const fn month(self) -> u32 {
        self.month
    }

    /// The day of the month, `1..=days_in_month(year, month)`.
    #[must_use]
    pub const fn day(self) -> u32 {
        self.day
    }

    /// Days since `1970-01-01` (UTC): exactly
    /// [`days_from_civil`] on the stored fields.
    #[must_use]
    pub const fn to_days(self) -> i64 {
        days_from_civil(self.year, self.month, self.day)
    }

    /// The date for a day number: exactly [`civil_from_days`].
    ///
    /// Exact and total on `[MIN_DAYS, MAX_DAYS]`; outside that window the
    /// underlying conversion overflows (panic in debug, wrap in release).
    #[must_use]
    pub const fn from_days(z: i64) -> Self {
        let (year, month, day) = civil_from_days(z);
        Self { year, month, day }
    }
}

/// The tuple shape callers actually carry (parsers and databases hand
/// out three `i64`s): `Ok` exactly when it names an existing date.
impl TryFrom<(i64, i64, i64)> for CivilDate {
    type Error = InvalidDate;

    fn try_from((year, month, day): (i64, i64, i64)) -> Result<Self, Self::Error> {
        let month = u32::try_from(month).map_err(|_| InvalidDate)?;
        let day = u32::try_from(day).map_err(|_| InvalidDate)?;
        Self::new(year, month, day).ok_or(InvalidDate)
    }
}

/// The inverse tuple: the stored fields with month/day widened to `i64`.
impl From<CivilDate> for (i64, i64, i64) {
    fn from(date: CivilDate) -> Self {
        (date.year, i64::from(date.month), i64::from(date.day))
    }
}

/// The tuple does not name an existing date in the documented year
/// window: month outside `1..=12`, day outside `1..=days_in_month`, or a
/// component that does not fit its stored type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct InvalidDate;

impl core::fmt::Display for InvalidDate {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("not an existing civil date in the documented year window")
    }
}

impl core::error::Error for InvalidDate {}
