#!/bin/sh
# Build the repro, upload its debug files to Sentry, then run it.
#
# The upload has to finish before the event arrives: Sentry symbolicates
# events on ingest.
set -eu
dir=$(dirname "$0")
cd "$dir"

# `sentry debug-files upload` derives the org and project from the DSN.
export SENTRY_DSN="https://02d146c6dd150714d1f7ec254c2f0016@o447951.ingest.us.sentry.io/4506139505131520"
bin=target/release/sentry-46435-repro

cargo build --release

# On macOS, the DWARF debug info (with the inline info) is in a .dSYM bundle
# next to the binary; the binary itself only has the symbol table.
if [ -d "$bin.dSYM" ]; then
  sentry debug-files upload --include-sources --wait "$bin" "$bin.dSYM"
else
  sentry debug-files upload --include-sources --wait "$bin"
fi

cargo run --release
