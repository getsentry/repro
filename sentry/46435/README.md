# Reproduction for sentry#46435

**Issue:** https://github.com/getsentry/sentry/issues/46435

## Description

The Rust SDK resolves inline frames on the client: one physical frame with N
inlined functions becomes N frames that all have the same `instruction_addr`.
Symbolicator then symbolicates each of those N frames again and expands each
into the full inline chain, so Sentry shows N * N frames. The extra frames
also produce call relationships that do not exist in the code.

`src/main.rs` has an inline chain: `main` calls `inline_a` -> `inline_b` ->
`inline_c` -> `inline_d`, all `#[inline(always)]`, and `inline_d` panics. In a
release build with debug info, these five functions share one instruction
address.

## Steps to Reproduce

Requires the `sentry` CLI, logged in with access to the project of the DSN in
`run.sh` (`sentry debug-files upload` derives the org and project from it).

```bash
./run.sh
```

The script runs `cargo build --release`, uploads the debug files in
`target/release` with `sentry debug-files upload --include-sources --wait`,
and then runs `cargo run --release`. The upload must finish before the event
is sent, because Sentry symbolicates events on ingest.

On macOS, the script runs `dsymutil` before the upload. Cargo leaves the DWARF
debug info in the object files and creates no `.dSYM`, so the binary alone
only has the symbol table, and Sentry would not expand inline frames.

## Expected Behavior

The panic frame in Sentry shows the five functions once, in order:
`main` -> `inline_a` -> `inline_b` -> `inline_c` -> `inline_d`.

## Actual Behavior

The SDK sends five frames with the same `instruction_addr`, one per function
in the chain. Per the issue, Sentry then expands each of the five frames into
the five-function chain again: 25 frames for this address, with sequences such
as `inline_d` followed by `main`. Other frames that share an address (std and
sentry internals) grow the same way.

## Environment

- sentry: 0.49.6
- rustc: 1.100.1
- OS: Linux x86_64
