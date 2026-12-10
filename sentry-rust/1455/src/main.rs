//! On Windows, `sentry-debug-images` reports each module's image as ending before
//! the module's code does. Frames in the last part of the code are therefore
//! outside every image, and Sentry cannot symbolicate them.
//!
//! This program panics from a function at the very end of the executable's code
//! and sends the panic to Sentry.

use std::process::ExitCode;

use sentry::protocol::DebugImage;

const DSN: &str =
    "https://02d146c6dd150714d1f7ec254c2f0016@o447951.ingest.us.sentry.io/4506139505131520";

// The MSVC linker sorts `.text$<suffix>` sections by suffix and appends them to
// `.text`, so this function ends up at the end of the executable's code.
#[inline(never)]
#[link_section = ".text$zzz"]
fn function_at_end_of_code() {
    panic!("sentry-rust#1455: panic from the end of the executable's code");
}

fn main() -> ExitCode {
    let _guard = sentry::init(DSN);
    if let Ok(variant) = std::env::var("REPRO_VARIANT") {
        sentry::configure_scope(|scope| scope.set_tag("repro_variant", variant));
    }

    let function_addr = function_at_end_of_code as *const () as u64;
    let main_addr = main as *const () as u64;
    let image = debug_image_containing(main_addr);
    let image_end = image.0 + image.1;
    println!("image:    {:#x}..{image_end:#x}", image.0);
    println!("function: {function_addr:#x}");

    let _ = std::panic::catch_unwind(function_at_end_of_code);
    println!("event ID: {}", sentry::last_event_id().unwrap_or_default());

    if function_addr >= image_end {
        println!("BUG: the panicking function is outside the image reported for the executable");
        return ExitCode::FAILURE;
    }
    println!("OK: the panicking function is inside the image reported for the executable");
    ExitCode::SUCCESS
}

/// Returns the address and size of the debug image that contains `addr`.
fn debug_image_containing(addr: u64) -> (u64, u64) {
    sentry::integrations::debug_images::debug_images()
        .into_iter()
        .find_map(|image| match image {
            DebugImage::Symbolic(image)
                if (image.image_addr.0..image.image_addr.0 + image.image_size).contains(&addr) =>
            {
                Some((image.image_addr.0, image.image_size))
            }
            _ => None,
        })
        .expect("no debug image contains main")
}
