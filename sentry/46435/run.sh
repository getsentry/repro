#!/usr/bin/env bash
# Build the repro, upload its debug file to Sentry, then run it.
#
# The upload has to finish before the event arrives: Sentry symbolicates
# events on ingest.
set -euo pipefail
cd "$(dirname "$0")"

# `sentry debug-files upload` derives the org and project from the DSN.
export SENTRY_DSN="https://02d146c6dd150714d1f7ec254c2f0016@o447951.ingest.us.sentry.io/4506139505131520"

cargo build --release
sentry debug-files upload --include-sources --wait target/release/sentry-46435-repro
cargo run --release
