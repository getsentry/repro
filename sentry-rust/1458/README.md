# Reproduction for sentry-rust#1458

**Issue:** https://github.com/getsentry/sentry-rust/issues/1458

## Description

Sends a `tracing::error!` event to Sentry through the sentry `tracing` integration, with `attach_stacktrace = true` and no `in_app_include`. The sentry features, tracing layers, and release profile match Symbolicator. The sentry version is selected with a Cargo feature, and each version sends the event with its own release, `repro-1458@sentry-<version>`.

## Steps to Reproduce

Run each version against a Sentry project:

```bash
export SENTRY_DSN=<your DSN>
cargo run --release --no-default-features --features sentry_0_45   # 0.45.0, before the regression
cargo run --release --no-default-features --features sentry_0_46   # 0.46.0, first affected version
cargo run --release                                                # 0.49.6 (default feature sentry_0_49)
```

Each run prints the ID of the event it sent. Open the events in Sentry and compare the issue culprit and the stack trace.

## Expected Behavior

The culprit and the top in-app frame are the call site, `repro_1458::leaf_report`. This is the case with sentry 0.45.0.

## Actual Behavior

With sentry 0.46.0 and 0.49.6, the culprit and the top in-app frame are a `tracing_subscriber` frame:

- 0.46.0: `<tracing_subscriber::layer::layered::Layered<sentry_tracing::layer::SentryLayer<…>, …>>::event`
- 0.49.6: `<tracing_subscriber::filter::layer_filters::Filtered<sentry_tracing::layer::error::ErrorLayer, …>>::on_event::{closure#0}`

The versions likely group into different issues, because in-app frames take part in grouping.

## Environment

- `sentry` 0.45.0, 0.46.0, 0.49.6 (Symbolicator's feature set)
- `tracing` 0.1, `tracing-subscriber` 0.3, `tokio` 1
- Linux, release build (`debug = 1`, `codegen-units = 1`, thin LTO)
