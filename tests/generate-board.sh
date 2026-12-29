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

# Assemble: variants with overlapping or USB-reserved GPIOs.
sed 's/p.B1, p.A6/p.A6, p.A6/' "$board" > "$tmp/duplicate.ncl"
sed 's/p.B1, p.A6/p.C16, p.A6/' "$board" > "$tmp/usb.ncl"

# Act and assert: reject invalid configurations without replacing the last output.
for invalid in duplicate usb; do
    if "$generate" "$tmp/$invalid.ncl" "$tmp/board.rs" > "$tmp/log" 2>&1; then
        printf 'Unexpected valid board: %s\n' "$invalid" >&2
        exit 1
    fi
    cmp "$tmp/board.rs" "$tmp/expected.rs"
done
grep -q 'reserved for USB' "$tmp/log"
