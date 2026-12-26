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
    ./tests/keymap-name.sh
    mkdir -p target/host-tests
    ./scripts/generate-board rev1 target/boards/rev1.rs
    ./scripts/generate-board rev2025-2 target/boards/rev2025-2.rs
    BOARD_RS="{{justfile_directory()}}/target/boards/rev1.rs" rustc --edition 2021 --cfg 'feature="board-rev1"' --test tests/host.rs -o target/host-tests/keyboard-rev1
    target/host-tests/keyboard-rev1
    BOARD_RS="{{justfile_directory()}}/target/boards/rev2025-2.rs" rustc --edition 2021 --cfg 'feature="board-rev2025-2"' --test tests/host.rs -o target/host-tests/keyboard-rev2025-2
    target/host-tests/keyboard-rev2025-2

# Generate Smart Keymap for the configured 48-key layout.
keymap keymap_file=keymap: prepare
    ./scripts/keymap-name {{quote(keymap_file)}} >/dev/null
    keymap_path=$(realpath {{quote(keymap_file)}}); cd .deps/smart-keymap && SMART_KEYMAP_NICKEL_TIMEOUT_SECS="${SMART_KEYMAP_NICKEL_TIMEOUT_SECS:-300}" SMART_KEYMAP_CUSTOM_KEYMAP="$keymap_path" CARGO_TARGET_DIR="{{justfile_directory()}}/target/keymap" cargo build --locked --release -j1 --package smart_keymap --target riscv32imac-unknown-none-elf --no-default-features

# Build the HID-only firmware (keyboard, mouse, and consumer reports).
build board="rev1" keymap_file=keymap: (keymap keymap_file)
    BOARD={{quote(board)}} KEYMAP_NAME=$(./scripts/keymap-name {{quote(keymap_file)}}) ./scripts/build-firmware hid "{{keymap_lib}}"

# Build the same firmware with opt-in USB CDC diagnostics.
build-cdc board="rev1" keymap_file=keymap: (keymap keymap_file)
    BOARD={{quote(board)}} KEYMAP_NAME=$(./scripts/keymap-name {{quote(keymap_file)}}) ./scripts/build-firmware cdc "{{keymap_lib}}"

# Rebuild against an explicitly supplied archive (e.g. the bench reference).
build-reference profile library_directory board="rev1":
    ./scripts/prepare-deps
    BOARD="{{board}}" ./scripts/build-firmware "{{profile}}" "{{library_directory}}" reference

# Flash a previously built image through smart-keyboard-config.
flash board="rev1" keymap_file=keymap profile="hid":
    board={{quote(board)}}; profile={{quote(profile)}}; case "$board" in rev1|rev2025-2) ;; *) echo "Unknown board: $board" >&2; exit 2;; esac; case "$profile" in hid|cdc) ;; *) echo "Unknown profile: $profile" >&2; exit 2;; esac; name=$(./scripts/keymap-name {{quote(keymap_file)}}); image="{{justfile_directory()}}/target/flash/ch32x-48-$board-$name-$profile.bin"; test -f "$image"; cd "${SMART_KEYBOARD_CONFIG_FLASH_DIR:-$HOME/github/rgoulter/smart-keyboard-config}" && direnv exec . just wch-flash "$image"

fmt-check:
    rustfmt --edition 2021 --check src/main.rs tests/host.rs build.rs

check: fmt-check test build build-cdc (build "rev2025-2") (build-cdc "rev2025-2")
