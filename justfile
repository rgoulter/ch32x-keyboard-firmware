set shell := ["sh", "-eu", "-c"]

keymap := env_var_or_default("SMART_KEYMAP_CUSTOM_KEYMAP", "ortho-4x12")
keymap_lib := justfile_directory() + "/target/keymap/riscv32imac-unknown-none-elf/release"

default:
    @just --list

# Materialize the pinned HAL, Smart Keymap, and example configuration.
prepare:
    ./scripts/prepare-deps

# Host tests exercise matrix debounce, report queuing, and the CDC protocol.
test: prepare
    ./tests/resolve-config.sh
    ./tests/generate-board.sh
    mkdir -p target/host-tests
    ./scripts/generate-board "{{justfile_directory()}}/.deps/smart-keymap/firmware/ch32x035-usb-device-compositekm-c/ncl/boards/ch32x-48.ncl" target/boards/rev1.rs
    ./scripts/generate-board "{{justfile_directory()}}/.deps/smart-keymap/firmware/ch32x035-usb-device-compositekm-c/ncl/boards/ch32x-48/rev2025.2.ncl" target/boards/rev2025-2.rs
    BOARD_RS="{{justfile_directory()}}/target/boards/rev1.rs" rustc --edition 2021 --cfg 'feature="board-rev1"' --test tests/host.rs -o target/host-tests/keyboard-rev1
    target/host-tests/keyboard-rev1
    BOARD_RS="{{justfile_directory()}}/target/boards/rev2025-2.rs" rustc --edition 2021 --cfg 'feature="board-rev2025-2"' --test tests/host.rs -o target/host-tests/keyboard-rev2025-2
    target/host-tests/keyboard-rev2025-2

# Generate Smart Keymap for the configured 48-key layout.
keymap keymap_file=keymap: prepare
    keymap_path=$(./scripts/resolve-config keymap {{quote(keymap_file)}}); cd .deps/smart-keymap && SMART_KEYMAP_NICKEL_TIMEOUT_SECS="${SMART_KEYMAP_NICKEL_TIMEOUT_SECS:-300}" SMART_KEYMAP_CUSTOM_KEYMAP="$keymap_path" CARGO_TARGET_DIR="{{justfile_directory()}}/target/keymap" cargo build --locked --release -j1 --package smart_keymap --target riscv32imac-unknown-none-elf --no-default-features

# Build the HID-only firmware (keyboard, mouse, and consumer reports).
build board="ch32x-48" keymap_file=keymap: (keymap keymap_file)
    BOARD={{quote(board)}} KEYMAP_NAME=$(./scripts/resolve-config keymap {{quote(keymap_file)}} name) ./scripts/build-firmware hid "{{keymap_lib}}"

# Build the same firmware with opt-in USB CDC diagnostics.
build-cdc board="ch32x-48" keymap_file=keymap: (keymap keymap_file)
    BOARD={{quote(board)}} KEYMAP_NAME=$(./scripts/resolve-config keymap {{quote(keymap_file)}} name) ./scripts/build-firmware cdc "{{keymap_lib}}"

# Rebuild against an explicitly supplied archive (e.g. the bench reference).
build-reference profile library_directory board="ch32x-48":
    ./scripts/prepare-deps
    BOARD={{quote(board)}} ./scripts/build-firmware {{quote(profile)}} {{quote(library_directory)}} reference

# Flash a previously built image through smart-keyboard-config.
flash board="ch32x-48" keymap_file=keymap profile="hid":
    board={{quote(board)}}; profile={{quote(profile)}}; board_name=$(./scripts/resolve-config board "$board" name); case "$profile" in hid|cdc) ;; *) echo "Unknown profile: $profile" >&2; exit 2;; esac; name=$(./scripts/resolve-config keymap {{quote(keymap_file)}} name); image="{{justfile_directory()}}/target/flash/$board_name-$name-$profile.bin"; test -f "$image"; cd "${SMART_KEYBOARD_CONFIG_FLASH_DIR:-$HOME/github/rgoulter/smart-keyboard-config}" && direnv exec . just wch-flash "$image"

fmt-check:
    rustfmt --edition 2021 --check src/main.rs tests/host.rs build.rs

check: fmt-check test build build-cdc (build "ch32x-48/rev2025.2") (build-cdc "ch32x-48/rev2025.2")
