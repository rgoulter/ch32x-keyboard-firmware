#!/usr/bin/env sh
set -eu

root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
tmp=$(realpath "$(mktemp -d)")
trap 'rm -rf "$tmp"' EXIT HUP INT TERM
board="$root/.deps/smart-keymap/firmware/ch32x035-usb-device-compositekm-c/ncl/boards/ch32x-48.ncl"

# Assemble: a valid board and variants with overlapping or USB-reserved GPIOs.
"$root/scripts/generate-board" "$board" "$tmp/board.rs" >/dev/null
cp "$tmp/board.rs" "$tmp/expected.rs"
sed 's/p.B1, p.A6/p.A6, p.A6/' "$board" > "$tmp/duplicate.ncl"
sed 's/p.B1, p.A6/p.C16, p.A6/' "$board" > "$tmp/usb.ncl"

# Act and assert: reject invalid configurations without replacing the last output.
for invalid in duplicate usb; do
    if "$root/scripts/generate-board" "$tmp/$invalid.ncl" "$tmp/board.rs" > "$tmp/log" 2>&1; then
        printf 'Unexpected valid board: %s\n' "$invalid" >&2
        exit 1
    fi
    cmp "$tmp/board.rs" "$tmp/expected.rs"
done
grep -q 'reserved for USB' "$tmp/log"
