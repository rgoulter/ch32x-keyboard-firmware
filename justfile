set shell := ["sh", "-eu", "-c"]

keymap := env_var_or_default("SMART_KEYMAP_CUSTOM_KEYMAP", justfile_directory() + "/.deps/smart-keyboard-config/keymaps/ortho-4x12/keymap.ncl")
keymap_lib := justfile_directory() + "/target/keymap/riscv32imac-unknown-none-elf/release"

default:
    @just --list

# Materialize the pinned HAL, Smart Keymap, and example configuration.
prepare:
    ./scripts/prepare-deps

# Host tests exercise matrix debounce, report queuing, and the CDC protocol.
test: prepare
    mkdir -p target/host-tests
    ./scripts/generate-board rev1 target/boards/rev1.rs
    ./scripts/generate-board rev2025-2 target/boards/rev2025-2.rs
    BOARD_RS="{{justfile_directory()}}/target/boards/rev1.rs" rustc --edition 2021 --cfg 'feature="board-rev1"' --test tests/host.rs -o target/host-tests/keyboard-rev1
    target/host-tests/keyboard-rev1
    BOARD_RS="{{justfile_directory()}}/target/boards/rev2025-2.rs" rustc --edition 2021 --cfg 'feature="board-rev2025-2"' --test tests/host.rs -o target/host-tests/keyboard-rev2025-2
    target/host-tests/keyboard-rev2025-2

# Generate Smart Keymap for the configured 48-key layout.
keymap: prepare
    cd .deps/smart-keymap && SMART_KEYMAP_NICKEL_TIMEOUT_SECS="${SMART_KEYMAP_NICKEL_TIMEOUT_SECS:-300}" SMART_KEYMAP_CUSTOM_KEYMAP="{{keymap}}" CARGO_TARGET_DIR="{{justfile_directory()}}/target/keymap" cargo build --locked --release -j1 --package smart_keymap --target riscv32imac-unknown-none-elf --no-default-features

# Build the HID-only firmware (keyboard, mouse, and consumer reports).
build board="rev1": keymap
    BOARD="{{board}}" ./scripts/build-firmware hid "{{keymap_lib}}"

# Build the same firmware with opt-in USB CDC diagnostics.
build-cdc board="rev1": keymap
    BOARD="{{board}}" ./scripts/build-firmware cdc "{{keymap_lib}}"

# Rebuild against an explicitly supplied archive (e.g. the bench reference).
build-reference profile library_directory board="rev1":
    ./scripts/prepare-deps
    BOARD="{{board}}" ./scripts/build-firmware "{{profile}}" "{{library_directory}}" reference

fmt-check:
    rustfmt --edition 2021 --check src/main.rs tests/host.rs build.rs

check: fmt-check test build build-cdc (build "rev2025-2") (build-cdc "rev2025-2")
