#!/usr/bin/env sh
set -eu

root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
resolve="$root/scripts/resolve-config"
tmp=$(realpath "$(mktemp -d)")
trap 'rm -rf "$tmp"' EXIT HUP INT TERM

# assemble: two userspace directories; the first shadows the second.
mkdir -p "$tmp/first/board" "$tmp/first/layout" "$tmp/second/board" "$tmp/second/layout"
touch "$tmp/first/board/rev2025.2.ncl" "$tmp/second/board/rev2025.2.ncl"
touch "$tmp/first/layout/keymap.ncl" "$tmp/second/layout/keymap.ncl"
touch "$tmp/second/alternate.ncl" "$tmp/second/custom.rs"
export SMART_KEYMAP_BOARD_PATH="$tmp/first:$tmp/second"
export SMART_KEYMAP_KEYMAP_PATH="$tmp/first:$tmp/second"

# act and assert: aliases resolve in order, nested board names remain readable,
# and explicit filenames select their exact path.
test "$("$resolve" board board/rev2025.2)" = "$tmp/first/board/rev2025.2.ncl"
test "$("$resolve" board board/rev2025.2 name)" = board-rev2025.2
test "$("$resolve" keymap layout)" = "$tmp/first/layout/keymap.ncl"
test "$("$resolve" keymap alternate)" = "$tmp/second/alternate.ncl"
test "$("$resolve" keymap custom)" = "$tmp/second/custom.rs"
test "$("$resolve" keymap "$tmp/second/layout/keymap.ncl")" = "$tmp/second/layout/keymap.ncl"
test "$("$resolve" keymap "$tmp/second/layout/keymap.ncl" name)" = layout

# Missing definitions/defaults must fail, rather than silently picking an image.
for selector in "$tmp/missing.ncl" nonexistent; do
    if "$resolve" keymap "$selector" >/dev/null 2>&1; then
        printf 'Unexpected valid keymap: %s\n' "$selector" >&2
        exit 1
    fi
done

# The included firmware boards resolve from this repository, independently
# of the Smart Keymap dependency checkout.
unset SMART_KEYMAP_BOARD_PATH
test "$("$resolve" board ch32x-48)" = "$(realpath "$root/ncl/boards/ch32x-48.ncl")"
test "$("$resolve" board ch32x-48/rev2025.2)" = "$(realpath "$root/ncl/boards/ch32x-48/rev2025.2.ncl")"
test "$("$resolve" board ch32x-48/rev2025.2 name)" = ch32x-48-rev2025.2

# All example keymaps resolve from this repository. External paths still
# take precedence over names that are also bundled here.
unset SMART_KEYMAP_KEYMAP_PATH
for keymap in ortho-4x12-qwerty ansi-66-qwerty ortho-5x15-qwerty; do
    test "$("$resolve" keymap "$keymap")" = "$(realpath "$root/ncl/keymaps/$keymap.ncl")"
done
touch "$tmp/first/ortho-4x12-qwerty.ncl"
test "$(
    SMART_KEYMAP_KEYMAP_PATH="$tmp/first" "$resolve" keymap ortho-4x12-qwerty
)" = "$tmp/first/ortho-4x12-qwerty.ncl"

# Compare the compiled keymap size with each corresponding board's logical
# key count (not the electrical matrix dimensions).
check_example() {
    board_file=$("$resolve" board "$1")
    keymap_file=$("$resolve" keymap "$2")
    board_count=$(nickel export --field board.matrix.key_count --import-path "$root/ncl" "$root/ncl/board-codegen.ncl" "$board_file")
    keymap_count=$(nickel export --field key_count --import-path "$root/submodules/smart-keymap/ncl" \
        keymap-codegen.ncl keymap-ncl-to-json.ncl "$root/tests/keymap-count.ncl" "$keymap_file")
    test "$board_count" = "$keymap_count" || {
        printf '%s: board has %s keys, keymap has %s\n' "$1" "$board_count" "$keymap_count" >&2
        exit 1
    }
}
check_example ch32x-48 ortho-4x12-qwerty
check_example ch32x-48/rev2025.2 ortho-4x12-qwerty
check_example ch32x-60-improved ansi-66-qwerty
check_example ch32x-75 ortho-5x15-qwerty
