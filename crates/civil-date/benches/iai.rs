//! Deterministic instruction-count benchmarks (ADR-0022): iai gates
//! counter regressions, criterion-style wall clock does not.
// the group macro generates undocumented pub items; bench target only
#![allow(missing_docs)]

use civil_date::{civil_from_days, days_from_civil};
use iai_callgrind::{library_benchmark, library_benchmark_group, main};
use std::hint::black_box;

#[library_benchmark]
#[benches::sample()]
fn bench_days_from_civil() -> i64 {
    black_box(days_from_civil(
        black_box(2026),
        black_box(12_u32),
        black_box(5_u32),
    ))
}

#[library_benchmark]
#[benches::sample()]
fn bench_civil_from_days() -> (i64, u32, u32) {
    black_box(civil_from_days(black_box(20_763)))
}

library_benchmark_group!(
    name = bench_civil_date;
    benchmarks = bench_days_from_civil, bench_civil_from_days
);
main!(library_benchmark_groups = bench_civil_date);
