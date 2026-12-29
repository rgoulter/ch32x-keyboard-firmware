# CH32X keyboard firmware

Wired USB firmware for CH32X035 keyboards, integrating the
[Smart Keymap](https://github.com/rgoulter/smart-keymap) engine with
[ch32-hal](https://github.com/rgoulter/ch32-rs--ch32-hal).
Both CH32X-48 board revisions have a 4 × 12 ortholinear layout.

- `ch32x-48`: TSSOP-20, 7 × 7 electrical matrix, 48 populated switches.
- `ch32x-48/rev2025.2`: LQFP-48, 4 × 12 electrical matrix, CH32X035C8T6.

The HID-only build provides keyboard, mouse and consumer reports.
Horizontal mouse scrolling and custom Smart Keymap codes are not exposed.
The USB IDs below are experimental bench IDs, not allocated product identifiers.
An optional CDC interface provides diagnostic counters alongside the HID interfaces.

## Build

Install Rust via rustup, Just, Nickel 1.17.0 and a host C linker (e.g. GCC).
The toolchain file pins the Rust nightly, both RISC-V targets, and LLVM tools.
The Smart Keymap archive uses riscv32imac, matching the bench-tested library,
while the firmware uses riscv32imc.
Use the Just recipes rather than invoking Cargo directly: they generate the board
module and keymap archive and select the MCU feature.
From this repository:

```sh
just test
just build
just build-cdc
just build ch32x-48/rev2025.2 ortho-4x12
just build-cdc ch32x-48/rev2025.2 ortho-4x12
```

Without arguments, the build targets `ch32x-48` and `ortho-4x12`.

The first build fetches the exact dependencies listed in `scripts/prepare-deps`
and generates a Smart Keymap static library; the firmware uses Cargo's lockfile.
Pass a 48-key Nickel keymap as the second argument, for example:

```sh
just build ch32x-48/rev2025.2 /absolute/path/to/keymap.ncl
```

The `SMART_KEYMAP_CUSTOM_KEYMAP` environment variable can still override
the default. Use a keymap matching the board's logical key count.
The default is the pinned smart-keyboard-config ortho-4x12 keymap.

### Configuration search paths

Board and keymap identifiers use the same resolution rules.
Set `SMART_KEYMAP_BOARD_PATH` and `SMART_KEYMAP_KEYMAP_PATH` to
colon-separated directories; earlier entries take precedence.
The pinned Smart Keymap board directory and smart-keyboard-config keymap
directory are searched last, respectively.

An identifier such as `ch32x-48/rev2025.2` searches for
`ch32x-48/rev2025.2.ncl` or `ch32x-48/rev2025.2/board.ncl`.
A keymap identifier such as `ortho-4x12` searches for `ortho-4x12.ncl`
or `ortho-4x12/keymap.ncl` (Rust keymaps are also accepted).
An absolute filename or explicit relative filename beginning with `./` or `../`
bypasses search.

Board definitions provide `board.mcu` as the ch32-hal chip feature,
for example `"ch32x035c8t6"`.
Cargo selects the MCU from the board definition, independently of its filename.
Custom boards must use a supported CH32X target and a supported matrix configuration.
Keymap generation allows up to 300 seconds by default; set
`SMART_KEYMAP_NICKEL_TIMEOUT_SECS` to adjust this for slower hosts.
The build generates matrix routing, GPIO assignments and LED configuration
from the pinned Smart Keymap Nickel board definitions.
The board generator in `ncl/board-codegen.ncl` rejects duplicate GPIO assignments,
invalid key indices and unsupported split transport.

The generated ELF and binary images are under `target/flash/`:

- `ch32x-48-ortho-4x12-hid.bin` (USB c0de:caf5)
- `ch32x-48-ortho-4x12-cdc.bin` (USB c0de:caf6)
- `ch32x-48-rev2025.2-ortho-4x12-hid.bin` (USB c0de:caf5)
- `ch32x-48-rev2025.2-ortho-4x12-cdc.bin` (USB c0de:caf6)

Artifact names use the selected identifiers with slashes replaced by hyphens.
For explicit filenames they use the filename stem (or the containing directory
for `board.ncl`, `keymap.ncl` and `keymap.rs`).
Each build writes a SHA-256 checksum and build provenance next to the ELF and binary.
Rebuild after switching search paths or editing a definition.

`just check` runs formatting, host tests and both firmware profiles for each board.
CI invokes the same recipe.

For offline builds, set the dependency source variables
`CH32_HAL_SOURCE`, `SMART_KEYMAP_SOURCE` and
`SMART_KEYBOARD_CONFIG_SOURCE` to local repositories containing the pinned commits,
and set `CARGO_NET_OFFLINE=true` once Cargo's dependency cache is populated.

## Flash

Enter ROM ISP by holding SW1_1 (the first matrix position) while reconnecting USB,
or by invoking the keymap BOOT callback.
To flash an existing build via the smart-keyboard-config flashing recipe,
specify both the board and keymap explicitly.
Only the profile defaults to HID:

```sh
just flash ch32x-48/rev2025.2 ortho-4x12
just flash ch32x-48/rev2025.2 /absolute/path/to/keymap.ncl cdc
```

The flash recipe requires direnv and a smart-keyboard-config checkout with a working wch-flash recipe.
Set `SMART_KEYBOARD_CONFIG_FLASH_DIR` if the smart-keyboard-config checkout
is elsewhere. This recipe verifies the selected binary checksum, then uses its `wch-flash` command and does not build or
select a different image.

Use the binary corresponding to the hardware's board revision.
Choose the CDC binary instead to enable diagnostics.
CDC is optional and intended for bench work.

### USB diagnostics

The report queue preserves short key edges during ordinary endpoint backpressure.
If any HID endpoint stops accepting reports, the shared queue can fill,
pausing Smart Keymap ticks while matrix scans continue.
Sustained stalls may overflow the keymap input queue and lose events.
Independent endpoint queues and a defined overrun recovery policy are future work.

Open the CDC serial port with DTR asserted (for example, with `tio`).
Send one command per USB packet, optionally followed by a newline:

- `i`: protocol identity.
- `?`: hexadecimal scan ticks, ticks stalled by the report queue, and dropped diagnostic responses.
- `+` / `-`: enable or disable periodic status once per 1,000 scan ticks.

Diagnostic writes do not block typing. Periodic output stops when DTR is cleared.

## Provenance and verification

The firmware starts from the synchronous USB keyboard experiment in the ch32-hal
fork, now using the reviewed polled USB driver at
`8c1251a8cc3437944df0c03abd439734ab628a7f` on the fork's
`x035-upstream-usb-device` bookmark (upstream PR #346).
The checkout is unpatched and pinned to an exact commit, so the build does not
depend on that PR being merged.
Once upstream contains the driver, change the HAL source URL and revision in
`scripts/prepare-deps`, refresh the Cargo lockfile, and run `just check` followed
by the hardware regression tests.
The linker uses the HAL's CH32X035 memory region to enforce flash and RAM placement.

### Hardware verification

- CH32X-48 (7 × 7 matrix): earlier builds with a prebuilt Smart Keymap
  archive were tested for typing, tap-hold, consumer and mouse reports,
  bootloader entry, and concurrent CDC diagnostics.
  The current source-built images still need a full hardware retest.
- CH32X-48 rev 2025.2 (4 × 12 matrix): the source-built HID image was tested
  for typing, tap-hold, chords and both ways of entering ROM ISP.
  The CDC image also typed and streamed diagnostic counters.
- Both rev 2025.2 profiles can hang during rapid multi-key typing;
  the heartbeat LED stops and the host may repeat the last held key.
  A similar failure has been observed with the C firmware.
  The cause is not yet known; unplug and reconnect USB to recover.

For reproducing the link against the previously tested archive, use
`just build-reference hid /absolute/path/to/keymap-lib` (or `cdc`).
The directory must contain `libsmart_keymap.a`.
The resulting image is written with a `-reference` suffix so it cannot overwrite
a source-built image.

The pinned Smart Keymap checkout carries a temporary patch adding board MCU metadata
and the canonical `rev2025.2` definition.
Remove the patch when updating the pin to a revision containing that change.

## License

Licensed under either [MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE)
 at your option.
