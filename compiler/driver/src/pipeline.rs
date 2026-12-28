use std::io::Write;
use std::path::Path;

use saenvar_ir::{IrModule, lower, verify};
use saenvar_lexer::{LexOutput, Severity, Source, SourceError, tokenize};
use saenvar_parser::{ParseOutput, parse};
use saenvar_sema::{AnalysisStatus, SemanticOutput, analyze};
use saenvar_types::{
    PointerWidth, TargetProperties, TypeCheckOutput, TypeCheckStatus, check_types,
};

use crate::cli::ProgramKind;
use crate::diagnostics::{DriverDiagnostic, render_driver, render_stage};
use crate::entry_point::{EntryPoint, validate_entry_point};

pub struct PreparedProgram {
    pub source: Source,
    pub lexical: LexOutput,
    pub parsed: ParseOutput,
    pub semantic: SemanticOutput,
    pub typed: TypeCheckOutput,
    pub ir: IrModule,
    pub entry: Option<EntryPoint>,
}

/// Runs every source-dependent stage through Core IR verification.
pub fn prepare_program(
    path: &Path,
    kind: ProgramKind,
    stderr: &mut impl Write,
) -> Result<PreparedProgram, i32> {
    let source = match Source::from_file(path) {
        Ok(source) => source,
        Err(error) => {
            let diagnostic = DriverDiagnostic::error(
                "SAEN-DRV-002",
                "source loading",
                source_error_message(path, error),
                None,
            );
            render_driver(None, &diagnostic, stderr);
            return Err(1);
        }
    };
    let lexical = tokenize(&source);
    render_stage(&source, &lexical.diagnostics, stderr);
    if lexical.has_errors() {
        if let Some(failure) = lexical.failure {
            render_internal(
                &source,
                "lexical analysis",
                &format!("lexer stopped: {failure:?}"),
                stderr,
            );
        }
        return Err(1);
    }

    let parsed = parse(&source, &lexical.tokens);
    render_stage(&source, &parsed.diagnostics, stderr);
    if parsed.has_errors() {
        if let Some(failure) = parsed.failure {
            render_internal(
                &source,
                "parsing",
                &format!("parser stopped: {failure:?}"),
                stderr,
            );
        }
        return Err(1);
    }

    let semantic = analyze(&source, &lexical, &parsed);
    render_stage(&source, &semantic.diagnostics, stderr);
    if semantic.status != AnalysisStatus::Complete {
        if semantic.diagnostics.is_empty() {
            render_internal(
                &source,
                "semantic analysis",
                &format!("semantic analysis did not complete: {:?}", semantic.failure),
                stderr,
            );
        }
        return Err(1);
    }

    let target_properties = TargetProperties::new(PointerWidth::Bits64);
    let typed = check_types(&source, &lexical, &parsed, &semantic, target_properties);
    render_stage(&source, &typed.diagnostics, stderr);
    if typed.status != TypeCheckStatus::Complete {
        if typed.diagnostics.is_empty() {
            render_internal(
                &source,
                "type checking",
                &format!("type checking did not complete: {:?}", typed.failure),
                stderr,
            );
        }
        return Err(1);
    }

    let entry = if kind == ProgramKind::Executable {
        let Some(tree) = parsed.tree.as_ref() else {
            render_internal(
                &source,
                "entry-point validation",
                "syntax tree is missing",
                stderr,
            );
            return Err(1);
        };
        match validate_entry_point(&source, tree, &semantic) {
            Ok(entry) => Some(entry),
            Err(diagnostic) => {
                render_driver(Some(&source), &diagnostic, stderr);
                return Err(1);
            }
        }
    } else {
        None
    };

    let ir = match lower(&source, &lexical, &parsed, &semantic, &typed) {
        Ok(module) => module,
        Err(errors) => {
            render_internal(
                &source,
                "Core IR lowering",
                &format_ir_errors(&errors),
                stderr,
            );
            return Err(1);
        }
    };
    if let Err(errors) = verify(&ir, &source) {
        render_internal(
            &source,
            "Core IR verification",
            &format_ir_errors(&errors),
            stderr,
        );
        return Err(1);
    }

    Ok(PreparedProgram {
        source,
        lexical,
        parsed,
        semantic,
        typed,
        ir,
        entry,
    })
}

fn source_error_message(path: &Path, error: SourceError) -> String {
    match error {
        SourceError::TooLarge {
            limit,
            actual_at_least,
        } => format!(
            "source `{}` exceeds the {} byte limit (at least {} bytes)",
            path.display(),
            limit,
            actual_at_least
        ),
        SourceError::IdentityExhausted => "source identity space is exhausted".to_owned(),
        SourceError::Read { message, .. } => {
            format!("cannot read source `{}`: {message}", path.display())
        }
        SourceError::Allocation => "cannot allocate the bounded source buffer".to_owned(),
    }
}

fn render_internal(source: &Source, stage: &'static str, message: &str, stderr: &mut impl Write) {
    render_driver(
        Some(source),
        &DriverDiagnostic::error("SAEN-ICE-001", stage, message, Some(source.eof_span())),
        stderr,
    );
}

fn format_ir_errors(errors: &[saenvar_ir::IrError]) -> String {
    let mut message = String::from("Core IR validation failed");
    for error in errors.iter().take(8) {
        message.push_str("; ");
        message.push_str(&format!("{:?}", error.kind));
    }
    if errors.len() > 8 {
        message.push_str("; additional IR errors omitted");
    }
    message
}

#[allow(dead_code)]
fn _warning_severity_is_nonfatal(severity: Severity) -> bool {
    severity != Severity::Error
}
