//! On Windows, `sentry-debug-images` reports `image_addr` as the module base, but
//! `image_size` as the length of the code sections measured from the first one.
//! The reported image therefore ends before the module's code does, and frames
//! near the end of the code are outside every image.

use std::process::ExitCode;

use findshlibs::{Avma, Segment, SharedLibrary, TargetSharedLibrary};
use sentry_core::protocol::DebugImage;

fn main() -> ExitCode {
    let main_addr = main as *const () as usize;

    // Find this executable with findshlibs, which sentry-debug-images uses, and
    // compute where its code ends.
    let mut exe = None;
    TargetSharedLibrary::each(|shlib| {
        if shlib
            .segments()
            .any(|segment| segment.contains_avma(shlib, Avma(main_addr)))
        {
            let code_end = shlib
                .segments()
                .filter(|segment| segment.is_code())
                .map(|segment| segment.actual_virtual_memory_address(shlib).0 + segment.len())
                .max()
                .expect("executable has no code segments");
            let code_id = shlib.id().expect("executable has no code ID").to_string();
            exe = Some((code_id.to_lowercase(), code_end as u64));
        }
    });
    let (code_id, code_end) = exe.expect("no loaded module contains main");

    let image = sentry_debug_images::debug_images()
        .into_iter()
        .find_map(|image| match image {
            DebugImage::Symbolic(image)
                if image.code_id.as_ref().map(|id| id.as_str()) == Some(code_id.as_str()) =>
            {
                Some(image)
            }
            _ => None,
        })
        .expect("sentry-debug-images reported no image for the executable");

    let image_end = image.image_addr.0 + image.image_size;
    println!("image_addr: {:#x}", image.image_addr.0);
    println!("image_size: {:#x}", image.image_size);
    println!("image end:  {image_end:#x}");
    println!("code end:   {code_end:#x}");

    if image_end < code_end {
        println!(
            "BUG: the last {} bytes of the executable's code are outside the reported image",
            code_end - image_end
        );
        return ExitCode::FAILURE;
    }
    println!("OK: the reported image covers all of the executable's code");
    ExitCode::SUCCESS
}
