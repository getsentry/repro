# Reproduction for sentry#46435

**Issue:** https://github.com/getsentry/sentry/issues/46435

## Description

The Rust SDK resolves inline frames on the client: one physical frame with N
inlined functions becomes N frames that all have the same `instruction_addr`.
Symbolicator then symbolicates each of those N frames again and expands each
into the full inline chain, so Sentry shows N * N frames. The extra frames
also produce call relationships that do not exist in the code.

`src/main.rs` has an inline chain: `entry` (not inlined) calls `inline_a` ->
`inline_b` -> `inline_c` -> `inline_d`, all `#[inline(always)]`, and
`inline_d` panics. In a release build with debug info, these five functions
share one instruction address.

## Steps to Reproduce

Requires the `sentry` CLI, logged in with access to the project of the DSN in
`run.sh` (`sentry debug-files upload` derives the org and project from it).

```bash
./run.sh
```

The script runs `cargo build --release`, uploads the binary's debug file with
`sentry debug-files upload --include-sources --wait`, and then runs
`cargo run --release`. The upload must finish before the event is sent,
because Sentry symbolicates events on ingest.

Before sending, the binary prints the frames the SDK sends, grouped by
instruction address, and the frame count expected after server-side
expansion.

## Expected Behavior

The panic frame in Sentry shows the five functions once, in order:
`entry` -> `inline_a` -> `inline_b` -> `inline_c` -> `inline_d`.

## Actual Behavior

The SDK already sends five frames with the same address:

```
SDK sends 39 frames:
  0x55aca14ac53f: 5 frames share this address:
    sentry_46435_repro::entry
    sentry_46435_repro::inline_a
    sentry_46435_repro::inline_b
    sentry_46435_repro::inline_c
    sentry_46435_repro::inline_d
  ...
Expected frame count after server-side symbolication: 177 (N frames per address become N * N)
```

Per the issue, Sentry then expands each of the five frames into the five-function chain
again: 25 frames for this address, with sequences such as `inline_d` followed
by `entry`. The same happens to the std and sentry frames that share an
address, so the event grows from 39 frames to about 177.

## Environment

- sentry: 0.49.6
- rustc: 1.100.1
- OS: Linux x86_64
