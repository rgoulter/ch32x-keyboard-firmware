# Development notes

## Dependencies

Cargo fetches the pinned ch32-hal revision.
A Git submodule pins Smart Keymap;
 initialize it with `git submodule update --init`.
The included example keymaps require no other configuration repository.
Set `CARGO_NET_OFFLINE=true` once the Cargo cache and submodules are populated.

For local HAL development, temporarily add a patch to `.cargo/config.toml`:

```toml
[patch."https://github.com/rgoulter/ch32-rs--ch32-hal.git"]
ch32-hal = { path = "/absolute/path/to/ch32-hal" }
```

Run `cargo update -p ch32-hal` to resolve the local override.
Restore the configuration and lockfile before committing unrelated firmware changes.

Keymap generation uses a timeout of 300 seconds by default;
 set `SMART_KEYMAP_NICKEL_TIMEOUT_SECS` to increase it.

## Verify

Run `just check` to format-check, run host tests, and cross-build the HID and CDC variants for the included boards.
On hardware, check ordinary typing, tap-hold, chords, mouse and consumer reports,
 both methods of entering ROM ISP, and concurrent typing and CDC diagnostics.

## Link a prebuilt keymap

To build firmware against an existing Smart Keymap archive:

```sh
just build-reference hid /absolute/path/to/keymap-lib ch32x-48
```

Use a directory containing `libsmart_keymap.a`, built for `riscv32imac-unknown-none-elf`.
The binary has a `-reference` suffix to distinguish it from a source-built image.
