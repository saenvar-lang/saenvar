mod support;

use saenvar_ast::{ItemKind, StatementKind};
use saenvar_sema::{AnalysisStatus, LoopTargetKind};

use support::{fixture, span_text};

#[test]
fn break_and_continue_outside_loops_have_semantic_diagnostics() {
    let fixture = fixture("fn f() -> unit { break; continue; }");
    assert_eq!(fixture.semantic.status, AnalysisStatus::Errors);
    assert_eq!(fixture.semantic.diagnostics.len(), 2);
    assert!(
        fixture
            .semantic
            .diagnostics
            .iter()
            .all(|diagnostic| diagnostic.code.as_str() == "SAEN-SEM-005")
    );
    assert_eq!(
        span_text(&fixture.source, fixture.semantic.diagnostics[0].primary),
        "break"
    );
    assert_eq!(
        span_text(&fixture.source, fixture.semantic.diagnostics[1].primary),
        "continue"
    );
    assert!(
        fixture
            .semantic
            .loop_targets
            .iter()
            .all(|target| target.kind == LoopTargetKind::OutsideLoop)
    );
}

#[test]
fn nested_transfers_target_the_nearest_while() {
    let fixture = fixture(
        "fn f() -> unit { while true { if true { while true { break; continue; } } break; } return; }",
    );
    assert!(
        fixture.semantic.is_success(),
        "{:?}",
        fixture.semantic.diagnostics
    );
    assert_eq!(fixture.semantic.loop_targets.len(), 3);
    let tree = fixture.parsed.tree.as_ref().expect("tree");
    let ItemKind::Function(function) = &tree.items()[0].kind else {
        panic!("function expected");
    };
    let outer_id = tree.block(function.body).expect("function body").statements[0];
    let StatementKind::While {
        body: outer_body, ..
    } = tree.statement(outer_id).expect("outer while").kind
    else {
        panic!("outer while expected");
    };
    let if_id = tree.block(outer_body).expect("outer loop body").statements[0];
    let StatementKind::If { then_block, .. } = tree.statement(if_id).expect("if statement").kind
    else {
        panic!("if expected");
    };
    let inner_id = tree.block(then_block).expect("if branch").statements[0];
    let StatementKind::While {
        body: inner_body, ..
    } = tree.statement(inner_id).expect("inner while").kind
    else {
        panic!("inner while expected");
    };
    let inner_transfers = &tree.block(inner_body).expect("inner body").statements;
    assert_eq!(
        fixture.semantic.loop_targets[0].transfer,
        inner_transfers[0]
    );
    assert_eq!(
        fixture.semantic.loop_targets[0].kind,
        LoopTargetKind::While(inner_id)
    );
    assert_eq!(
        fixture.semantic.loop_targets[1].transfer,
        inner_transfers[1]
    );
    assert_eq!(
        fixture.semantic.loop_targets[1].kind,
        LoopTargetKind::While(inner_id)
    );
    let outer_break = tree.block(outer_body).expect("outer loop body").statements[1];
    assert_eq!(fixture.semantic.loop_targets[2].transfer, outer_break);
    assert_eq!(
        fixture.semantic.loop_targets[2].kind,
        LoopTargetKind::While(outer_id)
    );
}

#[test]
fn loop_context_does_not_leak_into_another_function() {
    let fixture = fixture(
        "fn first() -> unit { while true { continue; } return; } fn second() -> unit { break; }",
    );
    assert_eq!(fixture.semantic.diagnostics.len(), 1);
    assert_eq!(
        fixture.semantic.diagnostics[0].code.as_str(),
        "SAEN-SEM-005"
    );
    assert_eq!(
        span_text(&fixture.source, fixture.semantic.diagnostics[0].primary),
        "break"
    );
    assert!(matches!(
        fixture.semantic.loop_targets[0].kind,
        LoopTargetKind::While(_)
    ));
    assert_eq!(
        fixture.semantic.loop_targets[1].kind,
        LoopTargetKind::OutsideLoop
    );
}
