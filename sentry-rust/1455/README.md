# Reproduction for sentry-rust#1455

**Issue:** https://github.com/getsentry/sentry-rust/issues/1455

## Description

On Windows, `sentry-debug-images` reports each module's image as ending before the module's code does. Frames in the last part of the code are outside every image, so Sentry cannot symbolicate them.

The program puts one function at the end of the executable's code (in the `.text$zzz` section, which the MSVC linker places last), panics from it, and sends the panic to Sentry with the SDK's default integrations.

## Steps to Reproduce

On Windows (x64 or ARM64), with the MSVC Rust toolchain:

1. Build:
   ```bash
   cargo build
   ```
2. Upload `target/debug/sentry_1455_repro.pdb` and `target/debug/sentry-1455-repro.exe` to the Sentry project of the DSN in `src/main.rs`:
   ```bash
   sentry-cli debug-files upload --org <org> --project <project> target/debug
   ```
3. Move `target/debug/sentry_1455_repro.pdb` out of `target/debug`, so the SDK cannot resolve function names on the device and Sentry has to symbolicate the event.
4. Run:
   ```bash
   target/debug/sentry-1455-repro.exe
   ```
   The program prints the event ID and exits with 1 when the panicking function is outside the image the SDK reports for the executable.

## Expected Behavior

In Sentry, the `function_at_end_of_code` frame of the event is symbolicated like the other frames of the executable.

## Actual Behavior

The `function_at_end_of_code` frame is not symbolicated, because its address is not inside any image in the event's debug meta. The other frames of the executable are symbolicated.

## Environment

- `sentry` 0.49.6
- OS: Windows
