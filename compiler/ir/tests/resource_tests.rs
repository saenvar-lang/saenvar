mod support;

use saenvar_ir::{BlockId, IrErrorKind, IrFunction, IrModule, lower, verify};
use saenvar_types::TargetProperties;

#[test]
fn ir_resource_001_rejects_target_width_dependent_types_without_explicit_width() {
    let fixture = support::fixture("fn identity(value: isize) -> isize { return value; }");
    let mut module = lower(
        &fixture.source,
        &fixture.lex,
        &fixture.parse,
        &fixture.semantic,
        &fixture.typed,
    )
    .expect("type checker supplied explicit target width");
    module.target_properties = TargetProperties::without_pointer_width();
    let errors = verify(&module, &fixture.source).expect_err("target width is required by this IR");
    assert!(
        errors
            .iter()
            .any(|error| error.kind == IrErrorKind::InvalidTargetProperties)
    );
}

#[test]
fn ir_resource_002_rejects_source_identity_mismatch_before_lowering() {
    let fixture = support::fixture("fn main() -> i32 { return 1; }");
    let other_source =
        saenvar_lexer::Source::from_bytes("other", b"fn main() -> i32 { return 1; }".to_vec())
            .expect("valid alternate source");
    let errors = lower(
        &other_source,
        &fixture.lex,
        &fixture.parse,
        &fixture.semantic,
        &fixture.typed,
    )
    .expect_err("same bytes do not establish source identity");
    assert_eq!(errors[0].kind, IrErrorKind::InvalidLexOutput);
}

#[test]
fn ir_resource_003_rejects_modules_over_the_function_limit_before_traversal() {
    let fixture = support::fixture("fn main() -> unit { return; }");
    let symbol = fixture.semantic.symbols[0].id;
    let span = fixture.lex.tokens[0].span;
    let empty_function = IrFunction {
        symbol,
        name: String::new(),
        parameters: Vec::new(),
        result: saenvar_types::TypeId::UNIT,
        value_types: Vec::new(),
        slots: Vec::new(),
        blocks: Vec::new(),
        entry: BlockId(0),
        span,
    };
    let module = IrModule {
        source_id: fixture.source.id(),
        source_len: fixture.source.len(),
        target_properties: fixture.typed.target_properties(),
        constants: Vec::new(),
        functions: vec![empty_function; saenvar_ir::limits::MAX_IR_FUNCTIONS + 1],
    };

    let errors = verify(&module, &fixture.source).expect_err("function limit");
    assert_eq!(errors[0].kind, IrErrorKind::ResourceLimit);
}
