# Reproduction for sentry-rust#1458

**Issue:** https://github.com/getsentry/sentry-rust/issues/1458

## Description

A `tracing::error!` is captured by `ErrorLayer` with `attach_stacktrace(true)` and no `in_app_include`. The SDK options, sentry features, tracing layers, and release profile match Symbolicator. Events stay in an in-memory transport, and nothing is sent.

## Steps to Reproduce

```bash
cargo run --release
```

The program exits with 1 when the bug reproduces.

## Expected Behavior

The top in-app frame is the call site, `repro_1458::leaf_report`. This is the case on sentry 0.45.0 and earlier.

## Actual Behavior

Since sentry 0.46.0, the top in-app frame is a `tracing_subscriber` frame:

```
newest in-app frames (87 frames total):
  <tracing_subscriber::filter::layer_filters::Filtered<sentry_tracing::layer::error::ErrorLayer, tracing_core::metadata::L…
  ...
BUG: top in-app frame is `<tracing_subscriber::filter::layer_filters::Filtered<sentry_tracing::layer::error::ErrorLayer, …`, expected `repro_1458::leaf_report`
```

Adding `.in_app_include(["repro_1458"])` to the client options makes the program exit with 0.

## Environment

- `sentry` 0.49.6 (Symbolicator's feature set)
- `tracing` 0.1, `tracing-subscriber` 0.3, `tokio` 1
- Linux, release build (`debug = 1`, `codegen-units = 1`, thin LTO)
