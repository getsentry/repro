//! Reproduction for getsentry/sentry#46435.
//!
//! `entry` calls `inline_a` -> `inline_b` -> `inline_c` -> `inline_d`, all
//! `#[inline(always)]`, so in a release build they share one instruction
//! address. The SDK sends one frame per inlined function, all with that
//! address, and Symbolicator expands each of them into the full chain again.

use std::hint::black_box;

#[inline(never)]
fn entry(depth: u32) {
    inline_a(depth);
}

#[inline(always)]
fn inline_a(depth: u32) {
    inline_b(depth + 1);
}

#[inline(always)]
fn inline_b(depth: u32) {
    inline_c(depth + 1);
}

#[inline(always)]
fn inline_c(depth: u32) {
    inline_d(depth + 1);
}

#[inline(always)]
fn inline_d(depth: u32) {
    // `black_box` keeps the compiler from proving the branch at compile time.
    if black_box(depth) == 3 {
        panic!("panic at the end of an inline chain");
    }
}

fn main() {
    let _guard = sentry::init(
        "https://02d146c6dd150714d1f7ec254c2f0016@o447951.ingest.us.sentry.io/4506139505131520",
    );

    entry(black_box(0));
}
