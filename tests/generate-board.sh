#!/usr/bin/env sh
set -eu

root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
tmp=$(realpath "$(mktemp -d)")
trap 'rm -rf "$tmp"' EXIT HUP INT TERM
# Assemble: a disposable board-only checkout, with no Smart Keymap dependency.
project="$tmp/project"
mkdir -p "$project/scripts"
cp "$root/scripts/generate-board" "$root/scripts/resolve-config" "$project/scripts/"
cp -R "$root/ncl" "$project/ncl"
generate="$project/scripts/generate-board"
board="$project/ncl/boards/ch32x-48.ncl"
unset SMART_KEYMAP_BOARD_PATH

# Act and assert: included boards generate without a dependency checkout.
test "$("$generate" ch32x-48 "$tmp/board.rs")" = ch32x035f7p6
test "$("$generate" ch32x-48/rev2025.2 "$tmp/board2025.2.rs")" = ch32x035c8t6
test "$("$generate" ch32x-60-improved "$tmp/board60.rs")" = ch32x035c8t6
test "$("$generate" ch32x-75 "$tmp/board75.rs")" = ch32x035c8t6
cp "$tmp/board.rs" "$tmp/expected.rs"

# Assemble: variants with invalid pins, matrix shape, and key mapping.
sed 's/p.B1, p.A6/p.A6, p.A6/' "$board" > "$tmp/duplicate.ncl"
sed 's/p.B1, p.A6/p.C16, p.A6/' "$board" > "$tmp/usb.ncl"
sed 's/key_count = 48/key_count = 0/' "$board" > "$tmp/empty.ncl"
sed 's/"row_to_col"/"unsupported"/' "$board" > "$tmp/direction.ncl"
sed "s/'Key rowwise_index/'Key 0/" "$board" > "$tmp/coverage.ncl"
sed 's/disable_swd = true,/disable_swd = true, split.enabled = true,/' "$board" > "$tmp/split.ncl"

# Act and assert: reject invalid configurations without replacing the last output.
reject_board() {
    invalid=$1
    message=$2
    if "$generate" "$tmp/$invalid.ncl" "$tmp/board.rs" > "$tmp/log" 2>&1; then
        printf 'Unexpected valid board: %s\n' "$invalid" >&2
        exit 1
    fi
    grep -q "$message" "$tmp/log"
    cmp "$tmp/board.rs" "$tmp/expected.rs"
}

reject_board duplicate 'assigns a GPIO pin more than once'
reject_board usb 'reserved for USB'
reject_board empty 'nonempty matrix and key count representable by i16 indices'
reject_board direction 'Unsupported matrix implementation'
reject_board coverage 'map every logical key index exactly once'
reject_board split 'Split matrix transport is not supported'
