mod support;

use saenvar_ir::{InstructionKind, IrErrorKind, Terminator, TerminatorKind, lower, verify};

fn valid_module() -> (support::Fixture, saenvar_ir::IrModule) {
    let fixture = support::fixture("fn main() -> i32 { return 42; }");
    let module = lower(
        &fixture.source,
        &fixture.lex,
        &fixture.parse,
        &fixture.semantic,
        &fixture.typed,
    )
    .expect("valid module");
    (fixture, module)
}

#[test]
fn ir_verify_001_rejects_blocks_without_terminators_and_missing_branch_targets() {
    let (fixture, mut module) = valid_module();
    module.functions[0].blocks[0].terminator = None;
    let errors = verify(&module, &fixture.source).expect_err("missing terminator");
    assert!(
        errors
            .iter()
            .any(|error| error.kind == IrErrorKind::MissingTerminator)
    );

    let (fixture, mut module) = valid_module();
    module.functions[0].blocks[0].terminator = Some(Terminator {
        kind: TerminatorKind::Jump {
            target: saenvar_ir::BlockId(usize::MAX),
        },
        span: Some(module.functions[0].span),
    });
    let errors = verify(&module, &fixture.source).expect_err("invalid target");
    assert!(
        errors
            .iter()
            .any(|error| error.kind == IrErrorKind::UnknownBlock)
    );
}

#[test]
fn ir_verify_002_printer_output_is_deterministic_across_independent_lowerings() {
    let fixture = support::fixture("fn main() -> i32 { return 40 + 2; }");
    let first = lower(
        &fixture.source,
        &fixture.lex,
        &fixture.parse,
        &fixture.semantic,
        &fixture.typed,
    )
    .expect("first module");
    let second = lower(
        &fixture.source,
        &fixture.lex,
        &fixture.parse,
        &fixture.semantic,
        &fixture.typed,
    )
    .expect("second module");
    let mut first_text = String::new();
    let mut second_text = String::new();
    saenvar_ir::write_ir(&first, &mut first_text).expect("format first module");
    saenvar_ir::write_ir(&second, &mut second_text).expect("format second module");
    assert_eq!(first_text, second_text);
    assert!(first_text.contains("checked.Add"));
    assert!(first_text.contains("fail ArithmeticFailure"));
}

#[test]
fn ir_verify_003_rejects_undefined_return_values_and_invalid_constant_domains() {
    let (fixture, mut module) = valid_module();
    let return_term = module.functions[0].blocks[0]
        .terminator
        .as_mut()
        .expect("return term");
    let TerminatorKind::Return { value } = &mut return_term.kind else {
        panic!("test fixture should end with return");
    };
    *value = saenvar_ir::ValueId(usize::MAX);
    let errors = verify(&module, &fixture.source).expect_err("undefined return value");
    assert!(errors.iter().any(|error| matches!(
        error.kind,
        IrErrorKind::ValueNotAvailable | IrErrorKind::InvalidReturn
    )));

    let fixture = support::fixture("const X: i8 = 7; fn main() -> unit { return; }");
    let mut module = lower(
        &fixture.source,
        &fixture.lex,
        &fixture.parse,
        &fixture.semantic,
        &fixture.typed,
    )
    .expect("constant module");
    module.constants[0].value = saenvar_types::ConstantValue::Integer {
        ty: saenvar_types::TypeId::I8,
        value: saenvar_types::IntegerValue::Signed(128),
    };
    let errors = verify(&module, &fixture.source).expect_err("constant outside its domain");
    assert!(
        errors
            .iter()
            .any(|error| error.kind == IrErrorKind::InvalidConstant)
    );
}

#[test]
fn ir_verify_004_rejects_uninitialized_slots_and_incomplete_merge_inputs() {
    let fixture = support::fixture("fn main() -> i32 { var value: i32 = 1; return value; }");
    let mut module = lower(
        &fixture.source,
        &fixture.lex,
        &fixture.parse,
        &fixture.semantic,
        &fixture.typed,
    )
    .expect("mutable slot module");
    let slot = module.functions[0].slots[0].id;
    for block in &mut module.functions[0].blocks {
        block.instructions.retain(|instruction| {
            !matches!(
                instruction.kind,
                InstructionKind::StoreSlot {
                    slot: candidate,
                    mode: saenvar_ir::StoreMode::Initialize,
                    ..
                } if candidate == slot
            )
        });
    }
    let errors = verify(&module, &fixture.source).expect_err("slot initializer removed");
    assert!(
        errors
            .iter()
            .any(|error| error.kind == IrErrorKind::UninitializedRead)
    );

    let fixture = support::fixture("fn main() -> bool { return true || false; }");
    let mut module = lower(
        &fixture.source,
        &fixture.lex,
        &fixture.parse,
        &fixture.semantic,
        &fixture.typed,
    )
    .expect("logical merge module");
    let merge = module.functions[0]
        .blocks
        .iter_mut()
        .flat_map(|block| &mut block.instructions)
        .find_map(|instruction| {
            if let InstructionKind::MergeValue { incoming, .. } = &mut instruction.kind {
                incoming.pop();
                Some(())
            } else {
                None
            }
        });
    assert!(merge.is_some());
    let errors = verify(&module, &fixture.source).expect_err("partial merge");
    assert!(
        errors
            .iter()
            .any(|error| error.kind == IrErrorKind::InvalidMerge)
    );
}

#[test]
fn ir_verify_005_rejects_spans_from_another_source_identity() {
    let (fixture, mut module) = valid_module();
    let other =
        saenvar_lexer::Source::from_bytes("other", Vec::new()).expect("empty source is valid");
    module.functions[0].span = saenvar_lexer::Span::new(other.id(), 0, 0, 0)
        .expect("empty span is valid for its own source");

    let errors = verify(&module, &fixture.source).expect_err("cross-source span");
    assert!(
        errors
            .iter()
            .any(|error| error.kind == IrErrorKind::InvalidSpan)
    );
}

#[test]
fn ir_verify_006_rejects_success_results_on_arithmetic_failure_paths() {
    let fixture = support::fixture("fn main() -> i32 { return 40 + 2; }");
    let mut module = lower(
        &fixture.source,
        &fixture.lex,
        &fixture.parse,
        &fixture.semantic,
        &fixture.typed,
    )
    .expect("checked arithmetic module");
    let function = &mut module.functions[0];
    let (success_block, failure_block) = function
        .blocks
        .iter()
        .find_map(|block| {
            block.terminator.as_ref().and_then(|term| match term.kind {
                TerminatorKind::CheckedBinary {
                    success, failure, ..
                } => Some((success.0, failure.0)),
                _ => None,
            })
        })
        .expect("checked arithmetic operation");
    let instruction = function.blocks[success_block].instructions.remove(0);
    function.blocks[failure_block]
        .instructions
        .push(instruction);

    let errors = verify(&module, &fixture.source).expect_err("result used on a failure path");
    assert!(
        errors
            .iter()
            .any(|error| error.kind == IrErrorKind::InvalidOperation)
    );
}
