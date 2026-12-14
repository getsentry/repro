# Reproduction for sentry-rust#1458

**Issue:** https://github.com/getsentry/sentry-rust/issues/1458
**Related:** https://github.com/getsentry/sentry/issues/46435

## Description

Sends a `tracing::error!` event to Sentry the same way Symbolicator does:

- a deep async call chain on a multi-threaded tokio runtime (`tokio_metrics` task monitor, `bind_hub`, `tokio::time::timeout`, `.instrument()` spans, a custom measuring future)
- Symbolicator's JSON tracing subscriber with the sentry layers and an `EnvFilter`
- `attach_stacktrace = true`, Symbolicator's sentry features, and Symbolicator's release profile

The SDK resolves inline frames on the client and sends one frame per inlined function, all with the same `instruction_addr`. With debug files uploaded, Sentry symbolicates the event again and expands each of those frames into the full inline chain, so a physical frame with N inlined functions becomes N² frames (getsentry/sentry#46435). The stack then exceeds the 250-frame limit, which keeps only the 50 oldest and 200 newest frames.

The sentry version is selected with a Cargo feature. Each version sends the event with release `repro-1458@sentry-<version>`.

## Steps to Reproduce

Run on Linux. On macOS, Sentry's default stack trace rules mark every frame from a binary under `/Users/` as in-app, which hides the in-app result.

For each version, build, upload the debug files, then send the event:

```bash
export SENTRY_DSN=<your DSN>

cargo build --release --no-default-features --features sentry_0_45   # or sentry_0_46, or no features for 0.49.6
sentry-cli debug-files upload --org <org> --project <project> target/release/repro_1458
cargo run --release --no-default-features --features sentry_0_45
```

Each run prints the ID of the event it sent. Upload the debug files again after each build, because each build produces a different binary.

## Expected Behavior

The stored stack trace keeps the `repro_1458` frames (`fetch_minified_and_sourcemap`, `get_module`, `symbolicate_js_frame`, ...).

## Actual Behavior

With sentry 0.49.6, the SDK sends 101 frames. After server-side expansion the stack has about 1,450 frames. The newest 200 are all `tracing_subscriber`, `sentry_tracing`, and `sentry_backtrace` frames (one physical frame with 14 inlined functions alone becomes 196 frames), so every `repro_1458` frame is dropped.

With sentry 0.45.0 and 0.46.0, the SDK frames at the top of the stack are shorter inline chains, and the `repro_1458` frames stay within the newest 200.

## Environment

- `sentry` 0.45.0, 0.46.0, 0.49.6 (Symbolicator's feature set)
- `tracing` 0.1, `tracing-subscriber` 0.3 (`json`, `time`, `env-filter`), `tokio` 1, `tokio-metrics` 0.4
- Linux, release build (`debug = 1`, `codegen-units = 1`, thin LTO)
