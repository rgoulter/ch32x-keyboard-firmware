#!/usr/bin/env sh
set -eu

root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
tmp=$(realpath "$(mktemp -d)")
trap 'rm -rf "$tmp"' EXIT HUP INT TERM

# assemble: a disposable project with the actual flash entrypoint and fake hardware command.
mkdir -p "$tmp/scripts" "$tmp/target/flash" "$tmp/bin" "$tmp/boards" "$tmp/keymaps"
cp "$root/justfile" "$tmp/justfile"
cp "$root/scripts/flash-existing" "$root/scripts/resolve-config" "$root/scripts/await-bootloader" "$tmp/scripts/"
touch "$tmp/boards/board.ncl" "$tmp/keymaps/layout.ncl"
export SMART_KEYMAP_BOARD_PATH="$tmp/boards" SMART_KEYMAP_KEYMAP_PATH="$tmp/keymaps"
export FLASH_LOG="$tmp/flash.log" BOOTLOADER_READY="$tmp/bootloader-ready"
export SMART_KEYMAP_CUSTOM_KEYMAP=layout
cd "$tmp"
cat > "$tmp/bin/wchisp" <<'FAKE'
#!/usr/bin/env sh
printf '%s\n' "$@" >> "$FLASH_LOG"
case "$1" in
    info)
        if [ ! -e "$BOOTLOADER_READY" ]; then
            touch "$BOOTLOADER_READY"
            exit 1
        fi
        ;;
    flash) test "$#" -eq 2 ;;
    *) exit 2 ;;
esac
FAKE
chmod +x "$tmp/bin/wchisp"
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

# assert: retry the bootloader probe and flash exactly the selected image.
printf '%s\n' info info flash "$image.bin" > "$tmp/expected.log"
cmp "$FLASH_LOG" "$tmp/expected.log"

# An explicit CDC profile selects its own binary.
cdc="$tmp/target/flash/board-layout-cdc"
printf 'cdc firmware' > "$cdc.bin"
shasum -a 256 "$cdc.bin" > "$cdc.sha256"
rm "$FLASH_LOG"
just flash board layout cdc
printf '%s\n' info flash "$cdc.bin" > "$tmp/expected.log"
cmp "$FLASH_LOG" "$tmp/expected.log"

rm "$FLASH_LOG"
printf 'changed' > "$image.bin"
if just flash board layout hid > "$tmp/error.log" 2>&1; then
    printf 'Unexpected successful flash of modified firmware\n' >&2
    exit 1
fi
test ! -e "$FLASH_LOG"
grep -q 'checksum mismatch' "$tmp/error.log"

# assemble: a valid image but an expired bootloader wait.
printf 'firmware' > "$image.bin"
cat > "$tmp/bin/timeout" <<'FAKE'
#!/usr/bin/env sh
test "$1" -eq 30 || exit 2
exit 124
FAKE
chmod +x "$tmp/bin/timeout"

# act and assert: a timeout must not invoke the flasher.
status=0
just flash board layout > "$tmp/error.log" 2>&1 || status=$?
test "$status" -eq 124
test ! -e "$FLASH_LOG"
