#![cfg(feature = "llvm")]

use std::fmt::Write as _;
use std::path::PathBuf;

use saenvar_backend_llvm::LlvmBackend;
use saenvar_codegen::{CodegenBackend, CodegenRequest, OptimizationLevel, Target};
use saenvar_ir::{lower, verify, write_ir};
use saenvar_lexer::{Source, tokenize};
use saenvar_parser::parse;
use saenvar_sema::analyze;
use saenvar_types::{PointerWidth, TargetProperties, check_types};

#[test]
fn first_program_emits_source_linked_core_and_llvm_ir_evidence() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let source_path = root.join("examples/first_program.saen");
    let source = Source::from_file(&source_path).expect("reference source");
    let lexical = tokenize(&source);
    assert!(!lexical.has_errors(), "{:?}", lexical.diagnostics);
    let parsed = parse(&source, &lexical.tokens);
    assert!(!parsed.has_errors(), "{:?}", parsed.diagnostics);
    let semantic = analyze(&source, &lexical, &parsed);
    assert!(semantic.is_success(), "{:?}", semantic.diagnostics);
    let typed = check_types(
        &source,
        &lexical,
        &parsed,
        &semantic,
        TargetProperties::new(PointerWidth::Bits64),
    );
    assert!(typed.is_success(), "{:?}", typed.diagnostics);
    let module =
        lower(&source, &lexical, &parsed, &semantic, &typed).expect("first program lowering");
    verify(&module, &source).expect("first program Core IR verification");

    let mut rendered_ir = String::new();
    write_ir(&module, &mut rendered_ir).expect("render Core IR");
    let base = root.join(format!(
        "target/phase16-evidence/first-program-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos()
    ));
    std::fs::create_dir_all(&base).expect("evidence directory");
    std::fs::write(base.join("core-ir.txt"), rendered_ir).expect("write Core IR evidence");

    let backend = LlvmBackend::new();
    let o0 = backend
        .emit(&CodegenRequest {
            source: &source,
            module: &module,
            target: Target::WindowsX86_64Msvc,
            optimization: OptimizationLevel::O0,
            object_path: base.join("first-program-o0.obj"),
            unoptimized_ir_path: Some(base.join("llvm-o0.ll")),
            optimized_ir_path: None,
        })
        .expect("first program O0 COFF emission");
    let emitted = backend
        .emit(&CodegenRequest {
            source: &source,
            module: &module,
            target: Target::WindowsX86_64Msvc,
            optimization: OptimizationLevel::O2,
            object_path: base.join("first-program.obj"),
            unoptimized_ir_path: Some(base.join("llvm-unoptimized.ll")),
            optimized_ir_path: Some(base.join("llvm-optimized.ll")),
        })
        .expect("first program COFF emission");
    assert_eq!(emitted.format, saenvar_codegen::ObjectFormat::Coff);
    let mut summary = String::new();
    writeln!(summary, "target={}", emitted.target.triple()).expect("summary");
    writeln!(summary, "format={:?}", emitted.format).expect("summary");
    writeln!(summary, "backend={}", emitted.backend).expect("summary");
    writeln!(summary, "o0_bytes={}", o0.bytes).expect("summary");
    writeln!(summary, "o2_bytes={}", emitted.bytes).expect("summary");
    writeln!(summary, "dependencies={:?}", emitted.runtime_dependencies).expect("summary");
    std::fs::write(base.join("emission.txt"), summary).expect("write emission summary");
}
