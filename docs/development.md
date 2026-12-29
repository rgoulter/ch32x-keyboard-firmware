# Development notes

## Dependencies

The firmware uses the CH32X HAL's memory layout and the Smart Keymap static library.
`scripts/prepare-deps` fetches pinned commits in `.deps/`;
 local board definitions are in `ncl/boards/`.

Set `CH32_HAL_SOURCE`, `SMART_KEYMAP_SOURCE` and `SMART_KEYBOARD_CONFIG_SOURCE`
 to local repositories containing the pinned commits for offline builds.
Set `CARGO_NET_OFFLINE=true` once the Cargo cache is populated.

Keymap generation uses a timeout of 300 seconds by default;
 set `SMART_KEYMAP_NICKEL_TIMEOUT_SECS` to increase it.

## Verify

Run `just check` to format-check, run host tests, and cross-build the HID and CDC variants for both included boards.
On hardware, check ordinary typing, tap-hold, chords, mouse and consumer reports,
 both methods of entering ROM ISP, and concurrent typing and CDC diagnostics.

## Link a prebuilt keymap

To build firmware against an existing Smart Keymap archive:

```sh
just build-reference hid /absolute/path/to/keymap-lib ch32x-48
```

Use a directory containing `libsmart_keymap.a`, built for `riscv32imac-unknown-none-elf`.
The binary has a `-reference` suffix to distinguish it from a source-built image.
