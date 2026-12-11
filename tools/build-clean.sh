#!/usr/bin/env bash
# One deterministic SDK build: drop the probe lock first so both builds resolve
# the same dependency set from the pinned SDK. Run only through build-slot.sh.
set -euo pipefail
rm -f Cargo.lock
exec cargo horizon-mod build
