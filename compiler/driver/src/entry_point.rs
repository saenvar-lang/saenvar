use saenvar_ast::{ItemKind, SyntaxTree};
use saenvar_lexer::{PrimitiveType, Source};
use saenvar_sema::{AnalysisStatus, DeclarationNode, SemanticOutput, SymbolId};

use crate::diagnostics::{DriverDiagnostic, DriverRule};

pub const ENTRY_DIAGNOSTIC: &str = "SAEN-SEM-006";
pub const DUPLICATE_DIAGNOSTIC: &str = "SAEN-SEM-001";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EntryResult {
    I32,
    Unit,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EntryPoint {
    pub symbol: SymbolId,
    pub result: EntryResult,
    pub item_index: usize,
}

/// Validates the source-level entry convention for executable units only.
pub fn validate_entry_point(
    source: &Source,
    tree: &SyntaxTree,
    semantic: &SemanticOutput,
) -> Result<EntryPoint, DriverDiagnostic> {
    if semantic.source_id != source.id() || semantic.status != AnalysisStatus::Complete {
        return Err(DriverDiagnostic::error(
            "SAEN-ICE-001",
            "entry-point validation",
            "entry-point validation received inconsistent semantic results",
            Some(tree.span()),
        ));
    }

    let mut matches = Vec::new();
    for (item_index, item) in tree.items().iter().enumerate() {
        let ItemKind::Function(function) = &item.kind else {
            continue;
        };
        if source.slice(function.name.span).ok() == Some("main") {
            matches.push((item_index, function));
        }
    }
    if matches.is_empty() {
        return Err(entry_diagnostic(
            "executable compilation requires one `main` function",
            Some(source.eof_span()),
        ));
    }
    if matches.len() != 1 {
        let (item_index, function) = matches[1];
        let previous = matches[0].1;
        let _ = item_index;
        let mut diagnostic = DriverDiagnostic::error(
            DUPLICATE_DIAGNOSTIC,
            "entry-point validation",
            "duplicate `main` function in the executable unit",
            Some(function.name.span),
        );
        diagnostic = diagnostic.with_rule(DriverRule::DuplicateDeclaration);
        diagnostic
            .secondary
            .push(("previous `main` declaration".to_owned(), previous.name.span));
        return Err(diagnostic);
    }

    let (item_index, function) = matches[0];
    let result = match function.result.primitive {
        PrimitiveType::I32 => EntryResult::I32,
        PrimitiveType::Unit => EntryResult::Unit,
        _ => {
            return Err(entry_diagnostic(
                "`main` must return `i32` or `unit`",
                Some(function.result.span),
            ));
        }
    };
    if !function.parameters.is_empty() {
        return Err(entry_diagnostic(
            "`main` must not have parameters",
            Some(function.span),
        ));
    }

    let symbol = semantic
        .symbols
        .iter()
        .find(|symbol| {
            symbol.visible
                && symbol.name_span == function.name.span
                && matches!(
                    symbol.declaration,
                    DeclarationNode::Function { item_index: index } if index == item_index
                )
        })
        .map(|symbol| symbol.id)
        .ok_or_else(|| {
            DriverDiagnostic::error(
                "SAEN-ICE-001",
                "entry-point validation",
                "validated `main` has no matching semantic symbol",
                Some(function.name.span),
            )
        })?;

    Ok(EntryPoint {
        symbol,
        result,
        item_index,
    })
}

fn entry_diagnostic(message: &'static str, span: Option<saenvar_lexer::Span>) -> DriverDiagnostic {
    DriverDiagnostic::error(ENTRY_DIAGNOSTIC, "entry-point validation", message, span)
        .with_rule(DriverRule::ExecutableEntry)
}

#[cfg(test)]
mod tests {
    use crate::diagnostics::DriverRule;
    use saenvar_lexer::{Source, tokenize};
    use saenvar_parser::parse;
    use saenvar_sema::analyze;

    use super::{EntryResult, validate_entry_point};

    fn checked(
        text: &str,
    ) -> (
        Source,
        saenvar_parser::ParseOutput,
        saenvar_sema::SemanticOutput,
    ) {
        let source = Source::from_bytes("entry.sae", text.as_bytes().to_vec()).expect("source");
        let lex = tokenize(&source);
        let parsed = parse(&source, &lex.tokens);
        let semantic = analyze(&source, &lex, &parsed);
        (source, parsed, semantic)
    }

    #[test]
    fn entry_001_accepts_i32() {
        let (source, parsed, semantic) = checked("fn main() -> i32 { return 42; }");
        let entry = validate_entry_point(&source, parsed.tree.as_ref().expect("tree"), &semantic)
            .expect("valid i32 entry");
        assert_eq!(entry.result, EntryResult::I32);
    }

    #[test]
    fn entry_002_accepts_explicit_and_implicit_unit() {
        for text in ["fn main() -> unit { return; }", "fn main() -> unit {}"] {
            let (source, parsed, semantic) = checked(text);
            let entry =
                validate_entry_point(&source, parsed.tree.as_ref().expect("tree"), &semantic)
                    .expect("valid unit entry");
            assert_eq!(entry.result, EntryResult::Unit);
        }
    }

    #[test]
    fn entry_003_rejects_missing_main_with_sem_006() {
        let (source, parsed, semantic) = checked("fn helper() -> i32 { return 0; }");
        let error = validate_entry_point(&source, parsed.tree.as_ref().expect("tree"), &semantic)
            .expect_err("missing entry");
        assert_eq!(error.code, "SAEN-SEM-006");
        assert_eq!(error.rule, Some(DriverRule::ExecutableEntry));
        assert_eq!(error.span, Some(source.eof_span()));
    }

    #[test]
    fn entry_004_rejects_parameters() {
        let (source, parsed, semantic) = checked("fn main(value: i32) -> i32 { return value; }");
        let error = validate_entry_point(&source, parsed.tree.as_ref().expect("tree"), &semantic)
            .expect_err("parameterized entry");
        assert_eq!(error.code, "SAEN-SEM-006");
    }

    #[test]
    fn entry_005_rejects_non_i32_non_unit_return() {
        let (source, parsed, semantic) = checked("fn main() -> bool { return true; }");
        let error = validate_entry_point(&source, parsed.tree.as_ref().expect("tree"), &semantic)
            .expect_err("invalid entry return");
        assert_eq!(error.code, "SAEN-SEM-006");
    }
}
