use std::env;
use std::path::PathBuf;

fn main() {
    println!("cargo:rustc-link-arg-bins=--nmagic");
    println!("cargo:rustc-link-arg-bins=-Tlink.x");

    println!("cargo:rerun-if-env-changed=BOARD_RS");
    let board = PathBuf::from(env::var_os("BOARD_RS").expect("generate a board with 'just build'"));
    assert!(board.is_file(), "missing {}", board.display());
    println!("cargo:rerun-if-changed={}", board.display());

    // Link the archive that implements the C ABI declared in src/smart_keymap.rs.
    println!("cargo:rerun-if-env-changed=SMART_KEYMAP_LIB_DIR");
    let directory = PathBuf::from(
        env::var_os("SMART_KEYMAP_LIB_DIR").expect("build the keymap with 'just build', or set SMART_KEYMAP_LIB_DIR"),
    );
    let library = directory.join("libsmart_keymap.a");
    assert!(library.is_file(), "missing {}", library.display());
    println!("cargo:rerun-if-changed={}", library.display());
    println!("cargo:rustc-link-search=native={}", directory.display());
}
