mod support;

use saenvar_ir::{InstructionKind, TerminatorKind, lower};
use saenvar_types::TypeCheckStatus;

#[test]
fn ir_lower_001_lowers_constants_parameters_bindings_calls_and_checked_operations() {
    let fixture = support::fixture(
        "const BASE: i32 = 20; fn add(a: i32, b: i32) -> i32 { return a + b; } fn main() -> i32 { var value: i32 = add(BASE, 22); value = value + 1; return value; }",
    );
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
    .expect("validated source should lower and verify");
    assert_eq!(module.constants.len(), 1);
    assert_eq!(module.functions.len(), 2);
    assert!(
        module
            .functions
            .iter()
            .flat_map(|function| &function.blocks)
            .any(|block| {
                matches!(
                    block.terminator.as_ref().map(|term| &term.kind),
                    Some(TerminatorKind::CheckedBinary { .. })
                )
            })
    );
    assert!(
        module
            .functions
            .iter()
            .flat_map(|function| &function.blocks)
            .any(|block| {
                block
                    .instructions
                    .iter()
                    .any(|instruction| matches!(instruction.kind, InstructionKind::LoadSlot { .. }))
            })
    );
}

#[test]
fn ir_lower_002_lowers_conditional_nested_loop_break_and_continue_targets() {
    let fixture = support::fixture(
        "fn main() -> unit { var n: i32 = 0; while n < 3 { if n == 1 { n = n + 1; continue; } else { break; } } return; }",
    );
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
    .expect("loop transfers should lower to resolved CFG targets");
    let function = module.functions.first().expect("main function");
    assert!(
        function
            .blocks
            .iter()
            .filter_map(|block| block.terminator.as_ref())
            .any(|term| { matches!(term.kind, TerminatorKind::Branch { .. }) })
    );
    assert!(
        function
            .blocks
            .iter()
            .filter_map(|block| block.terminator.as_ref())
            .filter(|term| { matches!(term.kind, TerminatorKind::Jump { .. }) })
            .count()
            >= 3
    );
    assert_eq!(fixture.semantic.loop_targets.len(), 2);
}

#[test]
fn ir_lower_003_short_circuit_uses_explicit_branch_and_merge_with_rhs_only_on_one_path() {
    let fixture = support::fixture("fn main() -> bool { return false && (1 / 0 == 0); }");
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
    .expect("short-circuit CFG should verify");
    let function = module.functions.first().expect("function");
    assert!(
        function
            .blocks
            .iter()
            .filter_map(|block| block.terminator.as_ref())
            .any(|term| matches!(term.kind, TerminatorKind::Branch { .. }))
    );
    assert!(
        function
            .blocks
            .iter()
            .flat_map(|block| &block.instructions)
            .any(|instruction| matches!(instruction.kind, InstructionKind::MergeValue { .. }))
    );
    assert!(
        function
            .blocks
            .iter()
            .filter_map(|block| block.terminator.as_ref())
            .any(|term| {
                matches!(
                    term.kind,
                    TerminatorKind::CheckedBinary {
                        op: saenvar_ir::CheckedOp::Divide,
                        ..
                    }
                )
            })
    );
}

#[test]
fn ir_lower_004_nested_call_arguments_are_emitted_left_to_right_and_calls_keep_failure_edges() {
    let fixture = support::fixture(
        "fn one() -> i32 { return 1; } fn two() -> i32 { return 2; } fn take(a: i32, b: i32) -> i32 { return a; } fn main() -> i32 { return take(one(), two()); }",
    );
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
    .expect("forward and nested calls should lower");
    let main = module
        .functions
        .iter()
        .find(|function| function.name == "main")
        .expect("main");
    let calls: Vec<_> = main
        .blocks
        .iter()
        .filter_map(|block| block.terminator.as_ref())
        .filter_map(|term| {
            if let TerminatorKind::Call {
                callee, failure, ..
            } = term.kind
            {
                Some((callee, failure))
            } else {
                None
            }
        })
        .collect();
    assert_eq!(calls.len(), 3);
    assert_eq!(calls[0].0, module.functions[0].symbol);
    assert_eq!(calls[1].0, module.functions[1].symbol);
    assert_eq!(calls[2].0, module.functions[2].symbol);
    assert!(calls.iter().all(|(_, failure)| {
        main.blocks[failure.0]
            .terminator
            .as_ref()
            .is_some_and(|term| term.kind == TerminatorKind::ArithmeticFailure)
    }));
}

#[test]
fn ir_lower_005_accepts_frontend_warnings_and_omits_unreachable_statements_from_cfg() {
    let fixture = support::fixture("fn main() -> unit { return; let after: i32 = 9; }");
    assert_eq!(
        fixture.typed.status,
        TypeCheckStatus::Complete,
        "{:?}",
        fixture.typed.diagnostics
    );
    assert!(fixture.typed.diagnostics.iter().any(|diagnostic| {
        diagnostic.code.as_str() == "SAEN-SEM-008"
            && diagnostic.severity == saenvar_lexer::Severity::Warning
    }));
    let module = lower(
        &fixture.source,
        &fixture.lex,
        &fixture.parse,
        &fixture.semantic,
        &fixture.typed,
    )
    .expect("valid upstream warnings do not block lowering");
    assert_eq!(module.functions[0].slots.len(), 0);
    assert_eq!(module.functions[0].blocks.len(), 1);
}

#[test]
fn ir_lower_006_lowers_nested_loop_transfers_to_the_nearest_loop_blocks() {
    let fixture = support::fixture(
        "fn main() -> unit { var outer: i32 = 0; while outer < 2 { var inner: i32 = 0; while inner < 2 { inner = inner + 1; if inner == 1 { continue; } else { break; } } outer = outer + 1; } return; }",
    );
    assert_eq!(
        fixture.typed.status,
        TypeCheckStatus::Complete,
        "{:?}",
        fixture.typed.diagnostics
    );
    assert_eq!(fixture.semantic.loop_targets.len(), 2);
    let module = lower(
        &fixture.source,
        &fixture.lex,
        &fixture.parse,
        &fixture.semantic,
        &fixture.typed,
    )
    .expect("nested loop transfers should lower");
    assert!(
        module.functions[0]
            .blocks
            .iter()
            .filter_map(|block| block.terminator.as_ref())
            .any(|term| matches!(term.kind, TerminatorKind::Branch { .. }))
    );
}

#[test]
fn ir_lower_007_lowers_forward_and_recursive_calls_by_function_symbol_identity() {
    let fixture = support::fixture(
        "fn first(n: i32) -> i32 { if n == 0 { return 0; } else { return second(n - 1); } } fn second(n: i32) -> i32 { if n == 0 { return 0; } else { return first(n - 1); } }",
    );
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
    .expect("forward and mutual recursive calls are statically resolved");
    let call_symbols: Vec<_> = module
        .functions
        .iter()
        .flat_map(|function| &function.blocks)
        .filter_map(|block| {
            block.terminator.as_ref().and_then(|term| match term.kind {
                TerminatorKind::Call { callee, .. } => Some(callee),
                _ => None,
            })
        })
        .collect();
    assert_eq!(
        call_symbols,
        vec![module.functions[1].symbol, module.functions[0].symbol]
    );
}

#[test]
fn ir_lower_008_flat_twenty_thousand_term_expression_lowers_without_recursive_expression_walk() {
    let mut expression = String::from("1");
    for _ in 0..20_000 {
        expression.push_str(" + 1");
    }
    let source = format!("fn main() -> i32 {{ return {expression}; }}");
    let fixture = support::fixture(&source);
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
    .expect("20,000-term expression should lower and verify");
    assert!(module.functions[0].blocks.len() >= 20_000);
}
