#!/usr/bin/env sh
set -eu

root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
tmp=$(realpath "$(mktemp -d)")
trap 'rm -rf "$tmp"' EXIT HUP INT TERM

# assemble: a disposable project with the actual flash entrypoint and fake hardware command.
mkdir -p "$tmp/scripts" "$tmp/target/flash" "$tmp/config" "$tmp/bin" "$tmp/boards" "$tmp/keymaps"
cp "$root/justfile" "$tmp/justfile"
cp "$root/scripts/flash-existing" "$root/scripts/resolve-config" "$tmp/scripts/"
touch "$tmp/boards/board.ncl" "$tmp/keymaps/layout.ncl"
export SMART_KEYMAP_BOARD_PATH="$tmp/boards" SMART_KEYMAP_KEYMAP_PATH="$tmp/keymaps"
export SMART_KEYBOARD_CONFIG_FLASH_DIR="$tmp/config" FLASH_LOG="$tmp/flash.log"
export SMART_KEYMAP_CUSTOM_KEYMAP=layout
cd "$tmp"
cat > "$tmp/bin/direnv" <<'FAKE'
#!/usr/bin/env sh
printf '%s\n' "$PWD" "$@" > "$FLASH_LOG"
FAKE
chmod +x "$tmp/bin/direnv"
export PATH="$tmp/bin:$PATH"
image="$tmp/target/flash/board-layout-hid"
printf 'firmware' > "$image.bin"
shasum -a 256 "$image.bin" > "$image.sha256"

# act and assert: the public recipe requires both selectors, even with a keymap default.
for argc in 0 1; do
    set --
    if [ "$argc" -eq 1 ]; then
        set -- board
    fi
    if just flash "$@" > "$tmp/error.log" 2>&1; then
        printf 'Unexpected successful flash with %s selector(s)\n' "$argc" >&2
        exit 1
    fi
    test ! -e "$FLASH_LOG"
    grep -q 'takes at least 2' "$tmp/error.log"
done

# act: flash the named verified artifact, defaulting only the profile to HID.
just flash board layout

# assert: exact physical invocation and no launch for a modified binary.
printf '%s\n' "$tmp/config" exec . just wch-flash "$image.bin" > "$tmp/expected.log"
cmp "$FLASH_LOG" "$tmp/expected.log"

# An explicit CDC profile selects its own binary.
cdc="$tmp/target/flash/board-layout-cdc"
printf 'cdc firmware' > "$cdc.bin"
shasum -a 256 "$cdc.bin" > "$cdc.sha256"
just flash board layout cdc
printf '%s\n' "$tmp/config" exec . just wch-flash "$cdc.bin" > "$tmp/expected.log"
cmp "$FLASH_LOG" "$tmp/expected.log"

rm "$FLASH_LOG"
printf 'changed' > "$image.bin"
if just flash board layout hid > "$tmp/error.log" 2>&1; then
    printf 'Unexpected successful flash of modified firmware\n' >&2
    exit 1
fi
test ! -e "$FLASH_LOG"
grep -q 'checksum mismatch' "$tmp/error.log"
