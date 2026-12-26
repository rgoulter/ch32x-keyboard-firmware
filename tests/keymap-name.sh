#!/usr/bin/env sh
set -eu

root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT HUP INT TERM

# assemble: both the conventional directory layout and standalone keymap files.
mkdir "$tmp/layout" "$tmp/bad name"
touch "$tmp/layout/keymap.ncl" "$tmp/alternate.ncl" "$tmp/layout/keymap.rs" "$tmp/bad name/keymap.ncl" "$tmp/unsupported.txt"

# act and assert: names identify the selected layout.
test "$("$root/scripts/keymap-name" "$tmp/layout/keymap.ncl")" = layout
test "$("$root/scripts/keymap-name" "$tmp/layout/keymap.rs")" = layout
test "$("$root/scripts/keymap-name" "$tmp/alternate.ncl")" = alternate

# Reject missing, unsupported and ambiguous artifact names.
for input in "$tmp/missing.ncl" "$tmp/bad name/keymap.ncl" "$tmp/unsupported.txt"; do
    if "$root/scripts/keymap-name" "$input" >/dev/null 2>&1; then
        printf 'Unexpected valid keymap: %s\n' "$input" >&2
        exit 1
    fi
done
