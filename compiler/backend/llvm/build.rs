use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-env-changed=CARGO_FEATURE_LLVM");
    println!("cargo:rerun-if-env-changed=LLVM_SYS_221_PREFIX");
    if env::var_os("CARGO_FEATURE_LLVM").is_none() {
        return;
    }

    let manifest_dir = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("manifest dir"));
    let root = manifest_dir.join("../../..");
    let expected = root.join(".toolchains/llvm/22.1.8/clang+llvm-22.1.8-x86_64-pc-windows-msvc");
    let prefix = env::var_os("LLVM_SYS_221_PREFIX")
        .map(PathBuf::from)
        .expect("LLVM feature requires LLVM_SYS_221_PREFIX for the approved local LLVM");
    let canonical_expected = expected
        .canonicalize()
        .expect("approved LLVM 22.1.8 directory is missing");
    let canonical_prefix = prefix
        .canonicalize()
        .expect("LLVM_SYS_221_PREFIX does not name an existing directory");
    assert_eq!(
        canonical_prefix, canonical_expected,
        "refusing a non-approved LLVM prefix"
    );

    let llvm_config = canonical_prefix.join("bin/llvm-config.exe");
    let output = Command::new(&llvm_config)
        .arg("--version")
        .output()
        .expect("failed to execute llvm-config from the approved prefix");
    assert!(output.status.success(), "llvm-config --version failed");
    let version = String::from_utf8(output.stdout).expect("llvm-config version was not UTF-8");
    assert_eq!(version.trim(), "22.1.8", "unexpected LLVM version");

    let library_dir = canonical_prefix.join("lib");
    let import_library = library_dir.join("LLVM-C.lib");
    let runtime_dll = canonical_prefix.join("bin/LLVM-C.dll");
    let header = canonical_prefix.join("include/llvm-c/Core.h");
    for path in [&import_library, &runtime_dll, &header] {
        assert!(
            path.is_file(),
            "required LLVM file is missing: {}",
            path.display()
        );
    }
    assert!(is_under(&import_library, &canonical_prefix));
    assert!(is_under(&runtime_dll, &canonical_prefix));

    println!("cargo:rustc-link-search=native={}", library_dir.display());
    println!("cargo:rustc-link-lib=dylib=LLVM-C");
    println!(
        "cargo:rustc-env=SAENVAR_LLVM_EXPECTED_DLL={}",
        runtime_dll.display()
    );
    println!(
        "cargo:rustc-env=SAENVAR_LLVM_EXPECTED_PREFIX={}",
        canonical_prefix.display()
    );
    println!("cargo:rerun-if-changed={}", import_library.display());
    println!("cargo:rerun-if-changed={}", runtime_dll.display());
    println!("cargo:rerun-if-changed={}", header.display());
}

fn is_under(path: &Path, prefix: &Path) -> bool {
    path.canonicalize()
        .and_then(|p| prefix.canonicalize().map(|root| p.starts_with(root)))
        .unwrap_or(false)
}
