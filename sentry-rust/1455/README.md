# Reproduction for sentry-rust#1455

**Issue:** https://github.com/getsentry/sentry-rust/issues/1455

## Description

On Windows, `sentry-debug-images` reports each module's debug image with `image_addr` set to the module base, but `image_size` set to the length of the code sections measured from the first code section. The reported image ends before the module's code does, so frames near the end of the code fall outside every image and are not symbolicated.

The program finds its own executable with `findshlibs` (the library `sentry-debug-images` uses), computes where the executable's code ends, and compares that with the end of the image `sentry_debug_images::debug_images()` reports for it. It sends nothing to Sentry.

## Steps to Reproduce

On Windows (x64 or ARM64), with the MSVC Rust toolchain:

```bash
cargo run
```

The program exits with 1 when the bug reproduces. On Linux it exits with 0.

## Expected Behavior

The reported image covers all of the executable's code:

```
OK: the reported image covers all of the executable's code
```

## Actual Behavior

The reported image ends before the executable's code does:

```
BUG: the last <n> bytes of the executable's code are outside the reported image
```

## Environment

- `sentry-debug-images` 0.49.6, `sentry-core` 0.49.6
- `findshlibs` 0.10.2
- OS: Windows
