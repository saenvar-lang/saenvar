use std::ffi::OsString;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use saenvar_driver::cli::run_with_io;

#[test]
fn help_and_version_are_available_without_llvm() {
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    assert_eq!(
        run_with_io([OsString::from("--help")], &mut stdout, &mut stderr),
        0
    );
    assert!(String::from_utf8_lossy(&stdout).contains("saenvarc check"));
    stdout.clear();
    assert_eq!(
        run_with_io([OsString::from("--version")], &mut stdout, &mut stderr),
        0
    );
    assert!(String::from_utf8_lossy(&stdout).contains("saenvarc 0.1.0"));
}

#[test]
fn subcommand_help_is_specific_and_available_without_llvm() {
    for option in ["--help", "-h"] {
        let (code, stdout, stderr) = invoke(["check", option]);
        let check_help = String::from_utf8_lossy(&stdout);
        assert_eq!(code, 0, "{check_help}");
        assert!(check_help.starts_with("Usage:\n  saenvarc check <source>"));
        assert!(check_help.contains("This command works without LLVM."));
        assert!(!check_help.contains("saenvarc build"));
        assert!(stderr.is_empty());

        let (code, stdout, stderr) = invoke(["build", option]);
        let build_help = String::from_utf8_lossy(&stdout);
        assert_eq!(code, 0, "{build_help}");
        assert!(build_help.starts_with("Usage:\n  saenvarc build <source>"));
        assert!(build_help.contains("matching LLVM-C.dll"));
        assert!(!build_help.contains("saenvarc check"));
        assert!(stderr.is_empty());
    }
}

#[test]
fn invalid_arguments_get_a_stable_driver_diagnostic() {
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let code = run_with_io(
        ["build", "input.saen", "-O0", "-O2"].map(OsString::from),
        &mut stdout,
        &mut stderr,
    );
    assert_eq!(code, 2);
    assert!(String::from_utf8_lossy(&stderr).contains("SAEN-DRV-001"));
}

#[test]
fn subprocess_renders_source_excerpt_for_unicode_path_without_changing_exit_code() {
    let root = unique_test_dir();
    let source = root.join("broken source Ω.saen");
    std::fs::write(&source, "fn broken(").expect("write malformed source");

    let output = Command::new(env!("CARGO_BIN_EXE_saenvarc"))
        .arg("check")
        .arg(&source)
        .output()
        .expect("run saenvarc subprocess");
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("error[SAEN-PAR-"), "{stderr}");
    assert!(stderr.contains("broken source Ω.saen:1:"), "{stderr}");
    assert!(stderr.contains("1 | fn broken("), "{stderr}");
    assert!(stderr.contains('^'), "{stderr}");
    assert!(
        !stderr.contains("\u{1b}["),
        "unexpected ANSI sequence: {stderr}"
    );

    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn check_accepts_nonstandard_suffix_and_reports_source_and_frontend_errors() {
    let root = unique_test_dir();
    let unusual = root.join("program source Ω.txt");
    std::fs::write(&unusual, "fn helper() -> i32 { return 42; }").expect("write source");

    let (code, stdout, stderr) = invoke(["check", unusual.to_str().expect("unicode path")]);
    assert_eq!(code, 0, "{}", String::from_utf8_lossy(&stderr));
    assert!(String::from_utf8_lossy(&stdout).contains("checked"));
    assert!(stderr.is_empty());

    let missing = root.join("missing.sae");
    let (code, _, stderr) = invoke(["check", missing.to_str().expect("unicode path")]);
    assert_eq!(code, 1);
    assert!(String::from_utf8_lossy(&stderr).contains("SAEN-DRV-002"));

    let malformed = root.join("malformed.sae");
    std::fs::write(&malformed, "fn broken(").expect("write malformed source");
    let (code, _, stderr) = invoke(["check", malformed.to_str().expect("unicode path")]);
    assert_eq!(code, 1);
    let diagnostic = String::from_utf8_lossy(&stderr);
    assert!(diagnostic.contains("error[SAEN-PAR-"), "{diagnostic}");
    assert!(diagnostic.contains("malformed.sae:"), "{diagnostic}");

    let invalid_type = root.join("invalid-type.sae");
    std::fs::write(&invalid_type, "fn broken() -> i32 { return true; }")
        .expect("write type-invalid source");
    let (code, _, stderr) = invoke(["check", invalid_type.to_str().expect("unicode path")]);
    assert_eq!(code, 1);
    assert!(String::from_utf8_lossy(&stderr).contains("error[SAEN-TYP-"));

    let executable_without_main = root.join("no-main.sae");
    std::fs::write(&executable_without_main, "fn helper() -> i32 { return 1; }")
        .expect("write source without main");
    let (code, _, stderr) = invoke([
        "check",
        executable_without_main.to_str().expect("unicode path"),
        "--kind",
        "executable",
    ]);
    assert_eq!(code, 1);
    assert!(String::from_utf8_lossy(&stderr).contains("SAEN-SEM-006"));
    assert_eq!(std::fs::read_dir(&root).expect("root").count(), 4);
    let _ = std::fs::remove_dir_all(root);
}

fn invoke<const N: usize>(args: [&str; N]) -> (i32, Vec<u8>, Vec<u8>) {
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let code = run_with_io(
        args.into_iter().map(OsString::from),
        &mut stdout,
        &mut stderr,
    );
    (code, stdout, stderr)
}

fn unique_test_dir() -> PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let root = std::env::temp_dir().join(format!("saenvar-cli-{}-{nonce}", std::process::id()));
    std::fs::create_dir(&root).expect("create CLI test directory");
    root
}

#[cfg(not(feature = "llvm"))]
#[test]
fn native_generation_is_rejected_when_llvm_feature_is_disabled() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let source = root.join("examples/first_program.saen");
    let output = root.join(format!("target/phase16-no-llvm-{}.obj", std::process::id()));
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let code = run_with_io(
        [
            OsString::from("build"),
            source.into_os_string(),
            OsString::from("--emit"),
            OsString::from("obj"),
            OsString::from("-o"),
            output.clone().into_os_string(),
        ],
        &mut stdout,
        &mut stderr,
    );
    assert_eq!(code, 1);
    assert!(String::from_utf8_lossy(&stderr).contains("SAEN-DRV-003"));
    assert!(!output.exists());
}
