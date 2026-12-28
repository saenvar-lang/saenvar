#![cfg(feature = "llvm")]

use std::path::PathBuf;

use saenvar_backend_llvm::{LlvmBackend, private_symbol_name};
use saenvar_codegen::{
    CodegenBackend, CodegenErrorKind, CodegenRequest, OptimizationLevel, Target,
};
use saenvar_ir::{IrModule, lower};
use saenvar_lexer::{Source, tokenize};
use saenvar_parser::parse;
use saenvar_sema::analyze;
use saenvar_types::{PointerWidth, TargetProperties, check_types};

fn fixture(text: &str, width: PointerWidth) -> (Source, IrModule) {
    let source = Source::from_bytes("backend-test", text.as_bytes().to_vec()).expect("source");
    let lex = tokenize(&source);
    let parsed = parse(&source, &lex.tokens);
    let semantic = analyze(&source, &lex, &parsed);
    let typed = check_types(
        &source,
        &lex,
        &parsed,
        &semantic,
        TargetProperties::new(width),
    );
    assert!(typed.is_success(), "{:?}", typed.diagnostics);
    let module = lower(&source, &lex, &parsed, &semantic, &typed).expect("verified Core IR");
    (source, module)
}

fn temp_file(name: &str) -> PathBuf {
    let id = format!("{}-{}", std::process::id(), name);
    std::env::temp_dir().join(format!("saenvar-{id}"))
}

#[test]
fn local_llvm_identity_is_exact_and_loaded_from_the_approved_directory() {
    let capabilities = LlvmBackend::new()
        .capabilities()
        .expect("approved local LLVM");
    assert!(capabilities.version.starts_with("22.1.8 ("));
    assert_eq!(capabilities.target, Target::WindowsX86_64Msvc);
    assert_eq!(
        capabilities.object_format,
        saenvar_codegen::ObjectFormat::Coff
    );
}

#[test]
fn verified_saenvar_source_emits_a_coff_object_and_ir_evidence() {
    let (source, module) = fixture("fn main() -> i32 { return 40 + 2; }", PointerWidth::Bits64);
    let object = temp_file("smoke.obj");
    let raw_ir = temp_file("smoke-raw.ll");
    let optimized_ir = temp_file("smoke-opt.ll");
    let output = LlvmBackend::new()
        .emit(&CodegenRequest {
            source: &source,
            module: &module,
            target: Target::WindowsX86_64Msvc,
            optimization: OptimizationLevel::O2,
            object_path: object.clone(),
            unoptimized_ir_path: Some(raw_ir.clone()),
            optimized_ir_path: Some(optimized_ir.clone()),
        })
        .expect("LLVM object emission");
    assert_eq!(output.format, saenvar_codegen::ObjectFormat::Coff);
    assert!(output.bytes > 0);
    assert!(raw_ir.is_file());
    assert!(optimized_ir.is_file());
    let text = std::fs::read_to_string(&optimized_ir).expect("optimized LLVM IR");
    assert!(text.contains(&private_symbol_name(module.functions[0].symbol)));
    assert!(text.contains("x86_64-pc-windows-msvc"));
    for path in [object, raw_ir, optimized_ir] {
        let _ = std::fs::remove_file(path);
    }
}

#[test]
fn backend_rejects_an_incompatible_explicit_pointer_width() {
    let (source, module) = fixture("fn main() -> i32 { return 1; }", PointerWidth::Bits32);
    let result = LlvmBackend::new().emit(&CodegenRequest {
        source: &source,
        module: &module,
        target: Target::WindowsX86_64Msvc,
        optimization: OptimizationLevel::O0,
        object_path: temp_file("wrong-width.obj"),
        unoptimized_ir_path: None,
        optimized_ir_path: None,
    });
    assert_eq!(
        result.expect_err("32-bit module must be rejected").kind,
        CodegenErrorKind::InvalidTargetProperties
    );
}

#[test]
fn backend_reverifies_core_ir_and_does_not_publish_invalid_input() {
    let (source, mut module) = fixture("fn main() -> i32 { return 1; }", PointerWidth::Bits64);
    module.functions[0].blocks[0].terminator = None;
    let object = temp_file("invalid-ir.obj");
    let result = LlvmBackend::new().emit(&CodegenRequest {
        source: &source,
        module: &module,
        target: Target::WindowsX86_64Msvc,
        optimization: OptimizationLevel::O0,
        object_path: object.clone(),
        unoptimized_ir_path: None,
        optimized_ir_path: None,
    });
    assert_eq!(
        result.expect_err("malformed IR must be rejected").kind,
        CodegenErrorKind::InvalidIr
    );
    assert!(!object.exists());
}

#[test]
fn backend_rejects_core_ir_from_another_source_identity() {
    let (source, module) = fixture("fn main() -> i32 { return 1; }", PointerWidth::Bits64);
    let other_source = Source::from_bytes("different-source", source.bytes().to_vec())
        .expect("same bytes under a different source identity");
    let object = temp_file("wrong-source.obj");
    let result = LlvmBackend::new().emit(&CodegenRequest {
        source: &other_source,
        module: &module,
        target: Target::WindowsX86_64Msvc,
        optimization: OptimizationLevel::O0,
        object_path: object.clone(),
        unoptimized_ir_path: None,
        optimized_ir_path: None,
    });
    assert_eq!(
        result
            .expect_err("source identity mismatch must be rejected")
            .kind,
        CodegenErrorKind::InvalidIr
    );
    assert!(!object.exists());
}

#[test]
fn backend_does_not_overwrite_an_existing_object_path() {
    let (source, module) = fixture("fn main() -> i32 { return 1; }", PointerWidth::Bits64);
    let object = temp_file("existing.obj");
    std::fs::write(&object, b"existing sentinel").expect("create existing output");
    let result = LlvmBackend::new().emit(&CodegenRequest {
        source: &source,
        module: &module,
        target: Target::WindowsX86_64Msvc,
        optimization: OptimizationLevel::O0,
        object_path: object.clone(),
        unoptimized_ir_path: None,
        optimized_ir_path: None,
    });
    assert_eq!(
        result.expect_err("existing paths must be preserved").kind,
        CodegenErrorKind::EmissionFailure
    );
    assert_eq!(
        std::fs::read(&object).expect("existing output remains"),
        b"existing sentinel"
    );
    let _ = std::fs::remove_file(object);
}

#[test]
fn backend_handles_the_existing_twenty_thousand_term_frontend_regression() {
    let mut text = String::from("fn main() -> i32 { return ");
    for index in 0..20_000 {
        if index != 0 {
            text.push_str(" + ");
        }
        text.push('1');
    }
    text.push_str("; }");
    let (source, module) = fixture(&text, PointerWidth::Bits64);
    let object = temp_file("twenty-thousand-terms.obj");
    let result = LlvmBackend::new()
        .emit(&CodegenRequest {
            source: &source,
            module: &module,
            target: Target::WindowsX86_64Msvc,
            optimization: OptimizationLevel::O0,
            object_path: object.clone(),
            unoptimized_ir_path: None,
            optimized_ir_path: None,
        })
        .expect("existing flat 20,000-term case should lower within backend limits");
    assert!(result.bytes > 0);
    let _ = std::fs::remove_file(object);
}
