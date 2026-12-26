use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=icons/icon.ico");
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let rc = out.join("app.rc");
    let res = out.join("app.o");
    let ico = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("icons/icon.ico");
    let ico_esc = ico.to_string_lossy().replace('\\', "\\\\");
    fs::write(&rc, format!("1 ICON \"{ico_esc}\"\n")).unwrap();
    if Command::new("windres").args([rc.to_str().unwrap(), "-O", "coff", "-o", res.to_str().unwrap()]).status().is_ok_and(|s| s.success()) {
        println!("cargo:rustc-link-arg={}", res.display());
    }
}
