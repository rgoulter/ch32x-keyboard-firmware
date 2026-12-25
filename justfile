set shell := ["sh", "-eu", "-c"]

keymap := env_var_or_default("SMART_KEYMAP_CUSTOM_KEYMAP", justfile_directory() + "/.deps/smart-keyboard-config/keymaps/ortho-4x12/keymap.ncl")
keymap_lib := justfile_directory() + "/target/keymap/riscv32imac-unknown-none-elf/release"

default:
    @just --list

# Materialize the pinned HAL, Smart Keymap, and example configuration.
prepare:
    ./scripts/prepare-deps

# Host tests exercise matrix debounce, report queuing, and the CDC protocol.
test:
    mkdir -p target/host-tests
    rustc --edition 2021 --test tests/host.rs -o target/host-tests/keyboard
    target/host-tests/keyboard

# Generate Smart Keymap for the configured 48-key layout.
keymap: prepare
    SMART_KEYMAP_NICKEL_TIMEOUT_SECS="${SMART_KEYMAP_NICKEL_TIMEOUT_SECS:-300}" SMART_KEYMAP_CUSTOM_KEYMAP="{{keymap}}" CARGO_TARGET_DIR="{{justfile_directory()}}/target/keymap" cargo build --manifest-path .deps/smart-keymap/Cargo.toml --locked --release -j1 --package smart_keymap --target riscv32imac-unknown-none-elf --no-default-features

# Build the HID-only firmware (keyboard, mouse, and consumer reports).
build: keymap
    ./scripts/build-firmware hid "{{keymap_lib}}"

# Build the same firmware with opt-in USB CDC diagnostics.
build-cdc: keymap
    ./scripts/build-firmware cdc "{{keymap_lib}}"

# Rebuild against an explicitly supplied archive (e.g. the bench reference).
build-reference profile library_directory:
    ./scripts/prepare-deps hal
    ./scripts/build-firmware "{{profile}}" "{{library_directory}}" reference

fmt-check:
    rustfmt --edition 2021 --check src/main.rs tests/host.rs build.rs

check: fmt-check test build build-cdc
