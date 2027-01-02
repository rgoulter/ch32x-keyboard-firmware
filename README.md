# CH32X keyboard firmware

USB HID keyboard firmware for CH32X035 keyboards,
 integrating the [Smart Keymap](https://github.com/rgoulter/smart-keymap) engine
 with [ch32-hal](https://github.com/rgoulter/ch32-rs--ch32-hal).

## Keyboards

CH32X keyboard designs from [Keyboard Labs](https://github.com/rgoulter/keyboard-labs):

[CH32X-48](https://github.com/rgoulter/keyboard-labs#ch32x-48-low-budget-pcba-in-bm40jj40-form-factor), a low-budget 4 × 12 ortholinear keyboard.

<img src="https://raw.githubusercontent.com/rgoulter/keyboard-labs/master/docs/images/keyboards/ch32x-48/ch32x-48.JPG" alt="CH32X-48" width="600" />

[CH32X-60 Improved](https://github.com/rgoulter/keyboard-labs#ch32x-60-improved-ch32x-60-improved-ansi-60-keyboard), an ANSI 60% keyboard with six thumb keys.

<img src="https://raw.githubusercontent.com/rgoulter/keyboard-labs/master/docs/images/keyboards/ch32x-60-improved/keyboard-ch32x-60-improved-2026.1-top.jpg" alt="CH32X-60 Improved" width="600" />

[CH32X-75-LPR](https://github.com/rgoulter/keyboard-labs#ch32x-75-lpr-low-budget-pcba-with-low-profile-redragon-switches), a 5 × 15 ortholinear keyboard with low-profile Redragon switches.

<img src="https://raw.githubusercontent.com/rgoulter/keyboard-labs/master/docs/images/keyboards/ch32x-75-lpr/ch32x-75.JPG" alt="CH32X-75-LPR" width="600" />

[CH32X-36](https://github.com/rgoulter/keyboard-labs#ch32x-36-low-budget-36-key-split-keyboard-with-smt-components), a 36-key split keyboard (not yet supported by this firmware).

<img src="https://raw.githubusercontent.com/rgoulter/keyboard-labs/master/docs/images/keyboards/ch32x-36/ch32x-36.JPG" alt="CH32X-36" width="600" />

## Build

Initialize the Smart Keymap submodule and enter the development environment with [devenv](https://devenv.sh/).

```sh
git submodule update --init
devenv shell
just build ch32x-48 ortho-4x12-qwerty
```

Use `just build BOARD KEYMAP` to build USB HID firmware,
 or `just build-cdc BOARD KEYMAP` to include a [CDC diagnostic interface](docs/usb-diagnostics.md).
Run `just check` to format-check, test and cross-build both USB variants for the included boards.

For offline builds and linking a prebuilt Smart Keymap library, see [development notes](docs/development.md).

### Boards and keymaps

The board definitions in [`ncl/boards/`](ncl/boards/) describe the MCU,
 matrix, GPIO pins and mapping from switch positions to logical key indices.
Simple QWERTY example keymaps are included in [`ncl/keymaps/`](ncl/keymaps/).
[Smart Keyboard Config](https://github.com/rgoulter/smart-keyboard-config) is an example of a
 separate configuration repository that consumes this firmware.

- `ch32x-48`: TSSOP-20, 7 × 7 electrical matrix, 4 × 12 ortholinear layout; `ortho-4x12-qwerty`.
- `ch32x-48/rev2025.2`: LQFP-48, CH32X035C8T6, 4 × 12 ortholinear matrix; `ortho-4x12-qwerty`.
- `ch32x-60-improved`: CH32X035C8T6, 66-key ANSI layout with six thumb keys;
   `ansi-66-qwerty`.
- `ch32x-75`: CH32X035C8T6, 5 × 15 ortholinear matrix; `ortho-5x15-qwerty`.

The CH32X-60 Improved and CH32X-75 board definitions are not yet hardware-tested.
Without arguments, `just build` uses `ch32x-48` and `ortho-4x12-qwerty`.
Hold the fourth key on the bottom row for the number/function layer.

Set `SMART_KEYMAP_BOARD_PATH` and `SMART_KEYMAP_KEYMAP_PATH`
 to colon-separated directories to search before the included boards and example keymaps.
A board identifier such as `ch32x-48/rev2025.2` resolves to
 `ch32x-48/rev2025.2.ncl` or `ch32x-48/rev2025.2/board.ncl`;
 a keymap identifier such as `ortho-4x12` resolves to `ortho-4x12.ncl` or `ortho-4x12/keymap.ncl`.
Rust keymap files are also supported.
Choose a keymap with the same number of logical keys as the board.
Absolute paths or paths starting with `./` or `../` select a particular file directly.
For example, a separate keyboard configuration checkout can provide its own layout:

```sh
just build ch32x-48 /path/to/smart-keyboard-config/keymaps/ortho-4x12/keymap.ncl
```

Each build produces an ELF file, binary, SHA-256 checksum and build information in `target/flash/`,
 named after the board, keymap and USB variant.
Slashes in identifiers are replaced with hyphens; explicit filenames use the stem
 (or parent directory for `board.ncl`, `keymap.ncl` and `keymap.rs`).

## Flash

Enter the ROM bootloader using the keymap's BOOT action (if provided),
 or hold SW1_1 while reconnecting USB on the included boards.
Flash the binary for your board using [wchisp](https://github.com/ch32-rs/wchisp), for example:

```sh
wchisp flash target/flash/ch32x-48-ortho-4x12-qwerty-hid.bin
```

If you use the [smart-keyboard-config](https://github.com/rgoulter/smart-keyboard-config)
 flashing workflow, `just flash BOARD KEYMAP` verifies the checksum before invoking its `wch-flash` recipe.
This optional recipe uses direnv in that checkout;
 set `SMART_KEYBOARD_CONFIG_FLASH_DIR` if the checkout is not at `~/github/rgoulter/smart-keyboard-config`.

## Limitations

Rapid multi-key typing can hang the firmware.
A similar hang occurs with the C firmware.
Disconnect and reconnect USB to recover.

Keyboard, mouse and consumer reports are supported;
 horizontal mouse scrolling and custom Smart Keymap codes are not exposed.

## License

Licensed under either [MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE) at your option.
