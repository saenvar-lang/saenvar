#![cfg(feature = "llvm")]

use std::fs;
use std::path::PathBuf;
use std::process::{Child, Command, Output, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use saenvar_backend_llvm::LlvmBackend;
use saenvar_codegen::{CodegenBackend, CodegenRequest, OptimizationLevel, Target};
use saenvar_ir::{IrModule, lower};
use saenvar_lexer::{Source, tokenize};
use saenvar_parser::parse;
use saenvar_sema::analyze;
use saenvar_types::{PointerWidth, TargetProperties, check_types};

#[derive(Clone, Copy, Debug)]
enum Expected {
    Value {
        c_expression: &'static str,
        display: &'static str,
    },
    Failure,
    Unit,
}

#[derive(Clone, Copy)]
struct Case {
    id: &'static str,
    source: &'static str,
    source_type: &'static str,
    c_type: &'static str,
    expected: Expected,
}

const fn value_case(
    id: &'static str,
    source: &'static str,
    source_type: &'static str,
    c_type: &'static str,
    c_expression: &'static str,
    display: &'static str,
) -> Case {
    Case {
        id,
        source,
        source_type,
        c_type,
        expected: Expected::Value {
            c_expression,
            display,
        },
    }
}

const fn failure_case(
    id: &'static str,
    source: &'static str,
    source_type: &'static str,
    c_type: &'static str,
) -> Case {
    Case {
        id,
        source,
        source_type,
        c_type,
        expected: Expected::Failure,
    }
}

const fn unit_case(id: &'static str, source: &'static str) -> Case {
    Case {
        id,
        source,
        source_type: "unit",
        c_type: "unit",
        expected: Expected::Unit,
    }
}

const OFFICIAL: [Case; 8] = [
    failure_case(
        "CORE01-EXEC-001",
        "fn main() -> i8 { return 127 + 1; }",
        "i8",
        "signed char",
    ),
    failure_case(
        "CORE01-EXEC-002",
        "fn main() -> i8 { let low: i8 = -128; return -low; }",
        "i8",
        "signed char",
    ),
    value_case(
        "CORE01-EXEC-003",
        "fn main() -> i32 { return (-7 / 3) * 10 + (-7 % 3); }",
        "i32",
        "int",
        "-21",
        "-21",
    ),
    failure_case(
        "CORE01-EXEC-004",
        "fn main() -> i32 { return 4 / 0; }",
        "i32",
        "int",
    ),
    failure_case(
        "CORE01-EXEC-005",
        "fn main() -> i8 { let low: i8 = -128; return low / -1; }",
        "i8",
        "signed char",
    ),
    value_case(
        "CORE01-EXEC-006",
        "fn fail() -> bool { let x: i32 = 1 / 0; return x == 0; } fn main() -> i32 { if false && fail() { return 1; } return 0; }",
        "i32",
        "int",
        "0",
        "0",
    ),
    failure_case(
        "CORE01-EXEC-007",
        "fn fail() -> i32 { return 1 / 0; } fn spin() -> i32 { while true {} return 0; } fn pair(a: i32, b: i32) -> i32 { return a; } fn main() -> i32 { return pair(fail(), spin()); }",
        "i32",
        "int",
    ),
    value_case(
        "CORE01-EXEC-008",
        "fn main() -> i32 { if 2 < 3 && true == true { return 1; } else { return 0; } }",
        "i32",
        "int",
        "1",
        "1",
    ),
];

const ADDITIONAL: &[Case] = &[
    value_case(
        "NATIVE-TYP-I8-MIN",
        "fn main() -> i8 { return -128; }",
        "i8",
        "signed char",
        "-128",
        "-128",
    ),
    value_case(
        "NATIVE-TYP-I16-MAX",
        "fn main() -> i16 { return 32767; }",
        "i16",
        "short",
        "32767",
        "32767",
    ),
    value_case(
        "NATIVE-TYP-I32-MAX",
        "fn main() -> i32 { return 2147483647; }",
        "i32",
        "int",
        "2147483647",
        "2147483647",
    ),
    value_case(
        "NATIVE-TYP-I64-MAX",
        "fn main() -> i64 { return 9223372036854775807; }",
        "i64",
        "long long",
        "9223372036854775807LL",
        "9223372036854775807",
    ),
    value_case(
        "NATIVE-TYP-U8-MAX",
        "fn main() -> u8 { return 255; }",
        "u8",
        "unsigned char",
        "255u",
        "255",
    ),
    value_case(
        "NATIVE-TYP-U16-MAX",
        "fn main() -> u16 { return 65535; }",
        "u16",
        "unsigned short",
        "65535u",
        "65535",
    ),
    value_case(
        "NATIVE-TYP-U32-MAX",
        "fn main() -> u32 { return 4294967295; }",
        "u32",
        "unsigned int",
        "4294967295u",
        "4294967295",
    ),
    value_case(
        "NATIVE-TYP-U64-MAX",
        "fn main() -> u64 { return 18446744073709551615; }",
        "u64",
        "unsigned long long",
        "18446744073709551615ULL",
        "18446744073709551615",
    ),
    value_case(
        "NATIVE-TYP-ISIZE",
        "fn main() -> isize { return -9223372036854775808; }",
        "isize",
        "long long",
        "(-9223372036854775807LL - 1LL)",
        "-9223372036854775808",
    ),
    value_case(
        "NATIVE-TYP-USIZE",
        "fn main() -> usize { return 18446744073709551615; }",
        "usize",
        "unsigned long long",
        "18446744073709551615ULL",
        "18446744073709551615",
    ),
    value_case(
        "NATIVE-TYP-BOOL",
        "fn main() -> bool { return true; }",
        "bool",
        "unsigned char",
        "1",
        "true",
    ),
    unit_case("NATIVE-TYP-UNIT", "fn main() -> unit { return; }"),
    value_case(
        "NATIVE-UNIT-PARAM",
        "fn pass(value: unit) -> i32 { return 9; } fn main() -> i32 { let marker: unit = (); return pass(marker); }",
        "i32",
        "int",
        "9",
        "9",
    ),
    failure_case(
        "NATIVE-I16-ADD-OVERFLOW",
        "fn main() -> i16 { return 32767 + 1; }",
        "i16",
        "short",
    ),
    failure_case(
        "NATIVE-I32-ADD-OVERFLOW",
        "fn main() -> i32 { return 2147483647 + 1; }",
        "i32",
        "int",
    ),
    failure_case(
        "NATIVE-I64-ADD-OVERFLOW",
        "fn main() -> i64 { return 9223372036854775807 + 1; }",
        "i64",
        "long long",
    ),
    failure_case(
        "NATIVE-I16-SUB-UNDERFLOW",
        "fn main() -> i16 { return -32768 - 1; }",
        "i16",
        "short",
    ),
    failure_case(
        "NATIVE-U8-SUB-UNDERFLOW",
        "fn main() -> u8 { return 0 - 1; }",
        "u8",
        "unsigned char",
    ),
    failure_case(
        "NATIVE-U16-MUL-OVERFLOW",
        "fn main() -> u16 { return 65535 * 2; }",
        "u16",
        "unsigned short",
    ),
    failure_case(
        "NATIVE-U32-MUL-OVERFLOW",
        "fn main() -> u32 { return 65536 * 65536; }",
        "u32",
        "unsigned int",
    ),
    failure_case(
        "NATIVE-U64-MUL-OVERFLOW",
        "fn main() -> u64 { return 18446744073709551615 * 2; }",
        "u64",
        "unsigned long long",
    ),
    failure_case(
        "NATIVE-REMAINDER-ZERO",
        "fn main() -> i32 { return 17 % 0; }",
        "i32",
        "int",
    ),
    failure_case(
        "NATIVE-I16-REM-MIN-MINUS1",
        "fn main() -> i16 { let low: i16 = -32768; return low % -1; }",
        "i16",
        "short",
    ),
    value_case(
        "NATIVE-U64-DIVISION",
        "fn main() -> u64 { return 43 / 2; }",
        "u64",
        "unsigned long long",
        "21ULL",
        "21",
    ),
    value_case(
        "NATIVE-SIGNED-COMPARISON",
        "fn main() -> i32 { if -1 < 1 { return 1; } else { return 0; } }",
        "i32",
        "int",
        "1",
        "1",
    ),
    value_case(
        "NATIVE-UNSIGNED-COMPARISON",
        "fn main() -> i32 { let maximum: u64 = 18446744073709551615; if maximum > 0 { return 1; } else { return 0; } }",
        "i32",
        "int",
        "1",
        "1",
    ),
    value_case(
        "NATIVE-MUTABLE-SLOT",
        "fn main() -> i32 { var n: i32 = 2; n = n * 3; return n; }",
        "i32",
        "int",
        "6",
        "6",
    ),
    value_case(
        "NATIVE-SHADOWING",
        "fn main() -> i32 { let x: i32 = 3; { let x: i32 = x + 2; } return x; }",
        "i32",
        "int",
        "3",
        "3",
    ),
    value_case(
        "NATIVE-FORWARD-CALL",
        "fn main() -> i32 { return later(); } fn later() -> i32 { return 42; }",
        "i32",
        "int",
        "42",
        "42",
    ),
    value_case(
        "NATIVE-RECURSION",
        "fn sum(n: i32) -> i32 { if n == 0 { return 0; } else { return n + sum(n - 1); } } fn main() -> i32 { return sum(4); }",
        "i32",
        "int",
        "10",
        "10",
    ),
    value_case(
        "NATIVE-MUTUAL-RECURSION",
        "fn even(n: i32) -> bool { if n == 0 { return true; } else { return odd(n - 1); } } fn odd(n: i32) -> bool { if n == 0 { return false; } else { return even(n - 1); } } fn main() -> i32 { if even(4) { return 1; } else { return 0; } }",
        "i32",
        "int",
        "1",
        "1",
    ),
    value_case(
        "NATIVE-NESTED-LOOPS",
        "fn main() -> i32 { var outer: i32 = 0; var total: i32 = 0; while outer < 3 { outer = outer + 1; var inner: i32 = 0; while inner < 4 { inner = inner + 1; if inner == 2 { continue; } if inner == 4 { break; } total = total + outer + inner; } if outer == 2 { break; } } return total; }",
        "i32",
        "int",
        "14",
        "14",
    ),
    value_case(
        "NATIVE-SHORT-CIRCUIT-OR",
        "fn fail() -> bool { let x: i32 = 1 / 0; return x == 0; } fn main() -> i32 { if true || fail() { return 1; } else { return 0; } }",
        "i32",
        "int",
        "1",
        "1",
    ),
    failure_case(
        "NATIVE-NESTED-FAILURE",
        "fn fail() -> i32 { return 1 / 0; } fn wrap() -> i32 { return fail(); } fn main() -> i32 { return wrap(); }",
        "i32",
        "int",
    ),
    failure_case(
        "NATIVE-I16-MUL-OVERFLOW",
        "fn main() -> i16 { return 200 * 200; }",
        "i16",
        "short",
    ),
    failure_case(
        "NATIVE-U32-ADD-OVERFLOW",
        "fn main() -> u32 { return 4294967295 + 1; }",
        "u32",
        "unsigned int",
    ),
    value_case(
        "NATIVE-CONSTANT-CHAIN",
        "const BASE: i32 = 20; const TOTAL: i32 = BASE + 22; fn main() -> i32 { return TOTAL; }",
        "i32",
        "int",
        "42",
        "42",
    ),
    value_case(
        "NATIVE-STATUS-COLLISION",
        "fn main() -> i32 { return 1; }",
        "i32",
        "int",
        "1",
        "1",
    ),
    failure_case(
        "NATIVE-U8-MUL-OVERFLOW",
        "fn main() -> u8 { return 16 * 16; }",
        "u8",
        "unsigned char",
    ),
    failure_case(
        "NATIVE-I8-SUB-UNDERFLOW",
        "fn main() -> i8 { return -128 - 1; }",
        "i8",
        "signed char",
    ),
    failure_case(
        "NATIVE-I32-SUB-UNDERFLOW",
        "fn main() -> i32 { return -2147483648 - 1; }",
        "i32",
        "int",
    ),
    failure_case(
        "NATIVE-I64-SUB-UNDERFLOW",
        "fn main() -> i64 { return -9223372036854775808 - 1; }",
        "i64",
        "long long",
    ),
    failure_case(
        "NATIVE-U16-SUB-UNDERFLOW",
        "fn main() -> u16 { return 0 - 1; }",
        "u16",
        "unsigned short",
    ),
    failure_case(
        "NATIVE-U32-SUB-UNDERFLOW",
        "fn main() -> u32 { return 0 - 1; }",
        "u32",
        "unsigned int",
    ),
    failure_case(
        "NATIVE-U64-SUB-UNDERFLOW",
        "fn main() -> u64 { return 0 - 1; }",
        "u64",
        "unsigned long long",
    ),
    failure_case(
        "NATIVE-U8-ADD-OVERFLOW",
        "fn main() -> u8 { return 255 + 1; }",
        "u8",
        "unsigned char",
    ),
    failure_case(
        "NATIVE-U16-ADD-OVERFLOW",
        "fn main() -> u16 { return 65535 + 1; }",
        "u16",
        "unsigned short",
    ),
    failure_case(
        "NATIVE-U64-ADD-OVERFLOW",
        "fn main() -> u64 { return 18446744073709551615 + 1; }",
        "u64",
        "unsigned long long",
    ),
    failure_case(
        "NATIVE-I8-MUL-OVERFLOW",
        "fn main() -> i8 { return 100 * 2; }",
        "i8",
        "signed char",
    ),
    failure_case(
        "NATIVE-I32-MUL-OVERFLOW",
        "fn main() -> i32 { return 2147483647 * 2; }",
        "i32",
        "int",
    ),
    failure_case(
        "NATIVE-I64-MUL-OVERFLOW",
        "fn main() -> i64 { return 9223372036854775807 * 2; }",
        "i64",
        "long long",
    ),
    failure_case(
        "NATIVE-I16-DIV-MIN-MINUS1",
        "fn main() -> i16 { let low: i16 = -32768; return low / -1; }",
        "i16",
        "short",
    ),
    failure_case(
        "NATIVE-I32-DIV-MIN-MINUS1",
        "fn main() -> i32 { let low: i32 = -2147483648; return low / -1; }",
        "i32",
        "int",
    ),
    failure_case(
        "NATIVE-I64-DIV-MIN-MINUS1",
        "fn main() -> i64 { let low: i64 = -9223372036854775808; return low / -1; }",
        "i64",
        "long long",
    ),
    failure_case(
        "NATIVE-I8-REM-MIN-MINUS1",
        "fn main() -> i8 { let low: i8 = -128; return low % -1; }",
        "i8",
        "signed char",
    ),
    failure_case(
        "NATIVE-I32-REM-MIN-MINUS1",
        "fn main() -> i32 { let low: i32 = -2147483648; return low % -1; }",
        "i32",
        "int",
    ),
    failure_case(
        "NATIVE-I64-REM-MIN-MINUS1",
        "fn main() -> i64 { let low: i64 = -9223372036854775808; return low % -1; }",
        "i64",
        "long long",
    ),
    value_case(
        "NATIVE-U64-REMAINDER",
        "fn main() -> u64 { return 43 % 5; }",
        "u64",
        "unsigned long long",
        "3ULL",
        "3",
    ),
];

#[test]
#[ignore = "run explicitly with the approved local LLVM and native harness tools"]
fn native_official_execution_matrix_o0_o2() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let llvm_prefix = PathBuf::from(env!("SAENVAR_LLVM_EXPECTED_PREFIX"));
    let clang = llvm_prefix.join("bin/clang-cl.exe");
    let lld = llvm_prefix.join("bin/lld-link.exe");
    let readobj = llvm_prefix.join("bin/llvm-readobj.exe");
    let objdump = llvm_prefix.join("bin/llvm-objdump.exe");
    let nm = llvm_prefix.join("bin/llvm-nm.exe");
    let sdk_root = PathBuf::from(
        std::env::var_os("SAENVAR_WINDOWS_SDK_ROOT")
            .expect("the local launcher must provide SAENVAR_WINDOWS_SDK_ROOT"),
    );
    let sdk_version = std::env::var("SAENVAR_WINDOWS_SDK_VERSION")
        .expect("the local launcher must provide SAENVAR_WINDOWS_SDK_VERSION");
    let kernel32 = sdk_root.join(format!("Lib/{sdk_version}/um/x64/kernel32.lib"));
    for tool in [&clang, &lld, &readobj, &objdump, &nm, &kernel32] {
        assert!(
            tool.is_file(),
            "required local harness tool is missing: {}",
            tool.display()
        );
    }

    let output_root = root.join(format!("target/native-phase15/run-{}", std::process::id()));
    fs::create_dir_all(&output_root).expect("native evidence directory");
    let mut rows = vec!["TestClass,CaseID,SourceType,HarnessCType,Optimization,OutcomeExpected,OutcomeObserved,CompileExit,LinkExit,RunExit,TimedOut,CompileMs,LinkMs,RunMs,ObjectBytes,ObjectSHA256,ObjectFormat,Architecture,Sections,DefinedSymbols,UndefinedSymbols,Relocations,SourceSHA256,CompileCommand,LinkCommand,RunCommand".to_owned()];

    for case in OFFICIAL.iter().chain(ADDITIONAL.iter()).copied() {
        for (label, optimization) in [("O0", OptimizationLevel::O0), ("O2", OptimizationLevel::O2)]
        {
            let source = Source::from_bytes(case.id, case.source.as_bytes().to_vec())
                .expect("official source bytes");
            let lexical = tokenize(&source);
            assert!(
                !lexical.has_errors(),
                "{} lexer diagnostics: {:?}",
                case.id,
                lexical.diagnostics
            );
            let parsed = parse(&source, &lexical.tokens);
            assert!(
                parsed.diagnostics.is_empty(),
                "{} parser diagnostics: {:?}",
                case.id,
                parsed.diagnostics
            );
            let semantic = analyze(&source, &lexical, &parsed);
            assert!(
                !semantic.has_errors(),
                "{} semantic diagnostics: {:?}",
                case.id,
                semantic.diagnostics
            );
            let typed = check_types(
                &source,
                &lexical,
                &parsed,
                &semantic,
                TargetProperties::new(PointerWidth::Bits64),
            );
            assert!(
                typed.is_success(),
                "{} type diagnostics: {:?}",
                case.id,
                typed.diagnostics
            );
            let module: IrModule = lower(&source, &lexical, &parsed, &semantic, &typed)
                .expect("official source must produce verified Core IR");

            let case_dir = output_root.join(format!("{}-{label}", case.id));
            fs::create_dir_all(&case_dir).expect("case output directory");
            let mut core_ir_text = String::new();
            saenvar_ir::write_ir(&module, &mut core_ir_text).expect("print verified Core IR");
            fs::write(case_dir.join("module.core.ir"), core_ir_text)
                .expect("write Core IR inspection evidence");
            let object = case_dir.join("module.obj");
            let raw_ir = case_dir.join("module.raw.ll");
            let optimized_ir = case_dir.join("module.optimized.ll");
            let emitted = LlvmBackend::new()
                .emit(&CodegenRequest {
                    source: &source,
                    module: &module,
                    target: Target::WindowsX86_64Msvc,
                    optimization,
                    object_path: object.clone(),
                    unoptimized_ir_path: Some(raw_ir),
                    optimized_ir_path: Some(optimized_ir),
                })
                .unwrap_or_else(|error| panic!("{} {label} backend error: {error:?}", case.id));

            let inspection = run_bounded(
                Command::new(&readobj)
                    .args(["--file-headers", "--sections", "--symbols", "--relocations"])
                    .arg(&object),
                Duration::from_secs(30),
            );
            assert_success(&inspection, &format!("{} {label} llvm-readobj", case.id));
            let inspection_text = String::from_utf8_lossy(&inspection.output.stdout).into_owned();
            assert!(
                inspection_text.contains("IMAGE_FILE_MACHINE_AMD64"),
                "{} {label} object is not AMD64 COFF: {inspection_text}",
                case.id
            );
            let sections = section_names(&inspection_text);
            let relocs = inspection_text
                .lines()
                .filter(|line| {
                    line.trim_start().starts_with("Type:") && line.contains("IMAGE_REL_")
                })
                .count();
            let symbols = run_bounded(
                Command::new(&nm).arg("--defined-only").arg(&object),
                Duration::from_secs(30),
            );
            assert_success(&symbols, &format!("{} {label} llvm-nm", case.id));
            let symbols_text = String::from_utf8_lossy(&symbols.output.stdout).into_owned();
            assert!(
                symbols_text.contains("__saenvar_fn_"),
                "{} {label} has no generated function symbol",
                case.id
            );
            let undefined = run_bounded(
                Command::new(&nm).arg("--undefined-only").arg(&object),
                Duration::from_secs(30),
            );
            assert_success(
                &undefined,
                &format!("{} {label} llvm-nm undefined", case.id),
            );
            let undefined_text = String::from_utf8_lossy(&undefined.output.stdout)
                .trim()
                .to_owned();
            assert!(
                undefined_text.is_empty(),
                "{} {label} object has unresolved dependencies: {undefined_text}",
                case.id
            );
            let disassembly = run_bounded(
                Command::new(&objdump).args(["-d"]).arg(&object),
                Duration::from_secs(30),
            );
            assert_success(&disassembly, &format!("{} {label} llvm-objdump", case.id));
            assert!(
                !disassembly.output.stdout.is_empty(),
                "{} {label} has no disassembly",
                case.id
            );

            let harness_source = case_dir.join("harness.c");
            let source_path = case_dir.join("input.sv");
            let harness_object = case_dir.join("harness.obj");
            let executable = case_dir.join("harness.exe");
            fs::write(&source_path, case.source).expect("preserve exact official fixture input");
            fs::write(
                &harness_source,
                harness_text(&module, case.c_type, case.expected),
            )
            .expect("write minimal native harness");
            let compile = run_bounded(
                Command::new(&clang)
                    .args([
                        "--target=x86_64-pc-windows-msvc",
                        "/nologo",
                        "/c",
                        "/GS-",
                        "/Zl",
                    ])
                    .arg(format!("/Fo{}", harness_object.display()))
                    .arg(&harness_source),
                Duration::from_secs(30),
            );
            assert_success(&compile, &format!("{} {label} compile harness", case.id));
            let link = run_bounded(
                Command::new(&lld)
                    .args([
                        "/nologo",
                        "/subsystem:console",
                        "/entry:saenvar_test_entry",
                        "/nodefaultlib",
                        "/machine:x64",
                    ])
                    .arg(format!("/out:{}", executable.display()))
                    .arg(&harness_object)
                    .arg(&object)
                    .arg(&kernel32),
                Duration::from_secs(30),
            );
            assert_success(&link, &format!("{} {label} link harness", case.id));
            let execution = run_bounded(&mut Command::new(&executable), Duration::from_secs(2));
            let (observed, result_matches) = decode_observation(case, &execution.output.stdout);
            assert!(
                !execution.timed_out,
                "{} {label} native harness timed out",
                case.id
            );
            assert_eq!(
                execution.output.status.code(),
                Some(0),
                "{} {label} native harness failed: {:?}",
                case.id,
                execution.output
            );
            assert!(
                result_matches,
                "{} {label} observed {observed}, expected {:?}",
                case.id, case.expected
            );
            let object_hash = sha256_file(&object);
            let source_hash = sha256_file(&source_path);
            let compile_command = format!(
                "{} --target=x86_64-pc-windows-msvc /nologo /c /GS- /Zl /Fo{} {}",
                clang.display(),
                harness_object.display(),
                harness_source.display()
            );
            let link_command = format!(
                "{} /nologo /subsystem:console /entry:saenvar_test_entry /nodefaultlib /machine:x64 /out:{} {} {} {}",
                lld.display(),
                executable.display(),
                harness_object.display(),
                object.display(),
                kernel32.display()
            );
            let run_command = format!("{} (timeout=2s)", executable.display());
            let test_class = if case.id.starts_with("CORE01-EXEC-") {
                "official"
            } else {
                "additional"
            };
            rows.push(format!("{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},COFF,x86_64,\"{}\",\"{}\",\"{}\",{},\"{}\",\"{}\",\"{}\",\"{}\"",
                test_class,
                case.id,
                case.source_type,
                case.c_type,
                label,
                expected_text(case.expected),
                observed.replace('"', "\"\""),
                compile.output.status.code().unwrap_or(-1),
                link.output.status.code().unwrap_or(-1),
                execution.output.status.code().unwrap_or(-1),
                execution.timed_out,
                compile.elapsed_ms,
                link.elapsed_ms,
                execution.elapsed_ms,
                emitted.bytes,
                object_hash,
                sections.replace('"', "\"\""),
                symbols_text.trim().replace('\r', "").replace('\n', ";").replace('"', "\"\""),
                undefined_text.replace('"', "\"\""),
                relocs,
                source_hash,
                compile_command.replace('"', "\"\""),
                link_command.replace('"', "\"\""),
                run_command.replace('"', "\"\""),
            ));
        }
    }

    run_reproducibility_evidence(&root, &llvm_prefix, &clang, &lld, &readobj, &kernel32);
    let evidence = root.join("docs/reports/PHASE_1_5_NATIVE_RUN_MATRIX.csv");
    fs::write(evidence, rows.join("\n") + "\n").expect("write native run matrix");
}

fn run_reproducibility_evidence(
    root: &std::path::Path,
    llvm_prefix: &std::path::Path,
    clang: &std::path::Path,
    lld: &std::path::Path,
    readobj: &std::path::Path,
    kernel32: &std::path::Path,
) {
    let case = value_case(
        "NATIVE-REPRO-001",
        "fn main() -> i32 { return 40 + 2; }",
        "i32",
        "int",
        "42",
        "42",
    );
    let source = Source::from_bytes(case.id, case.source.as_bytes().to_vec()).expect("source");
    let lexical = tokenize(&source);
    let parsed = parse(&source, &lexical.tokens);
    let semantic = analyze(&source, &lexical, &parsed);
    let typed = check_types(
        &source,
        &lexical,
        &parsed,
        &semantic,
        TargetProperties::new(PointerWidth::Bits64),
    );
    assert!(
        typed.is_success(),
        "repro source type check: {:?}",
        typed.diagnostics
    );
    let module = lower(&source, &lexical, &parsed, &semantic, &typed).expect("verified IR");
    let output_root = root.join(format!(
        "target/native-phase15/repro-{}",
        std::process::id()
    ));
    fs::create_dir_all(&output_root).expect("reproducibility evidence directory");
    let source_path = output_root.join("input.sv");
    fs::write(&source_path, case.source).expect("repro source fixture");
    let source_hash = sha256_file(&source_path);
    let mut rows = vec!["Optimization,Generation,SourceSHA256,RawIRSHA256,OptimizedIRSHA256,ObjectSHA256,ObjectBytes,MetadataSHA256,FunctionalResult,CompileExit,LinkExit,RunExit,TimedOut,IRTextIdenticalToPeer,MetadataIdenticalToPeer,ObjectBytesIdenticalToPeer,LLVMVersion,LLVMConfigPath".to_owned()];

    for (label, optimization) in [("O0", OptimizationLevel::O0), ("O2", OptimizationLevel::O2)] {
        let mut observations = Vec::new();
        for generation in 1..=2 {
            let directory = output_root.join(format!("{label}-generation-{generation}"));
            fs::create_dir_all(&directory).expect("repro generation directory");
            let object = directory.join("module.obj");
            let raw_ir = directory.join("module.raw.ll");
            let optimized_ir = directory.join("module.optimized.ll");
            let emitted = LlvmBackend::new()
                .emit(&CodegenRequest {
                    source: &source,
                    module: &module,
                    target: Target::WindowsX86_64Msvc,
                    optimization,
                    object_path: object.clone(),
                    unoptimized_ir_path: Some(raw_ir.clone()),
                    optimized_ir_path: Some(optimized_ir.clone()),
                })
                .expect("repro object emission");
            let raw_text = fs::read(&raw_ir).expect("read raw LLVM IR");
            let optimized_text = fs::read(&optimized_ir).expect("read optimized LLVM IR");
            let inspection = run_bounded(
                Command::new(readobj)
                    .args(["--file-headers", "--sections", "--symbols", "--relocations"])
                    .arg(&object),
                Duration::from_secs(30),
            );
            assert_success(&inspection, "repro llvm-readobj");
            let metadata_text = String::from_utf8_lossy(&inspection.output.stdout);
            // llvm-readobj embeds the temporary object path in its file label. Replace that
            // path and compare all remaining header, section, symbol, and relocation records.
            let object_label = object.to_string_lossy();
            let metadata = metadata_text
                .replace(object_label.as_ref(), "<object>")
                .into_bytes();

            let harness_source = directory.join("harness.c");
            let harness_object = directory.join("harness.obj");
            let executable = directory.join("harness.exe");
            fs::write(
                &harness_source,
                harness_text(&module, case.c_type, case.expected),
            )
            .expect("write reproducibility harness");
            let compile = run_bounded(
                Command::new(clang)
                    .args([
                        "--target=x86_64-pc-windows-msvc",
                        "/nologo",
                        "/c",
                        "/GS-",
                        "/Zl",
                    ])
                    .arg(format!("/Fo{}", harness_object.display()))
                    .arg(&harness_source),
                Duration::from_secs(30),
            );
            assert_success(&compile, "repro compile harness");
            let link = run_bounded(
                Command::new(lld)
                    .args([
                        "/nologo",
                        "/subsystem:console",
                        "/entry:saenvar_test_entry",
                        "/nodefaultlib",
                        "/machine:x64",
                    ])
                    .arg(format!("/out:{}", executable.display()))
                    .arg(&harness_object)
                    .arg(&object)
                    .arg(kernel32),
                Duration::from_secs(30),
            );
            assert_success(&link, "repro link harness");
            let execution = run_bounded(&mut Command::new(&executable), Duration::from_secs(2));
            let (observed, matches) = decode_observation(case, &execution.output.stdout);
            assert!(!execution.timed_out, "repro native execution timed out");
            assert_eq!(
                execution.output.status.code(),
                Some(0),
                "repro harness failed"
            );
            assert!(matches, "repro native result mismatch: {observed}");
            observations.push((
                raw_text,
                optimized_text,
                metadata,
                sha256_file(&object),
                emitted.bytes,
                observed,
                compile,
                link,
                execution,
            ));
        }
        let peer = &observations[0];
        let raw_equal = peer.0 == observations[1].0;
        let optimized_equal = peer.1 == observations[1].1;
        let metadata_equal = peer.2 == observations[1].2;
        let object_equal = peer.3 == observations[1].3;
        let functional_equal = peer.5 == observations[1].5;
        assert!(
            raw_equal && optimized_equal,
            "independent LLVM IR generation differed for {label}"
        );
        assert!(
            metadata_equal,
            "independent object metadata differed for {label}"
        );
        assert!(
            functional_equal,
            "independent native results differed for {label}"
        );
        for (index, generation) in observations.iter().enumerate() {
            rows.push(format!(
                "{label},{},{},{},{},{},{},{},{},{},{},{},{},true,true,{},{},{}",
                index + 1,
                source_hash,
                sha256_bytes(&generation.0),
                sha256_bytes(&generation.1),
                generation.3,
                generation.4,
                sha256_bytes(&generation.2),
                generation.5,
                generation.6.output.status.code().unwrap_or(-1),
                generation.7.output.status.code().unwrap_or(-1),
                generation.8.output.status.code().unwrap_or(-1),
                generation.8.timed_out,
                object_equal,
                "22.1.8",
                llvm_prefix.join("bin/llvm-config.exe").display(),
            ));
        }
    }
    let evidence = root.join("docs/reports/PHASE_1_5_REPRODUCIBILITY.csv");
    fs::write(evidence, rows.join("\n") + "\n").expect("write reproducibility CSV");
}

fn sha256_bytes(bytes: &[u8]) -> String {
    let path = std::env::temp_dir().join(format!(
        "saenvar-sha-{}-{}.tmp",
        std::process::id(),
        bytes.len()
    ));
    fs::write(&path, bytes).expect("write hash input");
    let result = sha256_file(&path);
    let _ = fs::remove_file(path);
    result
}

struct BoundedOutput {
    output: Output,
    timed_out: bool,
    elapsed_ms: u128,
}

fn run_bounded(command: &mut Command, timeout: Duration) -> BoundedOutput {
    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    let started = Instant::now();
    let mut child: Child = command
        .spawn()
        .unwrap_or_else(|error| panic!("failed to start {:?}: {error}", command));
    loop {
        match child.try_wait() {
            Ok(Some(_)) => {
                return BoundedOutput {
                    output: child.wait_with_output().expect("capture process output"),
                    timed_out: false,
                    elapsed_ms: started.elapsed().as_millis(),
                };
            }
            Ok(None) if started.elapsed() < timeout => thread::sleep(Duration::from_millis(10)),
            Ok(None) => {
                let _ = child.kill();
                return BoundedOutput {
                    output: child
                        .wait_with_output()
                        .expect("capture timed-out process output"),
                    timed_out: true,
                    elapsed_ms: started.elapsed().as_millis(),
                };
            }
            Err(error) => panic!("failed waiting for {:?}: {error}", command),
        }
    }
}

fn assert_success(result: &BoundedOutput, label: &str) {
    assert!(!result.timed_out, "{label} timed out");
    assert!(
        result.output.status.success(),
        "{label} failed with {:?}: {}",
        result.output.status.code(),
        String::from_utf8_lossy(&result.output.stderr)
    );
}

fn harness_text(module: &IrModule, c_type: &str, expected: Expected) -> String {
    let main = module
        .functions
        .iter()
        .find(|function| function.name == "main")
        .expect("official main function");
    let symbol = saenvar_backend_llvm::private_symbol_name(main.symbol);
    let comparison = match expected {
        Expected::Value { c_expression, .. } => {
            format!("if (status == 0 && result == ({c_type})({c_expression})) ExitProcess(0);")
        }
        Expected::Failure => {
            format!("if (status == 1 && result == ({c_type})0x55) ExitProcess(0);")
        }
        Expected::Unit => "if (status == 0) ExitProcess(0);".to_owned(),
    };
    let (declaration, invocation, result_decl, output) = if matches!(expected, Expected::Unit) {
        (
            format!("extern int {symbol}(void);"),
            format!("{symbol}()"),
            String::new(),
            String::new(),
        )
    } else {
        (
            format!("extern int {symbol}({c_type} *out_value);"),
            format!("{symbol}(&result)"),
            format!("{c_type} result = ({c_type})0x55;"),
            "if (status == 0) write_bytes(&result, (unsigned long)sizeof(result));".to_owned(),
        )
    };
    format!(
        "__declspec(dllimport) __declspec(noreturn) void __stdcall ExitProcess(unsigned int);\n__declspec(dllimport) void *__stdcall GetStdHandle(unsigned long);\n__declspec(dllimport) int __stdcall WriteFile(void *, const void *, unsigned long, unsigned long *, void *);\nstatic void write_bytes(const void *data, unsigned long size) {{ unsigned long written = 0; (void)WriteFile(GetStdHandle((unsigned long)-11), data, size, &written, 0); }}\n{declaration}\nvoid saenvar_test_entry(void) {{ {result_decl} int status = {invocation}; write_bytes(&status, (unsigned long)sizeof(status)); {output} {comparison} ExitProcess(101u + (unsigned int)status); }}\n"
    )
}

fn expected_text(expected: Expected) -> String {
    match expected {
        Expected::Value { display, .. } => display.to_owned(),
        Expected::Failure => "ArithmeticFailure".to_owned(),
        Expected::Unit => "unit".to_owned(),
    }
}

fn decode_observation(case: Case, bytes: &[u8]) -> (String, bool) {
    if bytes.len() < 4 {
        return (format!("truncated status: {} bytes", bytes.len()), false);
    }
    let status = i32::from_le_bytes(bytes[..4].try_into().expect("four status bytes"));
    match case.expected {
        Expected::Failure => (
            if status == 1 && bytes.len() == 4 {
                "ArithmeticFailure (no result exposed)".to_owned()
            } else {
                format!(
                    "status={status}, payload={} bytes",
                    bytes.len().saturating_sub(4)
                )
            },
            status == 1 && bytes.len() == 4,
        ),
        Expected::Unit => (
            format!("unit status={status}"),
            status == 0 && bytes.len() == 4,
        ),
        Expected::Value { display, .. } => {
            if status != 0 || bytes.len() < 5 {
                return (
                    format!(
                        "status={status}, payload={} bytes",
                        bytes.len().saturating_sub(4)
                    ),
                    false,
                );
            }
            let raw = &bytes[4..];
            if case.source_type == "bool" {
                let value = raw[0] != 0;
                (value.to_string(), value.to_string() == display)
            } else {
                let is_signed = matches!(case.source_type, "i8" | "i16" | "i32" | "i64" | "isize");
                let value = if is_signed {
                    decode_signed(raw)
                } else {
                    decode_unsigned(raw).to_string()
                };
                (value.clone(), value == display)
            }
        }
    }
}

fn decode_unsigned(bytes: &[u8]) -> u128 {
    let mut value = 0u128;
    for (index, byte) in bytes.iter().take(16).enumerate() {
        value |= (*byte as u128) << (index * 8);
    }
    value
}

fn decode_signed(bytes: &[u8]) -> String {
    let raw = decode_unsigned(bytes);
    let width = (bytes.len().min(16) * 8) as u32;
    let signed = if width == 128 {
        raw as i128
    } else if width > 0 && (raw & (1u128 << (width - 1))) != 0 {
        (raw | (!0u128 << width)) as i128
    } else {
        raw as i128
    };
    signed.to_string()
}

fn section_names(text: &str) -> String {
    text.lines()
        .filter_map(|line| {
            let trimmed = line.trim();
            if trimmed.starts_with("Name:") {
                trimmed.strip_prefix("Name:").map(str::trim)
            } else {
                None
            }
        })
        .collect::<Vec<_>>()
        .join(";")
}

fn sha256_file(path: &std::path::Path) -> String {
    use std::process::Command;
    let output = Command::new("certutil.exe")
        .arg("-hashfile")
        .arg(path)
        .arg("SHA256")
        .output()
        .expect("certutil.exe");
    assert!(output.status.success(), "certutil failed");
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .find(|line| {
            line.trim().len() == 64 && line.trim().bytes().all(|byte| byte.is_ascii_hexdigit())
        })
        .expect("SHA-256 text")
        .trim()
        .to_ascii_lowercase()
}
