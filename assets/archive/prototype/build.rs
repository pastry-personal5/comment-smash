use std::{env, path::PathBuf};

fn main() {
    if env::var_os("CARGO_FEATURE_GUI").is_some()
        && env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos")
    {
        let relative = "src/gui/info.plist";
        let plist = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join(relative);
        println!("cargo:rerun-if-changed={relative}");
        for arg in [
            "-sectcreate",
            "__TEXT",
            "__info_plist",
            plist.to_str().unwrap(),
        ] {
            println!("cargo:rustc-link-arg-bin=comment-smash-gui=-Xlinker");
            println!("cargo:rustc-link-arg-bin=comment-smash-gui={arg}");
        }
    }
}
