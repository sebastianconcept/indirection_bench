use criterion::{criterion_group, criterion_main, Criterion};
use indirection_bench::{do_the_work_extracted, do_the_work_inlined};

// Benchmarks call into the library; implementations live in src/lib.rs.

fn bench_inlined(c: &mut Criterion) {
    c.bench_function("inlined", |b| {
        // The `black_box` call is important — it prevents the compiler
        // from seeing that the result is unused and optimizing the entire call away,
        // which would make your benchmark measure nothing.
        b.iter(|| std::hint::black_box(do_the_work_inlined()));
    });
}

fn bench_extracted(c: &mut Criterion) {
    c.bench_function("extracted", |b| {
        b.iter(|| std::hint::black_box(do_the_work_extracted()));
    });
}

criterion_group!(benches, bench_inlined, bench_extracted);
criterion_main!(benches);
