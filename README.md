# CH32X keyboard firmware

Wired USB firmware for CH32X035 keyboards, integrating the
[Smart Keymap](https://github.com/rgoulter/smart-keymap) engine with
[ch32-hal](https://github.com/rgoulter/ch32-rs--ch32-hal).
Both CH32X-48 board revisions have a 4 × 12 ortholinear layout.

- `rev1`: 7 × 7 electrical matrix, 48 populated switches.
- `rev2025-2`: 4 × 12 electrical matrix, CH32X035C8T6, row outputs and column inputs.
The HID-only build provides keyboard, mouse and consumer reports.
An optional CDC interface provides diagnostic counters alongside the HID interfaces.

## Build

Install Rust via rustup, Just, Nickel 1.17.0 and a host C linker (e.g. GCC).
The toolchain file pins the Rust nightly, both RISC-V targets, and LLVM tools.
From this repository:

```sh
just test
just build
just build-cdc
just build rev2025-2
just build-cdc rev2025-2
```

Without a board argument, the build targets rev 1.

The first build fetches the exact dependencies listed in `scripts/prepare-deps`
and generates a Smart Keymap static library; the firmware uses Cargo's lockfile.
Set `SMART_KEYMAP_CUSTOM_KEYMAP` to an absolute path to use a different
48-key Nickel keymap with the same electrical matrix.
The default is the pinned smart-keyboard-config ortho-4x12 keymap.
Keymap generation allows up to 300 seconds by default; set
`SMART_KEYMAP_NICKEL_TIMEOUT_SECS` to adjust this for slower hosts.
The build generates matrix routing, GPIO assignments and LED configuration
from the pinned Smart Keymap Nickel board definitions.
The board generator in `ncl/board-codegen.ncl` rejects duplicate GPIO assignments,
invalid key indices and unsupported split transport.

The generated ELF and binary images are under `target/flash/`:

- `ch32x-48-rev1-hid.bin` (USB c0de:caf5)
- `ch32x-48-rev1-cdc.bin` (USB c0de:caf6)
- `ch32x-48-rev2025-2-hid.bin` (USB c0de:caf5)
- `ch32x-48-rev2025-2-cdc.bin` (USB c0de:caf6)

`just check` runs formatting, host tests and both firmware profiles for each board.
CI invokes the same recipe.

For offline builds, set the dependency source variables
`CH32_HAL_SOURCE`, `SMART_KEYMAP_SOURCE` and
`SMART_KEYBOARD_CONFIG_SOURCE` to local repositories containing the pinned commits,
and set `CARGO_NET_OFFLINE=true` once Cargo's dependency cache is populated.

## Flash

Enter ROM ISP by holding SW1_1 (the first matrix position) while reconnecting USB,
or by invoking the keymap BOOT callback.
Use the existing smart-keyboard-config flashing recipe.
For example, from fish on the development computer:

```fish
cd ~/github/rgoulter/smart-keyboard-config
direnv exec . just wch-flash ~/github/rgoulter/ch32x-keyboard-firmware/target/flash/ch32x-48-rev1-hid.bin
```

Use the binary corresponding to the hardware's board revision.
Choose the CDC binary instead to enable diagnostics.
CDC is optional, and is intended for bench work rather than required for typing.

## Provenance and verification

The firmware starts from the synchronous USB keyboard experiment in the ch32-hal
fork, with the HAL pinned to `96c231361875790bf6aeb04f117b2aec967a3f2b`.
The small HAL patch includes the polled USB driver from commits `ea92b37`,
`3384b5c` and `efd3997`, pending independent upstream review.
It is applied only to a disposable dependency directory, not to the original HAL
checkout. The linker uses the HAL's CH32X035 memory region to enforce flash and
RAM placement.

The earlier bench revisions `553d647` (HID-only) and `3a28cc7` (CDC)
were hardware-tested on CH32X-48 rev 1.
The HID-only build was confirmed to type, handle tap-hold, consumer and mouse
reports and enter the bootloader. The CDC build was confirmed to type while
streaming counters; the full HID regression suite was not repeated in CDC mode.
Those tests used a prebuilt Smart Keymap archive.
The default build here regenerates the keymap from pinned source, so it is not
claimed to be identical to the tested image until the board is retested.

For reproducing the link against the previously tested archive, use
`just build-reference hid /absolute/path/to/keymap-lib` (or `cdc`).
The directory must contain `libsmart_keymap.a`.
The resulting image is written with a `-reference` suffix so it cannot overwrite
a source-built image.

The next hardware milestone is to flash the source-built HID image on each board and check
typing, tap-hold, consumer/mouse reports and BOOT, then repeat with CDC enabled.
The rev 2025.2 Rust build has not yet been tested on hardware.
