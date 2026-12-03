# Reproduction for sentry-rust#1441

**Issue:** https://github.com/getsentry/sentry-rust/issues/1441

## Description

A Rust service in the middle of a distributed trace, set up as the `sentry-opentelemetry` docs describe: `SentryPropagator` as the global propagator and `SentrySpanProcessor` on the tracer provider. It receives a request with a `sentry-trace` header, extracts it with `opentelemetry-http`'s `HeaderExtractor`, starts a server span, and calls another service from a client span, injecting the trace with `HeaderInjector`.

The program keeps Sentry envelopes in memory and sends nothing.

## Steps to Reproduce

```bash
cargo run
```

The program exits with 1 when the bug reproduces.

## Expected Behavior

The outgoing `sentry-trace` header carries the incoming trace ID, `4bf92f3577b34da6a3ce929d0e0e4736`.

## Actual Behavior

The Sentry transaction joins the incoming trace, but the outgoing `sentry-trace` header carries a new, random trace ID:

```
incoming sentry-trace trace ID: 4bf92f3577b34da6a3ce929d0e0e4736
Sentry transaction trace ID:    4bf92f3577b34da6a3ce929d0e0e4736
outgoing sentry-trace header:   0ee7c0c5a66cbf05c47c91603579fe4f-b062007e139c7e3f-1
BUG: the outgoing header starts a new trace instead of continuing 4bf92f3577b34da6a3ce929d0e0e4736
```

## Environment

- `sentry` 0.49.6 (`opentelemetry` feature)
- `opentelemetry` 0.32, `opentelemetry_sdk` 0.32, `opentelemetry-http` 0.32
