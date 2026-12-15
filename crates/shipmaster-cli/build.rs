//! The product version lives in `version.txt` at the repository root, the one
//! file release-please updates.

use std::fs;

fn main() {
    let path = "../../version.txt";
    println!("cargo:rerun-if-changed={path}");
    let version = fs::read_to_string(path).expect("version.txt at the repository root");
    println!("cargo:rustc-env=SHIPMASTER_VERSION={}", version.trim());
}
