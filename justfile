set shell := ["sh", "-eu", "-c"]

keymap := env_var_or_default("SMART_KEYMAP_CUSTOM_KEYMAP", "ortho-4x12-qwerty")
keymap_lib := justfile_directory() + "/target/keymap/riscv32imac-unknown-none-elf/release"

default:
    @just --list

# Host tests exercise matrix debounce, report queuing, and the CDC protocol.
test:
    ./tests/resolve-config.sh
    nickel export tests/board-codegen.ncl --field evaluated_checks >/dev/null
    ./tests/generate-board.sh
    ./tests/flash-existing.sh
    mkdir -p target/host-tests
    ./scripts/generate-board ch32x-48 target/boards/rev1.rs
    ./scripts/generate-board ch32x-48/rev2025.2 target/boards/rev2025-2.rs
    ./scripts/generate-board ch32x-60-improved target/boards/ansi-66.rs
    ./scripts/generate-board ch32x-75 target/boards/ortho-75.rs
    BOARD_RS="{{justfile_directory()}}/target/boards/rev1.rs" \
        rustc \
            --edition 2021 \
            --cfg 'feature="board-rev1"' \
            --test \
            --emit link=target/host-tests/keyboard-rev1 \
            tests/host.rs
    target/host-tests/keyboard-rev1
    BOARD_RS="{{justfile_directory()}}/target/boards/rev2025-2.rs" \
        rustc \
            --edition 2021 \
            --cfg 'feature="board-rev2025-2"' \
            --test \
            --emit link=target/host-tests/keyboard-rev2025-2 \
            tests/host.rs
    target/host-tests/keyboard-rev2025-2
    BOARD_RS="{{justfile_directory()}}/target/boards/ansi-66.rs" \
        rustc \
            --edition 2021 \
            --cfg 'feature="board-ansi-66"' \
            --test \
            --emit link=target/host-tests/keyboard-ansi-66 \
            tests/host.rs
    target/host-tests/keyboard-ansi-66
    BOARD_RS="{{justfile_directory()}}/target/boards/ortho-75.rs" \
        rustc \
            --edition 2021 \
            --cfg 'feature="board-ortho-75"' \
            --test \
            --emit link=target/host-tests/keyboard-ortho-75 \
            tests/host.rs
    target/host-tests/keyboard-ortho-75

# Generate Smart Keymap for the configured key layout.
keymap keymap_file=keymap:
    keymap_path=$(./scripts/resolve-config keymap {{quote(keymap_file)}}); cd submodules/smart-keymap && SMART_KEYMAP_NICKEL_TIMEOUT_SECS="${SMART_KEYMAP_NICKEL_TIMEOUT_SECS:-300}" SMART_KEYMAP_CUSTOM_KEYMAP="$keymap_path" CARGO_TARGET_DIR="{{justfile_directory()}}/target/keymap" cargo build --locked --release -j1 --package smart_keymap --target riscv32imac-unknown-none-elf --no-default-features

# Build the HID-only firmware (keyboard, mouse, and consumer reports).
build board="ch32x-48" keymap_file=keymap: (keymap keymap_file)
    BOARD={{quote(board)}} KEYMAP_NAME=$(./scripts/resolve-config keymap {{quote(keymap_file)}} name) ./scripts/build-firmware hid "{{keymap_lib}}"

# Build the same firmware with opt-in USB CDC diagnostics.
build-cdc board="ch32x-48" keymap_file=keymap: (keymap keymap_file)
    BOARD={{quote(board)}} KEYMAP_NAME=$(./scripts/resolve-config keymap {{quote(keymap_file)}} name) ./scripts/build-firmware cdc "{{keymap_lib}}"

# Rebuild against an explicitly supplied archive (e.g. the bench reference).
build-reference profile library_directory board="ch32x-48":
    BOARD={{quote(board)}} ./scripts/build-firmware {{quote(profile)}} {{quote(library_directory)}} reference

# Flash a previously built image through smart-keyboard-config.
flash board keymap_file profile="hid":
    ./scripts/flash-existing {{quote(board)}} {{quote(keymap_file)}} {{quote(profile)}}

fmt-check:
    rustfmt --edition 2021 --check src/main.rs tests/host.rs build.rs

check: fmt-check test build build-cdc (build "ch32x-48/rev2025.2") (build-cdc "ch32x-48/rev2025.2") (build "ch32x-60-improved" "ansi-66-qwerty") (build-cdc "ch32x-60-improved" "ansi-66-qwerty") (build "ch32x-75" "ortho-5x15-qwerty") (build-cdc "ch32x-75" "ortho-5x15-qwerty")
