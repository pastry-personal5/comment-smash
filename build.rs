//! Puts `src/info.plist` in the program, because macOS asks for audio access with its text.

fn main() {
    println!("cargo:rerun-if-changed=src/info.plist");
    let plist = concat!(env!("CARGO_MANIFEST_DIR"), "/src/info.plist");
    println!("cargo:rustc-link-arg-bins=-Wl,-sectcreate,__TEXT,__info_plist,{plist}");
}
