use indirection_bench::{do_the_work_extracted, do_the_work_inlined};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(|s| s.as_str()) == Some("profile") {
        run_profile_harness();
        return;
    }
    println!("Run the benchmark with: cargo bench");
    println!("Run under a profiler:    cargo run --release -- profile");
}

/// Long-running loop so profilers (callgrind, perf, Instruments) can sample
/// and show time/calls in do_the_work_inlined vs do_the_work_extracted.
fn run_profile_harness() {
    let duration = std::time::Duration::from_secs(10);
    let start = std::time::Instant::now();
    let mut a = 0u64;
    let mut b = 0u64;
    while start.elapsed() < duration {
        for _ in 0..1000 {
            a = std::hint::black_box(a.wrapping_add(do_the_work_inlined()));
            b = std::hint::black_box(b.wrapping_add(do_the_work_extracted()));
        }
    }
    println!("{} {}", a, b);
}
