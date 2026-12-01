#!/usr/bin/env bash
# Builds and runs all days, prints the timing trees and regenerates README.md.
# All arguments are forwarded to the runner, e.g. `./run-all.sh --runs 5` or `./run-all.sh 3 5`.
set -euo pipefail
cd "$(dirname "$0")"
exec cargo run -q -p runner --release -- "$@"
