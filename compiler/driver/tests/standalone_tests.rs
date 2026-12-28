#![cfg(feature = "llvm")]

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use saenvar_driver::linker::run_native_program;

#[derive(Clone, Copy)]
struct Case {
    id: &'static str,
    source: &'static str,
    expected: Expected,
}

#[derive(Clone, Copy)]
enum Expected {
    Exit(i32),
    ArithmeticFailure,
}

const CASES: &[Case] = &[
    Case {
        id: "return-zero",
        source: "fn main() -> i32 { return 0; }",
        expected: Expected::Exit(0),
    },
    Case {
        id: "return-42",
        source: "const BASE: i32 = 20; const TOTAL: i32 = BASE + 22; fn main() -> i32 { return TOTAL; }",
        expected: Expected::Exit(42),
    },
    Case {
        id: "return-minus-one",
        source: "fn main() -> i32 { return -1; }",
        expected: Expected::Exit(-1),
    },
    Case {
        id: "return-i32-min",
        source: "fn main() -> i32 { return -2147483648; }",
        expected: Expected::Exit(i32::MIN),
    },
    Case {
        id: "return-i32-max",
        source: "fn main() -> i32 { return 2147483647; }",
        expected: Expected::Exit(i32::MAX),
    },
    Case {
        id: "unit-explicit",
        source: "fn main() -> unit { return; }",
        expected: Expected::Exit(0),
    },
    Case {
        id: "unit-implicit",
        source: "fn main() -> unit {}",
        expected: Expected::Exit(0),
    },
    Case {
        id: "unit-value-return",
        source: "fn main() -> unit { return (); }",
        expected: Expected::Exit(0),
    },
    Case {
        id: "direct-call",
        source: "fn answer() -> i32 { return 40 + 2; } fn main() -> i32 { return answer(); }",
        expected: Expected::Exit(42),
    },
    Case {
        id: "finite-recursion",
        source: "fn down(n: i32) -> i32 { if n == 0 { return 42; } else { return down(n - 1); } } fn main() -> i32 { return down(5); }",
        expected: Expected::Exit(42),
    },
    Case {
        id: "mutual-recursion",
        source: "fn even(n: i32) -> bool { if n == 0 { return true; } else { return odd(n - 1); } } fn odd(n: i32) -> bool { if n == 0 { return false; } else { return even(n - 1); } } fn main() -> i32 { if even(8) { return 42; } else { return 0; } }",
        expected: Expected::Exit(42),
    },
    Case {
        id: "mutable-loop",
        source: "fn main() -> i32 { var i: i32 = 0; var sum: i32 = 0; while i < 10 { i = i + 1; if i == 3 { continue; } if i == 8 { break; } sum = sum + i; } return sum; }",
        expected: Expected::Exit(25),
    },
    Case {
        id: "conditional",
        source: "fn main() -> i32 { if 2 < 3 && true == true { return 42; } else { return 0; } }",
        expected: Expected::Exit(42),
    },
    Case {
        id: "short-circuit-and",
        source: "fn fail() -> bool { let x: i32 = 1 / 0; return x == 0; } fn main() -> i32 { if false && fail() { return 0; } return 42; }",
        expected: Expected::Exit(42),
    },
    Case {
        id: "short-circuit-or",
        source: "fn fail() -> bool { let x: i32 = 1 / 0; return x == 0; } fn main() -> i32 { if true || fail() { return 42; } else { return 0; } }",
        expected: Expected::Exit(42),
    },
    Case {
        id: "argument-order",
        source: "fn fail() -> i32 { return 1 / 0; } fn later() -> i32 { while true {} return 9; } fn pair(a: i32, b: i32) -> i32 { return a; } fn main() -> i32 { return pair(fail(), later()); }",
        expected: Expected::ArithmeticFailure,
    },
    Case {
        id: "nested-failure",
        source: "fn fail() -> i32 { return 1 / 0; } fn relay() -> i32 { return fail(); } fn main() -> i32 { return relay(); }",
        expected: Expected::ArithmeticFailure,
    },
    Case {
        id: "add-overflow",
        source: "fn main() -> i32 { return 2147483647 + 1; }",
        expected: Expected::ArithmeticFailure,
    },
    Case {
        id: "multiply-overflow",
        source: "fn main() -> i32 { return 1073741824 * 2; }",
        expected: Expected::ArithmeticFailure,
    },
    Case {
        id: "negate-minimum",
        source: "fn main() -> i32 { let low: i32 = -2147483648; return -low; }",
        expected: Expected::ArithmeticFailure,
    },
    Case {
        id: "divide-zero",
        source: "fn main() -> i32 { return 9 / 0; }",
        expected: Expected::ArithmeticFailure,
    },
    Case {
        id: "remainder-zero",
        source: "fn main() -> i32 { return 9 % 0; }",
        expected: Expected::ArithmeticFailure,
    },
    Case {
        id: "divide-minimum-minus-one",
        source: "fn main() -> i32 { let low: i32 = -2147483648; return low / -1; }",
        expected: Expected::ArithmeticFailure,
    },
    Case {
        id: "remainder-minimum-minus-one",
        source: "fn main() -> i32 { let low: i32 = -2147483648; return low % -1; }",
        expected: Expected::ArithmeticFailure,
    },
    Case {
        id: "failure-code-collision-is-value",
        source: "fn main() -> i32 { return -536870911; }",
        expected: Expected::Exit(-536870911),
    },
];

#[test]
fn standalone_program_matrix_o0_o2_and_object_emission() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let run_root = unique_test_dir(&root, "run");
    let compiler = PathBuf::from(env!("CARGO_BIN_EXE_saenvarc"));
    let mut rows = vec!["Case,Optimization,Expected,Observed,CompileExit,RunExitSigned,RunExitRaw,TimedOut,Stderr,SourceSHA256,ObjectSHA256,ExecutableSHA256,SourcePath,ObjectCommand,ExecutableCommand,RunCommand".to_owned()];
    let mut failures = Vec::new();

    for (index, case) in CASES.iter().enumerate() {
        let case_dir = run_root.join(format!("{:02}-{}", index + 1, case.id));
        std::fs::create_dir_all(&case_dir).expect("case directory");
        let source_path = case_dir.join("source with space Ω.saen");
        std::fs::write(&source_path, case.source).expect("write source");
        let source_hash = sha256(&source_path);

        for optimization in ["-O0", "-O2"] {
            let label = if optimization == "-O0" { "O0" } else { "O2" };
            let object_path = case_dir.join(format!("{label}.obj"));
            let executable_path = case_dir.join(format!("{label}.exe"));
            let object = compile(
                &compiler,
                &source_path,
                &object_path,
                &["--emit", "obj"],
                optimization,
            );
            if !object.status.success() {
                failures.push(format!(
                    "{} {label}: object compile failed: {}",
                    case.id,
                    String::from_utf8_lossy(&object.stderr)
                ));
                continue;
            }
            let executable = compile(&compiler, &source_path, &executable_path, &[], optimization);
            if !executable.status.success() {
                failures.push(format!(
                    "{} {label}: executable compile failed: {}",
                    case.id,
                    String::from_utf8_lossy(&executable.stderr)
                ));
                continue;
            }
            let run = match run_native_program(&executable_path, &case_dir, Duration::from_secs(2))
            {
                Ok(run) => run,
                Err(error) => {
                    failures.push(format!(
                        "{} {label}: runner error: {}",
                        case.id, error.message
                    ));
                    continue;
                }
            };
            let raw = run
                .status
                .map(|status| u32::from_ne_bytes(status.to_ne_bytes()));
            let stderr = String::from_utf8_lossy(&run.stderr)
                .trim()
                .replace(',', ";");
            let expected_text = match case.expected {
                Expected::Exit(value) => format!("exit:{value}"),
                Expected::ArithmeticFailure => "ArithmeticFailure".to_owned(),
            };
            let observed_text = if run.timed_out {
                "timeout".to_owned()
            } else if stderr.contains("SAENVAR: ArithmeticFailure") {
                "ArithmeticFailure".to_owned()
            } else {
                format!("exit:{:?}", run.status)
            };
            let matched = match case.expected {
                Expected::Exit(expected) => {
                    run.status == Some(expected) && run.stderr.is_empty() && !run.timed_out
                }
                Expected::ArithmeticFailure => {
                    raw == Some(0xE0000001)
                        && stderr.contains("SAENVAR: ArithmeticFailure")
                        && !run.timed_out
                }
            };
            if !matched {
                failures.push(format!("{} {label}: expected {expected_text}, observed {observed_text}, stderr `{stderr}`", case.id));
            }
            rows.push(format!(
                "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                csv(case.id),
                label,
                csv(&expected_text),
                csv(&observed_text),
                executable.status.code().unwrap_or(-1),
                run.status.unwrap_or(-1),
                raw.map_or_else(String::new, |value| format!("0x{value:08X}")),
                run.timed_out,
                csv(&stderr),
                source_hash,
                sha256(&object_path),
                sha256(&executable_path),
                csv(&source_path.to_string_lossy()),
                csv(&format!(
                    "\"{}\" build \"{}\" --emit obj {optimization} -o \"{}\"",
                    compiler.display(),
                    source_path.display(),
                    object_path.display()
                )),
                csv(&format!(
                    "\"{}\" build \"{}\" {optimization} -o \"{}\"",
                    compiler.display(),
                    source_path.display(),
                    executable_path.display()
                )),
                csv(&format!("\"{}\" (timeout=2s)", executable_path.display())),
            ));
        }
    }
    let evidence = run_root.join("standalone-run-matrix.csv");
    std::fs::write(&evidence, rows.join("\n") + "\n").expect("write native matrix");
    assert!(
        failures.is_empty(),
        "{} failures; matrix: {}\n{}",
        failures.len(),
        evidence.display(),
        failures.join("\n")
    );
    assert_eq!(rows.len() - 1, CASES.len() * 2);

    let isolated = run_root.join("isolated first program");
    std::fs::create_dir_all(&isolated).expect("isolated directory");
    let source = isolated.join("first_program.saen");
    let exe = isolated.join("first_program.exe");
    std::fs::write(
        &source,
        "const BASE: i32 = 20; const TOTAL: i32 = BASE + 22; fn main() -> i32 { return TOTAL; }",
    )
    .expect("source");
    let compiled = compile(&compiler, &source, &exe, &[], "-O2");
    assert!(
        compiled.status.success(),
        "{}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let isolated_dir = run_root.join("only-generated-program");
    std::fs::create_dir_all(&isolated_dir).expect("isolated run directory");
    let isolated_exe = isolated_dir.join("first_program.exe");
    std::fs::copy(&exe, &isolated_exe).expect("copy standalone PE");
    let run = run_native_program(&isolated_exe, &isolated_dir, Duration::from_secs(2))
        .expect("native run");
    assert_eq!(run.status, Some(42));
    assert!(run.stderr.is_empty());
    assert_eq!(
        std::fs::read_dir(&isolated_dir).expect("directory").count(),
        1
    );
}

#[test]
fn module_and_object_modes_do_not_require_main() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let dir = unique_test_dir(&root, "module");
    let source = dir.join("module.saen");
    let object = dir.join("module.obj");
    std::fs::write(&source, "fn helper() -> i32 { return 7; }").expect("module source");
    let checked = Command::new(env!("CARGO_BIN_EXE_saenvarc"))
        .arg("check")
        .arg(&source)
        .output()
        .expect("run module check");
    assert!(
        checked.status.success(),
        "{}",
        String::from_utf8_lossy(&checked.stderr)
    );
    let built = compile(
        Path::new(env!("CARGO_BIN_EXE_saenvarc")),
        &source,
        &object,
        &["--emit", "obj"],
        "-O0",
    );
    assert!(
        built.status.success(),
        "{}",
        String::from_utf8_lossy(&built.stderr)
    );
    assert!(object.is_file());
}

#[test]
fn object_mode_accepts_main_with_an_ordinary_non_entry_signature() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let dir = unique_test_dir(&root, "object-main");
    let source = dir.join("ordinary-main.saen");
    let object = dir.join("ordinary-main.obj");
    std::fs::write(&source, "fn main() -> i8 { return 1; }").expect("source");
    let result = compile(
        Path::new(env!("CARGO_BIN_EXE_saenvarc")),
        &source,
        &object,
        &["--emit", "obj"],
        "-O0",
    );
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(object.is_file());
}

#[test]
fn native_execution_timeout_is_enforced() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let dir = unique_test_dir(&root, "timeout");
    let source = dir.join("loop.saen");
    let executable = dir.join("loop.exe");
    std::fs::write(&source, "fn main() -> i32 { while true {} return 0; }").expect("source");
    let built = compile(
        Path::new(env!("CARGO_BIN_EXE_saenvarc")),
        &source,
        &executable,
        &[],
        "-O0",
    );
    assert!(
        built.status.success(),
        "{}",
        String::from_utf8_lossy(&built.stderr)
    );
    let run = run_native_program(&executable, &dir, Duration::from_millis(100)).expect("runner");
    assert!(run.timed_out);
}

#[test]
fn arithmetic_failure_still_terminates_when_stderr_is_unavailable() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let dir = unique_test_dir(&root, "stderr-unavailable");
    let source = dir.join("failure.saen");
    let executable = dir.join("failure.exe");
    std::fs::write(&source, "fn main() -> i32 { return 1 / 0; }").expect("source");
    let compile = compile(
        &PathBuf::from(env!("CARGO_BIN_EXE_saenvarc")),
        &source,
        &executable,
        &[],
        "-O2",
    );
    assert!(
        compile.status.success(),
        "{}",
        String::from_utf8_lossy(&compile.stderr)
    );
    let status = Command::new(&executable)
        .current_dir(&dir)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .expect("run without stderr handle");
    let raw = status
        .code()
        .map(|code| u32::from_ne_bytes(code.to_ne_bytes()));
    assert_eq!(raw, Some(0xE0000001));
}

#[test]
fn independent_o0_o2_builds_record_functional_and_binary_reproducibility() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let run_root = unique_test_dir(&root, "repro");
    let compiler = PathBuf::from(env!("CARGO_BIN_EXE_saenvarc"));
    let samples = [
        (
            "return-42",
            "fn main() -> i32 { return 42; }",
            Expected::Exit(42),
        ),
        (
            "calls",
            "fn answer() -> i32 { return 40 + 2; } fn main() -> i32 { return answer(); }",
            Expected::Exit(42),
        ),
        (
            "arithmetic-failure",
            "fn main() -> i32 { return 1 / 0; }",
            Expected::ArithmeticFailure,
        ),
    ];
    let mut rows = vec!["Case,Optimization,Generation,SourceSHA256,ObjectSHA256,ExecutableSHA256,MetadataFingerprint,FunctionalResult,TimedOut,CompileExit,RunExitRaw".to_owned()];
    let mut failures = Vec::new();

    for (case, source_text, expected) in samples {
        let case_dir = run_root.join(case);
        std::fs::create_dir_all(&case_dir).expect("case directory");
        let source = case_dir.join("input.saen");
        std::fs::write(&source, source_text).expect("write source");
        let source_hash = sha256(&source);
        for optimization in ["-O0", "-O2"] {
            for generation in 1..=2 {
                let object = case_dir.join(format!("{optimization}-{generation}.obj"));
                let executable = case_dir.join(format!("{optimization}-{generation}.exe"));
                let object_result = compile(
                    &compiler,
                    &source,
                    &object,
                    &["--emit", "obj"],
                    optimization,
                );
                let executable_result = compile(&compiler, &source, &executable, &[], optimization);
                let compile_exit = executable_result.status.code().unwrap_or(-1);
                if !object_result.status.success() || !executable_result.status.success() {
                    failures.push(format!(
                        "{case} {optimization} generation {generation}: compilation failed"
                    ));
                    continue;
                }
                let run = run_native_program(&executable, &case_dir, Duration::from_secs(2))
                    .expect("run reproducibility executable");
                let raw = run
                    .status
                    .map(|status| u32::from_ne_bytes(status.to_ne_bytes()));
                let functional = match expected {
                    Expected::Exit(value) => run.status == Some(value) && run.stderr.is_empty(),
                    Expected::ArithmeticFailure => {
                        raw == Some(0xE0000001)
                            && String::from_utf8_lossy(&run.stderr)
                                .contains("SAENVAR: ArithmeticFailure")
                    }
                } && !run.timed_out;
                if !functional {
                    failures.push(format!(
                        "{case} {optimization} generation {generation}: result mismatch"
                    ));
                }
                rows.push(format!(
                    "{},{},{},{},{},{},{},{},{},{},{}",
                    csv(case),
                    optimization.trim_start_matches('-'),
                    generation,
                    source_hash,
                    sha256(&object),
                    sha256(&executable),
                    csv(&pe_metadata_fingerprint(&executable)),
                    csv(&format!("{:?}", run.status)),
                    run.timed_out,
                    compile_exit,
                    raw.map_or_else(String::new, |value| format!("0x{value:08X}")),
                ));
            }
        }
    }
    let evidence = run_root.join("reproducibility.csv");
    std::fs::write(&evidence, rows.join("\n") + "\n").expect("write reproducibility matrix");
    assert!(
        failures.is_empty(),
        "{} failures; evidence: {}\n{}",
        failures.len(),
        evidence.display(),
        failures.join("\n")
    );
    assert_eq!(rows.len() - 1, 12);
}

#[test]
fn executable_entry_failures_use_sem_006_but_module_check_accepts_them() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let dir = unique_test_dir(&root, "entry");
    for (index, text) in [
        "fn helper() -> i32 { return 0; }",
        "fn main(x: i32) -> i32 { return x; }",
        "fn main() -> bool { return true; }",
        "fn main() -> i8 { return 0; }",
    ]
    .into_iter()
    .enumerate()
    {
        let source = dir.join(format!("invalid-{index}.saen"));
        std::fs::write(&source, text).expect("entry source");
        let module = Command::new(env!("CARGO_BIN_EXE_saenvarc"))
            .arg("check")
            .arg(&source)
            .arg("--kind")
            .arg("module")
            .output()
            .expect("module check");
        assert!(
            module.status.success(),
            "module check failed: {}",
            String::from_utf8_lossy(&module.stderr)
        );
        let executable = Command::new(env!("CARGO_BIN_EXE_saenvarc"))
            .arg("check")
            .arg(&source)
            .arg("--kind")
            .arg("executable")
            .output()
            .expect("executable check");
        assert!(!executable.status.success());
        assert!(String::from_utf8_lossy(&executable.stderr).contains("SAEN-SEM-006"));
    }
}

#[test]
fn entry_006_duplicate_main_keeps_sem_001() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let dir = unique_test_dir(&root, "duplicate");
    let source = dir.join("duplicate.saen");
    std::fs::write(
        &source,
        "fn main() -> i32 { return 0; } fn main() -> unit {}",
    )
    .expect("duplicate source");
    let checked = Command::new(env!("CARGO_BIN_EXE_saenvarc"))
        .arg("check")
        .arg(&source)
        .arg("--kind")
        .arg("executable")
        .output()
        .expect("check duplicate main");
    assert!(!checked.status.success());
    assert!(String::from_utf8_lossy(&checked.stderr).contains("SAEN-SEM-001"));
    assert!(!String::from_utf8_lossy(&checked.stderr).contains("SAEN-SEM-006"));
}

fn compile(
    compiler: &Path,
    source: &Path,
    output: &Path,
    extra: &[&str],
    optimization: &str,
) -> std::process::Output {
    let mut command = Command::new(compiler);
    command
        .arg("build")
        .arg(source)
        .args(extra)
        .arg(optimization)
        .arg("-o")
        .arg(output);
    command.output().expect("run saenvarc")
}

fn sha256(path: &Path) -> String {
    let system_root = std::env::var_os("SystemRoot").expect("SystemRoot");
    let certutil = PathBuf::from(system_root).join("System32/certutil.exe");
    let output = Command::new(certutil)
        .arg("-hashfile")
        .arg(path)
        .arg("SHA256")
        .output()
        .expect("certutil");
    assert!(
        output.status.success(),
        "certutil failed for {}",
        path.display()
    );
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .find(|line| {
            line.trim().len() == 64 && line.trim().bytes().all(|byte| byte.is_ascii_hexdigit())
        })
        .expect("SHA-256 line")
        .trim()
        .to_ascii_lowercase()
}

fn pe_metadata_fingerprint(executable: &Path) -> String {
    let prefix = std::env::var_os("LLVM_SYS_221_PREFIX").expect("LLVM prefix");
    let readobj = PathBuf::from(prefix).join("bin/llvm-readobj.exe");
    let output = Command::new(readobj)
        .arg("--file-headers")
        .arg("--coff-imports")
        .arg(executable)
        .output()
        .expect("llvm-readobj");
    assert!(output.status.success(), "llvm-readobj failed");
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter(|line| {
            let line = line.to_ascii_lowercase();
            line.contains("machine:")
                || line.contains("subsystem:")
                || line.contains("dll name:")
                || line.contains("name:")
        })
        .map(str::trim)
        .collect::<Vec<_>>()
        .join("|")
}

fn csv(value: &str) -> String {
    format!("\"{}\"", value.replace('"', "\"\""))
}

fn unique_test_dir(root: &Path, label: &str) -> PathBuf {
    let base = root.join("target/native-phase16");
    std::fs::create_dir_all(&base).expect("native test root");
    for attempt in 0..100_u32 {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |duration| duration.as_nanos());
        let path = base.join(format!("{label}-{}-{nonce}-{attempt}", std::process::id()));
        match std::fs::create_dir(&path) {
            Ok(()) => return path,
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => panic!("cannot create unique native test directory: {error}"),
        }
    }
    panic!("cannot allocate unique native test directory for {label}");
}
