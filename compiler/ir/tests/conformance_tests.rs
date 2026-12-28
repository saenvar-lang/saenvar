mod support;

use saenvar_ir::{InstructionKind, TerminatorKind, lower};
use saenvar_types::TypeCheckStatus;

#[test]
fn ir_cfg_001_empty_module_does_not_require_main() {
    let fixture = support::fixture("");
    assert_eq!(
        fixture.typed.status,
        TypeCheckStatus::Complete,
        "{:?}",
        fixture.typed.diagnostics
    );
    let module = lower(
        &fixture.source,
        &fixture.lex,
        &fixture.parse,
        &fixture.semantic,
        &fixture.typed,
    )
    .expect("an empty module is valid without entry-point approval");
    assert!(module.functions.is_empty());
    assert!(module.constants.is_empty());
}

#[test]
fn ir_cfg_002_checked_operations_have_explicit_success_and_failure_edges() {
    let fixture = support::fixture("fn calculate(x: i32) -> i32 { return x * 3 / 2; }");
    let module = lower(
        &fixture.source,
        &fixture.lex,
        &fixture.parse,
        &fixture.semantic,
        &fixture.typed,
    )
    .expect("checked arithmetic module");
    let function = &module.functions[0];
    let checked: Vec<_> = function
        .blocks
        .iter()
        .filter_map(|block| block.terminator.as_ref())
        .filter_map(|term| match term.kind {
            TerminatorKind::CheckedBinary {
                success, failure, ..
            } => Some((success, failure)),
            _ => None,
        })
        .collect();
    assert_eq!(checked.len(), 2);
    for (success, failure) in checked {
        assert!(
            function.blocks[success.0]
                .instructions
                .iter()
                .any(|instruction| matches!(
                    instruction.kind,
                    InstructionKind::SuccessResult { .. }
                ))
        );
        assert_eq!(
            function.blocks[failure.0]
                .terminator
                .as_ref()
                .map(|term| &term.kind),
            Some(&TerminatorKind::ArithmeticFailure)
        );
    }
}

#[test]
fn ir_cfg_003_logical_rhs_is_in_a_branch_and_values_merge_by_predecessor() {
    let fixture = support::fixture("fn choose(a: bool, b: bool) -> bool { return a || b && !a; }");
    let module = lower(
        &fixture.source,
        &fixture.lex,
        &fixture.parse,
        &fixture.semantic,
        &fixture.typed,
    )
    .expect("nested logical expressions");
    let function = &module.functions[0];
    let branch_count = function
        .blocks
        .iter()
        .filter_map(|block| block.terminator.as_ref())
        .filter(|term| matches!(term.kind, TerminatorKind::Branch { .. }))
        .count();
    let merge_count = function
        .blocks
        .iter()
        .flat_map(|block| &block.instructions)
        .filter(|instruction| matches!(instruction.kind, InstructionKind::MergeValue { .. }))
        .count();
    assert!(branch_count >= 2);
    assert_eq!(merge_count, 2);
}

#[test]
fn ir_cfg_004_shadowed_bindings_keep_distinct_semantic_symbol_ids() {
    let fixture =
        support::fixture("fn main() -> i32 { let x: i32 = 1; { let x: i32 = x + 1; } return x; }");
    let module = lower(
        &fixture.source,
        &fixture.lex,
        &fixture.parse,
        &fixture.semantic,
        &fixture.typed,
    )
    .expect("shadowing module");
    let bindings: Vec<_> = fixture
        .semantic
        .symbols
        .iter()
        .filter(|symbol| matches!(symbol.kind, saenvar_sema::SymbolKind::ImmutableBinding))
        .collect();
    assert_eq!(bindings.len(), 2);
    assert_ne!(bindings[0].id, bindings[1].id);
    assert_eq!(module.functions.len(), 1);
}
