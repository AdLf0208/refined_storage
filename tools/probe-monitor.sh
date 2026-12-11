#!/usr/bin/env bash
# Diagnostic: which /refinedstorage monitor forms does the shipped package accept?
set -u
PORT=$(cd "$(dirname "$0")/.." && pwd)
CTL=${CTL:?ctl}
GAME=${GAME:?game}
RES=${RES:?res}
TMP=${E2E_TMP:-/tmp/opencode}
SOCK=${SOCK:-$TMP/refinedstorage-probe.sock}
SCRATCH=$(mktemp -d "$TMP/refinedstorage-probe.XXXXXX")
export HORIZON_HOME=$SCRATCH/game HORIZON_LAUNCHER_HOME=$SCRATCH/launcher
export XDG_DATA_HOME=$SCRATCH/data XDG_CONFIG_HOME=$SCRATCH/config HORIZON_NO_AUDIO=1
mkdir -p "$(dirname "$SOCK")" "$XDG_CONFIG_HOME"
rm -f "$SOCK"
ctl() { "$CTL" --socket "$SOCK" "$@"; }
trap 'ctl quit >/dev/null 2>&1 || true; rm -rf "$SCRATCH"' EXIT
ctl launch --game "$GAME" --world ProbeWorld --seed 20261125 --creative --headless --wait --resources "$RES" >/dev/null
ctl wait 4 >/dev/null
for form in \
    'refinedstorage info 40 64 0' \
    'refinedstorage monitor 40 64 0' \
    'refinedstorage monitor 40 64 0 insert 5' \
    'refinedstorage monitor 40 64 0 info' \
    'refinedstorage monitor 40 64 0 extract one' \
    'refinedstorage monitor 40 64 0 extract' \
    'refinedstorage monitor 40 64 0 insert' \
    'refinedstorage monitor 40 64 0 5'; do
    ctl chat "/$form" >/dev/null
    ctl wait 3 >/dev/null
    line=$(ctl messages 3 | jq -r '.chat[]' 2>/dev/null | grep -m1 -E 'Refined Storage|Storage monitor|Incorrect argument|Unknown|Usage' || true)
    echo "PROBE $form -> ${line:-<none>}"
done
echo "EXIT:0"
