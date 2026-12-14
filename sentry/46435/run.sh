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

cargo build --release

# On macOS, Cargo leaves the DWARF debug info (with the inline info) in the
# object files and creates no .dSYM, so the binary only has the symbol table.
os=$(uname)
if [ "$os" = Darwin ]; then
  dsymutil target/release/sentry-46435-repro
fi

sentry debug-files upload --include-sources --wait target/release

cargo run --release
