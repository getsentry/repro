//! Reproduction for getsentry/sentry#46435.
//!
//! `entry` calls `inline_a`, which calls `inline_b`, `inline_c`, and
//! `inline_d`. All four are `#[inline(always)]`, so in a release build they
//! become one physical frame: one instruction address with five symbols
//! (`entry` plus the four inlined functions).
//!
//! The SDK resolves that address locally and sends one frame per symbol, all
//! with the same `instruction_addr`. Symbolicator then expands each of those
//! five frames into the full inline chain again, so Sentry shows 5 * 5 = 25
//! frames for this one physical frame, with call relationships that do not
//! exist in the code (for example `inline_d` calling `entry`).

use std::collections::BTreeMap;
use std::hint::black_box;

const DSN: &str =
    "https://02d146c6dd150714d1f7ec254c2f0016@o447951.ingest.us.sentry.io/4506139505131520";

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
        panic!("panic at the end of an inline chain (depth {depth})");
    }
}

/// Print the frames the SDK is about to send, grouped by instruction address.
fn report_frames(event: &sentry::protocol::Event<'static>) {
    let Some(stacktrace) = event
        .exception
        .values
        .first()
        .and_then(|e| e.stacktrace.as_ref())
    else {
        eprintln!("event has no stacktrace");
        return;
    };

    let mut by_addr: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for frame in &stacktrace.frames {
        let addr = frame
            .instruction_addr
            .map_or_else(|| "<none>".to_string(), |a| a.to_string());
        let function = frame.function.clone().unwrap_or_default();
        by_addr.entry(addr).or_default().push(function);
    }

    eprintln!("SDK sends {} frames:", stacktrace.frames.len());
    let mut expected_server_frames = 0;
    for (addr, functions) in &by_addr {
        // Symbolicator expands every frame at this address into all
        // `functions.len()` inline symbols again.
        expected_server_frames += functions.len() * functions.len();
        if functions.len() > 1 {
            eprintln!("  {addr}: {} frames share this address:", functions.len());
            for f in functions {
                eprintln!("    {f}");
            }
        }
    }
    eprintln!(
        "Expected frame count after server-side symbolication: {expected_server_frames} \
         (N frames per address become N * N)"
    );
}

fn main() {
    let _guard = sentry::init((
        DSN,
        sentry::ClientOptions::new()
            .release(concat!(env!("CARGO_PKG_NAME"), "@", env!("CARGO_PKG_VERSION")))
            .before_send(|event| {
                report_frames(&event);
                Some(event)
            }),
    ));

    entry(black_box(0));
}
