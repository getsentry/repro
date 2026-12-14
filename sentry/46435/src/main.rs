//! Reproduction for getsentry/sentry#46435.
//!
//! `inline_a` -> `inline_b` -> `inline_c` -> `inline_d` are all inlined into
//! `main`, so in a release build the five functions share one instruction
//! address. The SDK sends one frame per function, all with that address, and
//! Symbolicator expands each of them into the full chain again.

#[inline(always)]
fn inline_a() {
    inline_b();
}

#[inline(always)]
fn inline_b() {
    inline_c();
}

#[inline(always)]
fn inline_c() {
    inline_d();
}

#[inline(always)]
fn inline_d() {
    panic!("panic at the end of an inline chain");
}

fn main() {
    let _guard = sentry::init(
        "https://02d146c6dd150714d1f7ec254c2f0016@o447951.ingest.us.sentry.io/4506139505131520",
    );

    inline_a();
}
