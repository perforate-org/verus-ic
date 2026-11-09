//! Fetch a PocketIC server binary matching the `pocket-ic` crate version.
//!
//! `POCKET_IC_BIN` may point at an existing server when it reports the expected version; otherwise
//! the binary is downloaded once into `.pocket-ic/` (git-ignored) using the release asset naming
//! of the PocketIC project.

use flate2::read::GzDecoder;
use std::fs::{self, File};
use std::io::copy;
use std::path::{Path, PathBuf};
use std::process::Command;

const POCKET_IC_VERSION: &str = "15.0.0";

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=POCKET_IC_BIN");
    let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());

    if let Some(override_path) = std::env::var_os("POCKET_IC_BIN") {
        let path = PathBuf::from(override_path);
        if validate(&path) {
            println!("cargo:rustc-env=POCKET_IC_BIN={}", path.display());
            return;
        }
        eprintln!(
            "warning: ignoring POCKET_IC_BIN={} (not pocket-ic-server {POCKET_IC_VERSION})",
            path.display()
        );
    }

    let bin_dir = manifest_dir.join(".pocket-ic");
    let bin_path = bin_dir.join("pocket-ic");
    if !(bin_path.is_file() && validate(&bin_path)) {
        download(&bin_dir, &bin_path);
    }
    println!("cargo:rustc-env=POCKET_IC_BIN={}", bin_path.display());
}

fn validate(path: &Path) -> bool {
    match Command::new(path).arg("--version").output() {
        Ok(output) => {
            let stdout = String::from_utf8_lossy(&output.stdout);
            output.status.success()
                && stdout.contains(&format!("pocket-ic-server {POCKET_IC_VERSION}"))
        }
        Err(_) => false,
    }
}

fn download(bin_dir: &Path, bin_path: &Path) {
    fs::create_dir_all(bin_dir).expect("create .pocket-ic directory");
    let (arch, os) = platform();
    let url = format!(
        "https://github.com/dfinity/pocketic/releases/download/{POCKET_IC_VERSION}/pocket-ic-{arch}-{os}.gz"
    );
    eprintln!("downloading PocketIC {POCKET_IC_VERSION} ({arch}-{os}) from {url}");
    let mut response = ureq::get(&url)
        .call()
        .unwrap_or_else(|e| panic!("download PocketIC from {url}: {e}"));
    const LIMIT: u64 = 128 * 1024 * 1024;
    let gz_bytes = response
        .body_mut()
        .with_config()
        .limit(LIMIT)
        .read_to_vec()
        .unwrap_or_else(|e| panic!("read PocketIC download from {url}: {e}"));
    let tmp_path = bin_dir.join("pocket-ic.download");
    let mut decoder = GzDecoder::new(&gz_bytes[..]);
    let mut out =
        File::create(&tmp_path).unwrap_or_else(|e| panic!("create {}: {e}", tmp_path.display()));
    copy(&mut decoder, &mut out).unwrap_or_else(|e| panic!("gunzip PocketIC binary: {e}"));
    fs::rename(&tmp_path, bin_path).unwrap_or_else(|e| panic!("install pocket-ic binary: {e}"));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(bin_path, fs::Permissions::from_mode(0o755))
            .unwrap_or_else(|e| panic!("chmod pocket-ic binary: {e}"));
    }
}

fn platform() -> (&'static str, &'static str) {
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    return ("arm64", "darwin");
    #[cfg(all(target_os = "macos", target_arch = "x86_64"))]
    return ("x86_64", "darwin");
    #[cfg(all(target_os = "linux", target_arch = "aarch64"))]
    return ("arm64", "linux");
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    return ("x86_64", "linux");
    #[cfg(not(any(
        all(target_os = "macos", target_arch = "aarch64"),
        all(target_os = "macos", target_arch = "x86_64"),
        all(target_os = "linux", target_arch = "aarch64"),
        all(target_os = "linux", target_arch = "x86_64"),
    )))]
    compile_error!("PocketIC fixtures support macOS and Linux only");
}
