// Shared with benches and the profile harness in main.

/// Work done entirely inside this function (no extra call).
#[no_mangle]
pub fn do_the_work_inlined() -> u64 {
    let mut acc = 0u64;
    for i in 1..=10 {
        acc = acc.wrapping_mul(i).wrapping_add(12345);
    }
    acc
}

/// Same work, but behind an extracted helper (one extra function call).
#[no_mangle]
pub fn do_the_work_extracted() -> u64 {
    do_some_work()
}

#[no_mangle]
pub fn do_some_work() -> u64 {
    let mut acc = 0u64;
    for i in 1..=10 {
        acc = acc.wrapping_mul(i).wrapping_add(12345);
    }
    acc
}
