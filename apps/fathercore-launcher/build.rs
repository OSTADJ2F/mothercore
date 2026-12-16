//! Embeds the Mothercore icon resource into `fathercore-launcher.exe`.

use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=fathercore-launcher.rc");
    println!("cargo:rerun-if-changed=../mothercore/mothercore.ico");
    println!("cargo:rerun-if-changed=assets/hero_banner.rgba");
    println!("cargo:rerun-if-changed=assets/promo_card.rgba");
    println!("cargo:rerun-if-changed=assets/logo_64.rgba");
    println!("cargo:rerun-if-changed=assets/logo_32.rgba");

    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc") {
        return;
    }

    let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let rc_file = manifest_dir.join("fathercore-launcher.rc");
    let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let res_file = out_dir.join("fathercore-launcher.res");

    let rc = find_rc().unwrap_or_else(|| PathBuf::from("rc.exe"));
    let status = Command::new(&rc)
        .arg("/nologo")
        .arg("/fo")
        .arg(&res_file)
        .arg(&rc_file)
        .status();
    if let Ok(s) = status
        && s.success()
    {
        println!("cargo:rustc-link-arg-bin=fathercore-launcher={}", res_file.display());
    }
}

fn find_rc() -> Option<PathBuf> {
    let kits = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
    let mut versions: Vec<PathBuf> = std::fs::read_dir(kits)
        .ok()?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.join("x64").join("rc.exe").is_file())
        .collect();
    versions.sort();
    versions.pop().map(|v| v.join("x64").join("rc.exe"))
}
