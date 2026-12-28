//! Source-to-Core-IR lowering for the validated Core 0.1 frontend subset.

use saenvar_ast::{
    BinaryOperator, BlockId as AstBlockId, ExprId, ExpressionKind, ItemKind, StatementKind, StmtId,
    SyntaxTree, UnaryOperator,
};
use saenvar_lexer::{Diagnostic, LexOutput, Severity, Source, Span, TokenKind};
use saenvar_parser::ParseOutput;
use saenvar_sema::{
    AnalysisStatus, DeclarationNode, LoopTargetKind, Namespace, ReferenceSite, ResolutionTarget,
    SemanticOutput, SymbolId, SymbolKind,
};
use saenvar_types::contextual_typing::contextual_integer;
use saenvar_types::{ConstantValue, ExpressionType, TypeCheckOutput, TypeCheckStatus, TypeId};

use crate::error::{IrError, IrErrorKind};
use crate::limits::{
    MAX_IR_BLOCKS_PER_FUNCTION, MAX_IR_FUNCTIONS, MAX_IR_INSTRUCTIONS_PER_FUNCTION,
    MAX_IR_LOWER_WORK, MAX_IR_VALUES_PER_FUNCTION,
};
use crate::module::{
    BasicBlock, BlockId, CheckedOp, CompareOp, Instruction, InstructionKind, IrConstant,
    IrFunction, IrModule, IrParameter, IrSlot, MergeIncoming, SlotId, StoreMode, Terminator,
    TerminatorKind, ValueId,
};

/// Lowers complete, mutually consistent frontend outputs and verifies the resulting module.
///
/// A module is returned only after the independent verifier accepts it. Upstream warnings remain
/// in the caller-owned stage outputs and do not block lowering.
pub fn lower(
    source: &Source,
    lex: &LexOutput,
    parse_output: &ParseOutput,
    semantic: &SemanticOutput,
    typed: &TypeCheckOutput,
) -> Result<IrModule, Vec<IrError>> {
    validate_inputs(source, lex, parse_output, semantic, typed)?;
    let tree = parse_output
        .tree
        .as_ref()
        .ok_or_else(|| vec![IrError::new(IrErrorKind::InvalidParseOutput, None)])?;

    let mut constants = Vec::new();
    let mut function_items = Vec::new();
    for (item_index, item) in tree.items().iter().enumerate() {
        match &item.kind {
            ItemKind::Constant(declaration) => {
                let symbol =
                    symbol_for_declaration(semantic, DeclarationNode::Constant { item_index })
                        .ok_or_else(|| {
                            vec![IrError::new(
                                IrErrorKind::InvalidSemanticOutput,
                                Some(item.span),
                            )]
                        })?;
                let ty = typed
                    .symbol_types
                    .get(symbol.index())
                    .copied()
                    .flatten()
                    .ok_or_else(|| {
                        vec![IrError::new(
                            IrErrorKind::InvalidTypeCheckOutput,
                            Some(declaration.span),
                        )]
                    })?;
                let value = typed
                    .constant_values
                    .get(symbol.index())
                    .copied()
                    .flatten()
                    .ok_or_else(|| {
                        vec![IrError::new(
                            IrErrorKind::InvalidTypeCheckOutput,
                            Some(declaration.span),
                        )]
                    })?;
                if value.ty() != ty || ty != TypeId::from_primitive(declaration.ty.primitive) {
                    return Err(vec![IrError::new(
                        IrErrorKind::InvalidConstant,
                        Some(declaration.span),
                    )]);
                }
                constants.try_reserve(1).map_err(|_| allocation_error())?;
                constants.push(IrConstant {
                    symbol,
                    ty,
                    value,
                    span: declaration.span,
                });
            }
            ItemKind::Function(function) => function_items.push((item_index, function)),
            ItemKind::Error => {
                return Err(vec![IrError::new(IrErrorKind::InvalidAst, Some(item.span))]);
            }
        }
    }
    if function_items.len() > MAX_IR_FUNCTIONS {
        return Err(vec![IrError::new(IrErrorKind::ResourceLimit, None)]);
    }

    let mut function_ids =
        filled_vec(semantic.symbols.len(), None).map_err(|_| allocation_error())?;
    for (index, (item_index, _)) in function_items.iter().enumerate() {
        let symbol = symbol_for_declaration(
            semantic,
            DeclarationNode::Function {
                item_index: *item_index,
            },
        )
        .ok_or_else(|| vec![IrError::new(IrErrorKind::InvalidSemanticOutput, None)])?;
        let target = function_ids
            .get_mut(symbol.index())
            .ok_or_else(|| vec![IrError::new(IrErrorKind::InvalidSemanticOutput, None)])?;
        *target = Some(crate::module::FunctionId(index));
    }

    let mut functions = Vec::new();
    functions
        .try_reserve_exact(function_items.len())
        .map_err(|_| allocation_error())?;
    for (function_index, (item_index, declaration)) in function_items.iter().enumerate() {
        let symbol = symbol_for_declaration(
            semantic,
            DeclarationNode::Function {
                item_index: *item_index,
            },
        )
        .ok_or_else(|| {
            vec![IrError::new(
                IrErrorKind::InvalidSemanticOutput,
                Some(declaration.span),
            )]
        })?;
        let signature = typed
            .function_signatures
            .iter()
            .find(|signature| signature.symbol == symbol)
            .ok_or_else(|| {
                vec![IrError::new(
                    IrErrorKind::InvalidTypeCheckOutput,
                    Some(declaration.span),
                )]
            })?;
        let name = source
            .slice(declaration.name.span)
            .map_err(|_| {
                vec![IrError::new(
                    IrErrorKind::InvalidSpan,
                    Some(declaration.name.span),
                )]
            })?
            .to_owned();
        let mut builder = FunctionBuilder::new(
            source,
            tree,
            semantic,
            typed,
            &function_ids,
            *item_index,
            symbol,
            name,
            signature.result,
            declaration.span,
        )?;
        builder.add_parameters(declaration)?;
        builder.lower_block(declaration.body)?;
        builder.finish_unit_fallthrough()?;
        functions.push(builder.finish()?);
        if function_index >= MAX_IR_FUNCTIONS {
            return Err(vec![IrError::new(
                IrErrorKind::ResourceLimit,
                Some(declaration.span),
            )]);
        }
    }

    let module = IrModule {
        source_id: source.id(),
        source_len: source.len(),
        target_properties: typed.target_properties(),
        constants,
        functions,
    };
    crate::verify(&module, source)?;
    Ok(module)
}

fn validate_inputs(
    source: &Source,
    lex: &LexOutput,
    parse: &ParseOutput,
    semantic: &SemanticOutput,
    typed: &TypeCheckOutput,
) -> Result<(), Vec<IrError>> {
    if source.text().is_err() {
        return Err(one(IrErrorKind::InvalidSource));
    }
    if !lex.is_complete() || lex.failure.is_some() {
        return Err(one(IrErrorKind::InvalidLexOutput));
    }
    if has_errors(&lex.diagnostics) {
        return Err(one(IrErrorKind::LexicalErrors));
    }
    let Some(eof) = lex.tokens.last() else {
        return Err(one(IrErrorKind::InvalidLexOutput));
    };
    if eof.kind != TokenKind::Eof
        || eof.span.source_id() != source.id()
        || eof.span.start() != source.len()
        || eof.span.end() != source.len()
    {
        return Err(one(IrErrorKind::InvalidLexOutput));
    }
    let mut previous_end = 0;
    for (index, token) in lex.tokens.iter().enumerate() {
        if token.span.source_id() != source.id()
            || token.span.start() < previous_end
            || token.span.end() > source.len()
            || (token.kind == TokenKind::Eof && index + 1 != lex.tokens.len())
            || (token.kind != TokenKind::Eof && token.span.is_empty())
            || source.slice(token.span).is_err()
        {
            return Err(one(IrErrorKind::InvalidLexOutput));
        }
        previous_end = token.span.end();
    }
    if parse.failure.is_some() {
        return Err(one(IrErrorKind::InvalidParseOutput));
    }
    if has_errors(&parse.diagnostics) {
        return Err(one(IrErrorKind::SyntaxErrors));
    }
    let tree = parse
        .tree
        .as_ref()
        .ok_or_else(|| one(IrErrorKind::InvalidParseOutput))?;
    if tree.source_id() != source.id()
        || !valid_span(source, tree.span())
        || tree.span().start() != 0
        || tree.span().end() != source.len()
    {
        return Err(one(IrErrorKind::InvalidAst));
    }
    validate_ast(source, tree)?;
    if semantic.source_id != source.id()
        || semantic.status != AnalysisStatus::Complete
        || semantic.failure.is_some()
        || semantic.lexical_diagnostics != lex.diagnostics
        || semantic.syntax_diagnostics != parse.diagnostics
    {
        return Err(one(IrErrorKind::InvalidSemanticOutput));
    }
    if has_errors(&semantic.diagnostics) {
        return Err(one(IrErrorKind::SemanticErrors));
    }
    for (index, symbol) in semantic.symbols.iter().enumerate() {
        if symbol.id.index() != index
            || !symbol.visible
            || !valid_span(source, symbol.name_span)
            || !valid_span(source, symbol.declaration_span)
        {
            return Err(vec![IrError::new(
                IrErrorKind::InvalidSemanticOutput,
                Some(symbol.name_span),
            )]);
        }
        let expected = match symbol.declaration {
            DeclarationNode::Constant { item_index } => {
                tree.items()
                    .get(item_index)
                    .and_then(|item| match &item.kind {
                        ItemKind::Constant(declaration)
                            if symbol.kind == SymbolKind::Constant
                                && symbol.namespace == Namespace::Value =>
                        {
                            Some((declaration.name.span, declaration.span))
                        }
                        _ => None,
                    })
            }
            DeclarationNode::Function { item_index } => {
                tree.items()
                    .get(item_index)
                    .and_then(|item| match &item.kind {
                        ItemKind::Function(declaration)
                            if symbol.kind == SymbolKind::Function
                                && symbol.namespace == Namespace::Function =>
                        {
                            Some((declaration.name.span, declaration.span))
                        }
                        _ => None,
                    })
            }
            DeclarationNode::Parameter {
                function_item_index,
                parameter_index,
            } => tree
                .items()
                .get(function_item_index)
                .and_then(|item| match &item.kind {
                    ItemKind::Function(function) => function
                        .parameters
                        .get(parameter_index)
                        .and_then(|parameter| {
                            (symbol.kind == SymbolKind::Parameter
                                && symbol.namespace == Namespace::Value)
                                .then_some((parameter.name.span, parameter.span))
                        }),
                    _ => None,
                }),
            DeclarationNode::LocalBinding { statement } => {
                tree.statement(statement)
                    .and_then(|statement| match &statement.kind {
                        StatementKind::Binding { mutable, name, .. } => {
                            let expected_kind = if *mutable {
                                SymbolKind::MutableBinding
                            } else {
                                SymbolKind::ImmutableBinding
                            };
                            (symbol.kind == expected_kind && symbol.namespace == Namespace::Value)
                                .then_some((name.span, statement.span))
                        }
                        _ => None,
                    })
            }
        };
        if expected != Some((symbol.name_span, symbol.declaration_span)) {
            return Err(vec![IrError::new(
                IrErrorKind::InvalidSemanticOutput,
                Some(symbol.name_span),
            )]);
        }
        if semantic
            .scopes
            .get(symbol.scope.index())
            .is_none_or(|scope| !scope.declarations.contains(&symbol.id))
        {
            return Err(vec![IrError::new(
                IrErrorKind::InvalidSemanticOutput,
                Some(symbol.name_span),
            )]);
        }
    }
    for (index, scope) in semantic.scopes.iter().enumerate() {
        if scope.id.index() != index
            || !valid_span(source, scope.span)
            || scope
                .parent
                .is_some_and(|parent| semantic.scopes.get(parent.index()).is_none())
            || scope
                .declarations
                .iter()
                .any(|symbol| semantic.symbols.get(symbol.index()).is_none())
        {
            return Err(vec![IrError::new(
                IrErrorKind::InvalidSemanticOutput,
                Some(scope.span),
            )]);
        }
    }
    for reference in &semantic.references {
        if reference.name_span.source_id() != source.id()
            || source.slice(reference.name_span).is_err()
            || !matches!(reference.target, ResolutionTarget::Resolved(_))
        {
            return Err(vec![IrError::new(
                IrErrorKind::InvalidSemanticOutput,
                Some(reference.name_span),
            )]);
        }
        if let ResolutionTarget::Resolved(id) = reference.target {
            let Some(symbol) = semantic.symbols.get(id.index()) else {
                return Err(vec![IrError::new(
                    IrErrorKind::InvalidSemanticOutput,
                    Some(reference.name_span),
                )]);
            };
            let expected_namespace = match reference.site {
                ReferenceSite::DirectCallCallee(_) => Namespace::Function,
                ReferenceSite::ValueExpression(_) | ReferenceSite::AssignmentTarget(_) => {
                    Namespace::Value
                }
            };
            if symbol.id != id
                || symbol.namespace != expected_namespace
                || (expected_namespace == Namespace::Function)
                    != (symbol.kind == SymbolKind::Function)
            {
                return Err(vec![IrError::new(
                    IrErrorKind::InvalidSemanticOutput,
                    Some(reference.name_span),
                )]);
            }
        }
        let expected_span = match reference.site {
            ReferenceSite::ValueExpression(id) => {
                tree.expression(id)
                    .and_then(|expression| match expression.kind {
                        ExpressionKind::Name(identifier) => Some(identifier.span),
                        _ => None,
                    })
            }
            ReferenceSite::DirectCallCallee(id) => {
                tree.expression(id)
                    .and_then(|expression| match &expression.kind {
                        ExpressionKind::Call { callee, .. } => Some(callee.span),
                        _ => None,
                    })
            }
            ReferenceSite::AssignmentTarget(id) => {
                tree.statement(id)
                    .and_then(|statement| match statement.kind {
                        StatementKind::Assignment { target, .. } => Some(target.span),
                        _ => None,
                    })
            }
        };
        if expected_span != Some(reference.name_span) {
            return Err(vec![IrError::new(
                IrErrorKind::InvalidSemanticOutput,
                Some(reference.name_span),
            )]);
        }
    }
    for target in &semantic.loop_targets {
        let valid_transfer = tree.statement(target.transfer).is_some_and(|statement| {
            matches!(
                statement.kind,
                StatementKind::Break | StatementKind::Continue
            )
        });
        let valid_target = match target.kind {
            LoopTargetKind::While(id) => tree
                .statement(id)
                .is_some_and(|statement| matches!(statement.kind, StatementKind::While { .. })),
            LoopTargetKind::OutsideLoop => false,
        };
        if !valid_transfer || !valid_target {
            return Err(one(IrErrorKind::InvalidSemanticOutput));
        }
    }
    for (item_index, item) in tree.items().iter().enumerate() {
        if let ItemKind::Function(function) = &item.kind {
            let symbol = symbol_for_declaration(semantic, DeclarationNode::Function { item_index })
                .ok_or_else(|| one(IrErrorKind::InvalidSemanticOutput))?;
            if !semantic.functions.iter().any(|info| {
                info.symbol == symbol && info.item_index == item_index && info.body == function.body
            }) {
                return Err(vec![IrError::new(
                    IrErrorKind::InvalidSemanticOutput,
                    Some(function.span),
                )]);
            }
        }
    }
    if typed.source_id != source.id()
        || typed.tree_span != tree.span()
        || typed.status != TypeCheckStatus::Complete
        || typed.failure.is_some()
        || typed.lexical_diagnostics != lex.diagnostics
        || typed.syntax_diagnostics != parse.diagnostics
        || typed.semantic_diagnostics != semantic.diagnostics
    {
        return Err(one(IrErrorKind::InvalidTypeCheckOutput));
    }
    if has_errors(&typed.diagnostics) {
        return Err(one(IrErrorKind::TypeErrors));
    }
    if typed.symbol_types.len() != semantic.symbols.len()
        || typed.constant_values.len() != semantic.symbols.len()
        || typed.expression_types.len() != tree.expression_count()
        || typed.reachability.len() != tree.statement_count()
        || semantic.functions.len() != typed.function_signatures.len()
    {
        return Err(one(IrErrorKind::InvalidTypeCheckOutput));
    }
    if typed
        .expression_types
        .iter()
        .any(|expression_type| !matches!(expression_type, ExpressionType::Known(_)))
    {
        return Err(one(IrErrorKind::InvalidTypeCheckOutput));
    }
    for signature in &typed.function_signatures {
        if semantic
            .symbols
            .get(signature.symbol.index())
            .is_none_or(|symbol| {
                symbol.id != signature.symbol || symbol.kind != SymbolKind::Function
            })
        {
            return Err(one(IrErrorKind::InvalidTypeCheckOutput));
        }
    }
    for (item_index, item) in tree.items().iter().enumerate() {
        if let ItemKind::Function(function) = &item.kind {
            let symbol = symbol_for_declaration(semantic, DeclarationNode::Function { item_index })
                .ok_or_else(|| one(IrErrorKind::InvalidSemanticOutput))?;
            let signature = typed
                .function_signatures
                .iter()
                .find(|signature| signature.symbol == symbol)
                .ok_or_else(|| one(IrErrorKind::InvalidTypeCheckOutput))?;
            if signature.item_index != item_index
                || signature.result != TypeId::from_primitive(function.result.primitive)
                || signature.parameters.len() != function.parameters.len()
                || signature
                    .parameters
                    .iter()
                    .zip(&function.parameters)
                    .any(|(ty, parameter)| *ty != TypeId::from_primitive(parameter.ty.primitive))
            {
                return Err(vec![IrError::new(
                    IrErrorKind::InvalidTypeCheckOutput,
                    Some(function.span),
                )]);
            }
        }
    }
    Ok(())
}

#[derive(Clone, Copy)]
enum AstWork {
    Block(AstBlockId, Span),
    Statement(StmtId, Span),
    Expression(ExprId, Span),
}

fn validate_ast(source: &Source, tree: &SyntaxTree) -> Result<(), Vec<IrError>> {
    let total = tree
        .items()
        .len()
        .checked_add(tree.block_count())
        .and_then(|count| count.checked_add(tree.statement_count()))
        .and_then(|count| count.checked_add(tree.expression_count()))
        .ok_or_else(|| one(IrErrorKind::ResourceLimit))?;
    if total > MAX_IR_LOWER_WORK {
        return Err(one(IrErrorKind::ResourceLimit));
    }
    let mut seen_blocks = filled_vec(tree.block_count(), false).map_err(|_| allocation_error())?;
    let mut seen_statements =
        filled_vec(tree.statement_count(), false).map_err(|_| allocation_error())?;
    let mut seen_expressions =
        filled_vec(tree.expression_count(), false).map_err(|_| allocation_error())?;
    let mut work = Vec::new();
    for item in tree.items() {
        if !valid_span(source, item.span) {
            return Err(vec![IrError::new(
                IrErrorKind::InvalidSpan,
                Some(item.span),
            )]);
        }
        match &item.kind {
            ItemKind::Constant(constant) => {
                validate_identifier(source, item.span, constant.name.span)?;
                validate_child_span(source, item.span, constant.ty.span)?;
                push_ast_work(
                    &mut work,
                    AstWork::Expression(constant.initializer, item.span),
                )?;
            }
            ItemKind::Function(function) => {
                validate_identifier(source, item.span, function.name.span)?;
                validate_child_span(source, item.span, function.result.span)?;
                for parameter in &function.parameters {
                    validate_child_span(source, item.span, parameter.span)?;
                    validate_identifier(source, parameter.span, parameter.name.span)?;
                    validate_child_span(source, parameter.span, parameter.ty.span)?;
                }
                push_ast_work(&mut work, AstWork::Block(function.body, item.span))?;
            }
            ItemKind::Error => {
                return Err(vec![IrError::new(IrErrorKind::InvalidAst, Some(item.span))]);
            }
        }
    }

    while let Some(task) = work.pop() {
        match task {
            AstWork::Block(id, parent) => {
                let block = tree.block(id).ok_or_else(|| one(IrErrorKind::InvalidAst))?;
                if !mark(&mut seen_blocks, id.index())
                    || !valid_span(source, block.span)
                    || !contained(parent, block.span)
                {
                    return Err(vec![IrError::new(
                        IrErrorKind::InvalidAst,
                        Some(block.span),
                    )]);
                }
                for statement in &block.statements {
                    push_ast_work(&mut work, AstWork::Statement(*statement, block.span))?;
                }
            }
            AstWork::Statement(id, parent) => {
                let statement = tree
                    .statement(id)
                    .ok_or_else(|| one(IrErrorKind::InvalidAst))?;
                if !mark(&mut seen_statements, id.index())
                    || !valid_span(source, statement.span)
                    || !contained(parent, statement.span)
                {
                    return Err(vec![IrError::new(
                        IrErrorKind::InvalidAst,
                        Some(statement.span),
                    )]);
                }
                match &statement.kind {
                    StatementKind::Binding {
                        name,
                        annotation,
                        initializer,
                        ..
                    } => {
                        validate_identifier(source, statement.span, name.span)?;
                        if let Some(annotation) = annotation {
                            validate_child_span(source, statement.span, annotation.span)?;
                        }
                        push_ast_work(
                            &mut work,
                            AstWork::Expression(*initializer, statement.span),
                        )?;
                    }
                    StatementKind::Assignment { target, value } => {
                        validate_identifier(source, statement.span, target.span)?;
                        push_ast_work(&mut work, AstWork::Expression(*value, statement.span))?;
                    }
                    StatementKind::Call(expression) | StatementKind::Return(Some(expression)) => {
                        push_ast_work(&mut work, AstWork::Expression(*expression, statement.span))?;
                    }
                    StatementKind::Return(None)
                    | StatementKind::Break
                    | StatementKind::Continue => {}
                    StatementKind::If {
                        condition,
                        then_block,
                        else_block,
                    } => {
                        push_ast_work(&mut work, AstWork::Expression(*condition, statement.span))?;
                        push_ast_work(&mut work, AstWork::Block(*then_block, statement.span))?;
                        if let Some(block) = else_block {
                            push_ast_work(&mut work, AstWork::Block(*block, statement.span))?;
                        }
                    }
                    StatementKind::While { condition, body } => {
                        push_ast_work(&mut work, AstWork::Expression(*condition, statement.span))?;
                        push_ast_work(&mut work, AstWork::Block(*body, statement.span))?;
                    }
                    StatementKind::Block(block) => {
                        push_ast_work(&mut work, AstWork::Block(*block, statement.span))?
                    }
                    StatementKind::Error => {
                        return Err(vec![IrError::new(
                            IrErrorKind::InvalidAst,
                            Some(statement.span),
                        )]);
                    }
                }
            }
            AstWork::Expression(id, parent) => {
                let expression = tree
                    .expression(id)
                    .ok_or_else(|| one(IrErrorKind::InvalidAst))?;
                if !mark(&mut seen_expressions, id.index())
                    || !valid_span(source, expression.span)
                    || !contained(parent, expression.span)
                {
                    return Err(vec![IrError::new(
                        IrErrorKind::InvalidAst,
                        Some(expression.span),
                    )]);
                }
                match &expression.kind {
                    ExpressionKind::IntegerLiteral
                    | ExpressionKind::BooleanLiteral(_)
                    | ExpressionKind::UnitLiteral => {}
                    ExpressionKind::Name(identifier) => {
                        validate_identifier(source, expression.span, identifier.span)?
                    }
                    ExpressionKind::Call { callee, arguments } => {
                        validate_identifier(source, expression.span, callee.span)?;
                        for argument in arguments {
                            push_ast_work(
                                &mut work,
                                AstWork::Expression(*argument, expression.span),
                            )?;
                        }
                    }
                    ExpressionKind::Unary { operand, .. } | ExpressionKind::Group(operand) => {
                        push_ast_work(&mut work, AstWork::Expression(*operand, expression.span))?;
                    }
                    ExpressionKind::Binary { left, right, .. } => {
                        push_ast_work(&mut work, AstWork::Expression(*left, expression.span))?;
                        push_ast_work(&mut work, AstWork::Expression(*right, expression.span))?;
                    }
                    ExpressionKind::Error => {
                        return Err(vec![IrError::new(
                            IrErrorKind::InvalidAst,
                            Some(expression.span),
                        )]);
                    }
                }
            }
        }
        if work.len() > MAX_IR_LOWER_WORK {
            return Err(one(IrErrorKind::ResourceLimit));
        }
    }
    if seen_blocks.iter().any(|seen| !seen)
        || seen_statements.iter().any(|seen| !seen)
        || seen_expressions.iter().any(|seen| !seen)
    {
        return Err(one(IrErrorKind::InvalidAst));
    }
    Ok(())
}

fn push_ast_work(work: &mut Vec<AstWork>, task: AstWork) -> Result<(), Vec<IrError>> {
    work.try_reserve(1).map_err(|_| allocation_error())?;
    work.push(task);
    Ok(())
}

fn mark(seen: &mut [bool], index: usize) -> bool {
    let Some(value) = seen.get_mut(index) else {
        return false;
    };
    if *value {
        false
    } else {
        *value = true;
        true
    }
}

fn contained(parent: Span, child: Span) -> bool {
    parent.source_id() == child.source_id()
        && parent.start() <= child.start()
        && parent.end() >= child.end()
}

fn validate_child_span(source: &Source, parent: Span, child: Span) -> Result<(), Vec<IrError>> {
    if valid_span(source, child) && contained(parent, child) {
        Ok(())
    } else {
        Err(vec![IrError::new(IrErrorKind::InvalidAst, Some(child))])
    }
}

fn validate_identifier(
    source: &Source,
    parent: Span,
    identifier: Span,
) -> Result<(), Vec<IrError>> {
    validate_child_span(source, parent, identifier)
}

fn has_errors(diagnostics: &[Diagnostic]) -> bool {
    diagnostics
        .iter()
        .any(|diagnostic| diagnostic.severity == Severity::Error)
}

fn valid_span(source: &Source, span: Span) -> bool {
    span.source_id() == source.id() && source.slice(span).is_ok()
}

fn one(kind: IrErrorKind) -> Vec<IrError> {
    vec![IrError::new(kind, None)]
}

fn allocation_error() -> Vec<IrError> {
    one(IrErrorKind::Allocation)
}

fn filled_vec<T: Clone>(length: usize, value: T) -> Result<Vec<T>, ()> {
    let mut values = Vec::new();
    values.try_reserve_exact(length).map_err(|_| ())?;
    values.resize(length, value);
    Ok(values)
}

fn symbol_for_declaration(
    semantic: &SemanticOutput,
    declaration: DeclarationNode,
) -> Option<SymbolId> {
    semantic
        .symbols
        .iter()
        .find(|symbol| symbol.declaration == declaration)
        .map(|symbol| symbol.id)
}

#[derive(Clone, Copy)]
enum LocalRef {
    Value(ValueId),
    Slot(SlotId),
}

#[derive(Clone, Copy)]
struct LoopFrame {
    statement: saenvar_ast::StmtId,
    continue_block: BlockId,
    break_block: BlockId,
}

#[derive(Clone, Copy)]
enum ExprTask {
    Visit(ExprId),
    FinishGroup {
        id: ExprId,
        child: ExprId,
    },
    FinishUnary {
        id: ExprId,
        operator: UnaryOperator,
        operand: ExprId,
    },
    FinishBinary {
        id: ExprId,
        operator: BinaryOperator,
        left: ExprId,
        right: ExprId,
    },
    AfterLogicLeft {
        id: ExprId,
        operator: BinaryOperator,
        right: ExprId,
    },
    FinishLogicRight {
        id: ExprId,
        operator: BinaryOperator,
        right: ExprId,
        short_block: BlockId,
    },
    FinishCall {
        id: ExprId,
    },
}

struct FunctionBuilder<'a> {
    source: &'a Source,
    tree: &'a SyntaxTree,
    semantic: &'a SemanticOutput,
    typed: &'a TypeCheckOutput,
    function_ids: &'a [Option<crate::module::FunctionId>],
    item_index: usize,
    symbol: SymbolId,
    name: String,
    result: TypeId,
    span: Span,
    parameters: Vec<IrParameter>,
    value_types: Vec<TypeId>,
    slots: Vec<IrSlot>,
    blocks: Vec<BasicBlock>,
    current: Option<BlockId>,
    locals: Vec<Option<LocalRef>>,
    expression_values: Vec<Option<ValueId>>,
    loops: Vec<LoopFrame>,
    steps: usize,
    instruction_count: usize,
}

impl<'a> FunctionBuilder<'a> {
    #[allow(clippy::too_many_arguments)]
    fn new(
        source: &'a Source,
        tree: &'a SyntaxTree,
        semantic: &'a SemanticOutput,
        typed: &'a TypeCheckOutput,
        function_ids: &'a [Option<crate::module::FunctionId>],
        item_index: usize,
        symbol: SymbolId,
        name: String,
        result: TypeId,
        span: Span,
    ) -> Result<Self, Vec<IrError>> {
        let locals = filled_vec(semantic.symbols.len(), None).map_err(|_| allocation_error())?;
        let expression_values =
            filled_vec(tree.expression_count(), None).map_err(|_| allocation_error())?;
        let mut builder = Self {
            source,
            tree,
            semantic,
            typed,
            function_ids,
            item_index,
            symbol,
            name,
            result,
            span,
            parameters: Vec::new(),
            value_types: Vec::new(),
            slots: Vec::new(),
            blocks: Vec::new(),
            current: None,
            locals,
            expression_values,
            loops: Vec::new(),
            steps: 0,
            instruction_count: 0,
        };
        let entry = builder.create_block(Some(span))?;
        builder.current = Some(entry);
        Ok(builder)
    }

    fn add_parameters(
        &mut self,
        declaration: &saenvar_ast::FunctionDecl,
    ) -> Result<(), Vec<IrError>> {
        self.parameters
            .try_reserve_exact(declaration.parameters.len())
            .map_err(|_| allocation_error())?;
        for (parameter_index, parameter) in declaration.parameters.iter().enumerate() {
            let symbol = symbol_for_declaration(
                self.semantic,
                DeclarationNode::Parameter {
                    function_item_index: self.item_index,
                    parameter_index,
                },
            )
            .ok_or_else(|| {
                vec![IrError::new(
                    IrErrorKind::InvalidSemanticOutput,
                    Some(parameter.span),
                )]
            })?;
            let ty = TypeId::from_primitive(parameter.ty.primitive);
            if self
                .typed
                .symbol_types
                .get(symbol.index())
                .copied()
                .flatten()
                != Some(ty)
            {
                return Err(vec![IrError::new(
                    IrErrorKind::InvalidTypeCheckOutput,
                    Some(parameter.span),
                )]);
            }
            let value = self.new_value(ty)?;
            self.parameters.push(IrParameter {
                symbol,
                value,
                ty,
                span: parameter.span,
            });
            self.locals[symbol.index()] = Some(LocalRef::Value(value));
        }
        Ok(())
    }

    fn lower_block(&mut self, block_id: AstBlockId) -> Result<(), Vec<IrError>> {
        let block = self
            .tree
            .block(block_id)
            .ok_or_else(|| one(IrErrorKind::InvalidAst))?;
        for statement_id in &block.statements {
            if self.current.is_none() {
                break;
            }
            self.lower_statement(*statement_id)?;
        }
        Ok(())
    }

    fn lower_statement(&mut self, id: saenvar_ast::StmtId) -> Result<(), Vec<IrError>> {
        let statement = self
            .tree
            .statement(id)
            .ok_or_else(|| one(IrErrorKind::InvalidAst))?;
        let span = statement.span;
        match &statement.kind {
            StatementKind::Binding {
                mutable,
                initializer,
                ..
            } => {
                let initial = self.lower_expression(*initializer)?;
                let symbol = symbol_for_declaration(
                    self.semantic,
                    DeclarationNode::LocalBinding { statement: id },
                )
                .ok_or_else(|| {
                    vec![IrError::new(IrErrorKind::InvalidSemanticOutput, Some(span))]
                })?;
                let ty = self
                    .typed
                    .symbol_types
                    .get(symbol.index())
                    .copied()
                    .flatten()
                    .ok_or_else(|| {
                        vec![IrError::new(
                            IrErrorKind::InvalidTypeCheckOutput,
                            Some(span),
                        )]
                    })?;
                if self.value_type(initial)? != ty {
                    return Err(vec![IrError::new(
                        IrErrorKind::InvalidOperation,
                        Some(span),
                    )]);
                }
                if *mutable {
                    let slot = self.new_slot(symbol, ty, true, span)?;
                    self.emit(
                        InstructionKind::StoreSlot {
                            slot,
                            value: initial,
                            mode: StoreMode::Initialize,
                        },
                        Some(span),
                    )?;
                    self.locals[symbol.index()] = Some(LocalRef::Slot(slot));
                } else {
                    self.locals[symbol.index()] = Some(LocalRef::Value(initial));
                }
            }
            StatementKind::Assignment { value, .. } => {
                let assigned = self.lower_expression(*value)?;
                let symbol = self
                    .semantic
                    .references
                    .iter()
                    .find_map(|reference| match reference.site {
                        ReferenceSite::AssignmentTarget(target) if target == id => {
                            match reference.target {
                                ResolutionTarget::Resolved(symbol) => Some(symbol),
                                _ => None,
                            }
                        }
                        _ => None,
                    })
                    .ok_or_else(|| {
                        vec![IrError::new(IrErrorKind::InvalidSemanticOutput, Some(span))]
                    })?;
                let Some(Some(LocalRef::Slot(slot))) = self.locals.get(symbol.index()).copied()
                else {
                    return Err(vec![IrError::new(IrErrorKind::InvalidSlot, Some(span))]);
                };
                self.emit(
                    InstructionKind::StoreSlot {
                        slot,
                        value: assigned,
                        mode: StoreMode::Assign,
                    },
                    Some(span),
                )?;
            }
            StatementKind::Call(expression) => {
                let _ = self.lower_expression(*expression)?;
            }
            StatementKind::Return(expression) => {
                let value = if let Some(expression) = expression {
                    self.lower_expression(*expression)?
                } else {
                    self.emit_constant(ConstantValue::Unit, TypeId::UNIT, Some(span))?
                };
                if self.value_type(value)? != self.result {
                    return Err(vec![IrError::new(IrErrorKind::InvalidReturn, Some(span))]);
                }
                self.terminate(TerminatorKind::Return { value }, Some(span))?;
                self.current = None;
            }
            StatementKind::If {
                condition,
                then_block,
                else_block,
            } => {
                let condition_value = self.lower_expression(*condition)?;
                let then_id = self.create_block(self.tree.block(*then_block).map(|b| b.span))?;
                let else_id = self.create_block(
                    else_block.and_then(|block| self.tree.block(block).map(|b| b.span)),
                )?;
                self.terminate(
                    TerminatorKind::Branch {
                        condition: condition_value,
                        then_block: then_id,
                        else_block: else_id,
                    },
                    Some(
                        self.tree
                            .expression(*condition)
                            .ok_or_else(|| one(IrErrorKind::InvalidAst))?
                            .span,
                    ),
                )?;
                self.current = Some(then_id);
                self.lower_block(*then_block)?;
                let then_end = self.current;
                self.current = Some(else_id);
                if let Some(block) = else_block {
                    self.lower_block(*block)?;
                }
                let else_end = self.current;
                if then_end.is_some() || else_end.is_some() {
                    let merge = self.create_block(Some(span))?;
                    if let Some(end) = then_end {
                        self.current = Some(end);
                        self.terminate(TerminatorKind::Jump { target: merge }, Some(span))?;
                    }
                    if let Some(end) = else_end {
                        self.current = Some(end);
                        self.terminate(TerminatorKind::Jump { target: merge }, Some(span))?;
                    }
                    self.current = Some(merge);
                } else {
                    self.current = None;
                }
            }
            StatementKind::While { condition, body } => {
                let header = self.create_block(Some(
                    self.tree
                        .expression(*condition)
                        .ok_or_else(|| one(IrErrorKind::InvalidAst))?
                        .span,
                ))?;
                let body_id = self.create_block(self.tree.block(*body).map(|b| b.span))?;
                let exit = self.create_block(Some(span))?;
                self.terminate(TerminatorKind::Jump { target: header }, Some(span))?;
                self.current = Some(header);
                let condition_value = self.lower_expression(*condition)?;
                self.terminate(
                    TerminatorKind::Branch {
                        condition: condition_value,
                        then_block: body_id,
                        else_block: exit,
                    },
                    Some(
                        self.tree
                            .expression(*condition)
                            .ok_or_else(|| one(IrErrorKind::InvalidAst))?
                            .span,
                    ),
                )?;
                self.loops.try_reserve(1).map_err(|_| allocation_error())?;
                self.loops.push(LoopFrame {
                    statement: id,
                    continue_block: header,
                    break_block: exit,
                });
                self.current = Some(body_id);
                self.lower_block(*body)?;
                self.loops.pop();
                if let Some(end) = self.current {
                    self.current = Some(end);
                    self.terminate(TerminatorKind::Jump { target: header }, Some(span))?;
                }
                self.current = Some(exit);
            }
            StatementKind::Break | StatementKind::Continue => {
                let target_stmt = self
                    .semantic
                    .loop_targets
                    .iter()
                    .find(|target| target.transfer == id)
                    .and_then(|target| match target.kind {
                        LoopTargetKind::While(while_statement) => Some(while_statement),
                        LoopTargetKind::OutsideLoop => None,
                    })
                    .ok_or_else(|| {
                        vec![IrError::new(IrErrorKind::InvalidSemanticOutput, Some(span))]
                    })?;
                let loop_frame = self
                    .loops
                    .iter()
                    .rev()
                    .find(|frame| frame.statement == target_stmt)
                    .copied()
                    .ok_or_else(|| {
                        vec![IrError::new(IrErrorKind::InvalidControlFlow, Some(span))]
                    })?;
                let target = if matches!(statement.kind, StatementKind::Break) {
                    loop_frame.break_block
                } else {
                    loop_frame.continue_block
                };
                self.terminate(TerminatorKind::Jump { target }, Some(span))?;
                self.current = None;
            }
            StatementKind::Block(block) => self.lower_block(*block)?,
            StatementKind::Error => {
                return Err(vec![IrError::new(IrErrorKind::InvalidAst, Some(span))]);
            }
        }
        Ok(())
    }

    fn lower_expression(&mut self, root: ExprId) -> Result<ValueId, Vec<IrError>> {
        let mut work = Vec::new();
        work.try_reserve(1).map_err(|_| allocation_error())?;
        work.push(ExprTask::Visit(root));
        while let Some(task) = work.pop() {
            self.steps = self
                .steps
                .checked_add(1)
                .ok_or_else(|| one(IrErrorKind::ResourceLimit))?;
            if self.steps > MAX_IR_LOWER_WORK {
                return Err(one(IrErrorKind::ResourceLimit));
            }
            match task {
                ExprTask::Visit(id) => {
                    let expression = self
                        .tree
                        .expression(id)
                        .ok_or_else(|| one(IrErrorKind::InvalidAst))?;
                    let ty = self.expression_type(id)?;
                    match &expression.kind {
                        ExpressionKind::IntegerLiteral => {
                            let magnitude = parse_magnitude(
                                self.source.slice(expression.span).map_err(|_| {
                                    vec![IrError::new(
                                        IrErrorKind::InvalidSpan,
                                        Some(expression.span),
                                    )]
                                })?,
                            )
                            .ok_or_else(|| {
                                vec![IrError::new(
                                    IrErrorKind::InvalidConstant,
                                    Some(expression.span),
                                )]
                            })?;
                            let value = contextual_integer(
                                magnitude,
                                false,
                                ty,
                                self.typed.target_properties(),
                            )
                            .map_err(|_| {
                                vec![IrError::new(
                                    IrErrorKind::InvalidConstant,
                                    Some(expression.span),
                                )]
                            })?;
                            let result = self.emit_constant(
                                ConstantValue::Integer { ty, value },
                                ty,
                                Some(expression.span),
                            )?;
                            self.set_expression_value(id, result)?;
                        }
                        ExpressionKind::BooleanLiteral(value) => {
                            let result = self.emit_constant(
                                ConstantValue::Boolean(*value),
                                TypeId::BOOL,
                                Some(expression.span),
                            )?;
                            self.set_expression_value(id, result)?;
                        }
                        ExpressionKind::UnitLiteral => {
                            let result = self.emit_constant(
                                ConstantValue::Unit,
                                TypeId::UNIT,
                                Some(expression.span),
                            )?;
                            self.set_expression_value(id, result)?;
                        }
                        ExpressionKind::Name(_) => {
                            let symbol = self.resolved_symbol(
                                ReferenceSite::ValueExpression(id),
                                expression.span,
                            )?;
                            let result = self.lower_name(symbol, ty, expression.span)?;
                            self.set_expression_value(id, result)?;
                        }
                        ExpressionKind::Call { .. } => {
                            work.try_reserve(1).map_err(|_| allocation_error())?;
                            work.push(ExprTask::FinishCall { id });
                            let ExpressionKind::Call { arguments, .. } = &expression.kind else {
                                return Err(vec![IrError::new(
                                    IrErrorKind::InvalidAst,
                                    Some(expression.span),
                                )]);
                            };
                            work.try_reserve(arguments.len())
                                .map_err(|_| allocation_error())?;
                            for argument in arguments.iter().rev() {
                                work.push(ExprTask::Visit(*argument));
                            }
                        }
                        ExpressionKind::Group(child) => {
                            work.try_reserve(2).map_err(|_| allocation_error())?;
                            work.push(ExprTask::FinishGroup { id, child: *child });
                            work.push(ExprTask::Visit(*child));
                        }
                        ExpressionKind::Unary { operator, operand } => {
                            if *operator == UnaryOperator::Negate {
                                if let Some(literal) = grouped_integer_literal(self.tree, *operand)?
                                {
                                    let literal_span = self
                                        .tree
                                        .expression(literal)
                                        .ok_or_else(|| one(IrErrorKind::InvalidAst))?
                                        .span;
                                    let magnitude = parse_magnitude(
                                        self.source.slice(literal_span).map_err(|_| {
                                            vec![IrError::new(
                                                IrErrorKind::InvalidSpan,
                                                Some(literal_span),
                                            )]
                                        })?,
                                    )
                                    .ok_or_else(|| {
                                        vec![IrError::new(
                                            IrErrorKind::InvalidConstant,
                                            Some(literal_span),
                                        )]
                                    })?;
                                    let value = contextual_integer(
                                        magnitude,
                                        true,
                                        ty,
                                        self.typed.target_properties(),
                                    )
                                    .map_err(|_| {
                                        vec![IrError::new(
                                            IrErrorKind::InvalidConstant,
                                            Some(expression.span),
                                        )]
                                    })?;
                                    let result = self.emit_constant(
                                        ConstantValue::Integer { ty, value },
                                        ty,
                                        Some(expression.span),
                                    )?;
                                    self.set_expression_value(id, result)?;
                                } else {
                                    work.try_reserve(2).map_err(|_| allocation_error())?;
                                    work.push(ExprTask::FinishUnary {
                                        id,
                                        operator: *operator,
                                        operand: *operand,
                                    });
                                    work.push(ExprTask::Visit(*operand));
                                }
                            } else {
                                work.try_reserve(2).map_err(|_| allocation_error())?;
                                work.push(ExprTask::FinishUnary {
                                    id,
                                    operator: *operator,
                                    operand: *operand,
                                });
                                work.push(ExprTask::Visit(*operand));
                            }
                        }
                        ExpressionKind::Binary {
                            operator,
                            left,
                            right,
                        } if matches!(operator, BinaryOperator::And | BinaryOperator::Or) => {
                            work.try_reserve(2).map_err(|_| allocation_error())?;
                            work.push(ExprTask::AfterLogicLeft {
                                id,
                                operator: *operator,
                                right: *right,
                            });
                            work.push(ExprTask::Visit(*left));
                        }
                        ExpressionKind::Binary {
                            operator,
                            left,
                            right,
                        } => {
                            work.try_reserve(3).map_err(|_| allocation_error())?;
                            work.push(ExprTask::FinishBinary {
                                id,
                                operator: *operator,
                                left: *left,
                                right: *right,
                            });
                            work.push(ExprTask::Visit(*right));
                            work.push(ExprTask::Visit(*left));
                        }
                        ExpressionKind::Error => {
                            return Err(vec![IrError::new(
                                IrErrorKind::InvalidAst,
                                Some(expression.span),
                            )]);
                        }
                    }
                }
                ExprTask::FinishGroup { id, child } => {
                    let value = self.expression_value(child)?;
                    self.set_expression_value(id, value)?;
                }
                ExprTask::FinishUnary {
                    id,
                    operator,
                    operand,
                } => {
                    let operand_value = self.expression_value(operand)?;
                    let span = self
                        .tree
                        .expression(id)
                        .ok_or_else(|| one(IrErrorKind::InvalidAst))?
                        .span;
                    let result_type = self.expression_type(id)?;
                    let result = match operator {
                        UnaryOperator::Not => {
                            let result = self.new_value(TypeId::BOOL)?;
                            self.emit(
                                InstructionKind::BooleanNot {
                                    result,
                                    operand: operand_value,
                                },
                                Some(span),
                            )?;
                            result
                        }
                        UnaryOperator::Negate => {
                            self.emit_checked_unary(operand_value, result_type, span)?
                        }
                    };
                    self.set_expression_value(id, result)?;
                }
                ExprTask::FinishBinary {
                    id,
                    operator,
                    left,
                    right,
                } => {
                    let left_value = self.expression_value(left)?;
                    let right_value = self.expression_value(right)?;
                    let span = self
                        .tree
                        .expression(id)
                        .ok_or_else(|| one(IrErrorKind::InvalidAst))?
                        .span;
                    let result_type = self.expression_type(id)?;
                    let result = match operator {
                        BinaryOperator::Add => self.emit_checked_binary(
                            CheckedOp::Add,
                            left_value,
                            right_value,
                            result_type,
                            span,
                        )?,
                        BinaryOperator::Subtract => self.emit_checked_binary(
                            CheckedOp::Subtract,
                            left_value,
                            right_value,
                            result_type,
                            span,
                        )?,
                        BinaryOperator::Multiply => self.emit_checked_binary(
                            CheckedOp::Multiply,
                            left_value,
                            right_value,
                            result_type,
                            span,
                        )?,
                        BinaryOperator::Divide => self.emit_checked_binary(
                            CheckedOp::Divide,
                            left_value,
                            right_value,
                            result_type,
                            span,
                        )?,
                        BinaryOperator::Remainder => self.emit_checked_binary(
                            CheckedOp::Remainder,
                            left_value,
                            right_value,
                            result_type,
                            span,
                        )?,
                        BinaryOperator::Less => {
                            self.emit_compare(CompareOp::Less, left_value, right_value, span)?
                        }
                        BinaryOperator::LessEqual => {
                            self.emit_compare(CompareOp::LessEqual, left_value, right_value, span)?
                        }
                        BinaryOperator::Greater => {
                            self.emit_compare(CompareOp::Greater, left_value, right_value, span)?
                        }
                        BinaryOperator::GreaterEqual => self.emit_compare(
                            CompareOp::GreaterEqual,
                            left_value,
                            right_value,
                            span,
                        )?,
                        BinaryOperator::Equal => {
                            self.emit_compare(CompareOp::Equal, left_value, right_value, span)?
                        }
                        BinaryOperator::NotEqual => {
                            self.emit_compare(CompareOp::NotEqual, left_value, right_value, span)?
                        }
                        BinaryOperator::And | BinaryOperator::Or => {
                            return Err(vec![IrError::new(
                                IrErrorKind::InvalidOperation,
                                Some(span),
                            )]);
                        }
                    };
                    self.set_expression_value(id, result)?;
                }
                ExprTask::AfterLogicLeft {
                    id,
                    operator,
                    right,
                } => {
                    let left = self.expression_value_for_logic(id)?;
                    self.current
                        .ok_or_else(|| one(IrErrorKind::InvalidControlFlow))?;
                    let rhs_block = self.create_block(None)?;
                    let short_block = self.create_block(None)?;
                    self.terminate(
                        TerminatorKind::Branch {
                            condition: left,
                            then_block: if operator == BinaryOperator::And {
                                rhs_block
                            } else {
                                short_block
                            },
                            else_block: if operator == BinaryOperator::And {
                                short_block
                            } else {
                                rhs_block
                            },
                        },
                        self.tree.expression(id).map(|expression| expression.span),
                    )?;
                    let rhs_tasks = 2;
                    work.try_reserve(rhs_tasks)
                        .map_err(|_| allocation_error())?;
                    work.push(ExprTask::FinishLogicRight {
                        id,
                        operator,
                        right,
                        short_block,
                    });
                    work.push(ExprTask::Visit(right));
                    self.current = Some(rhs_block);
                }
                ExprTask::FinishLogicRight {
                    id,
                    operator,
                    right,
                    short_block,
                } => {
                    let rhs = self.expression_value(right)?;
                    let rhs_end = self
                        .current
                        .ok_or_else(|| one(IrErrorKind::InvalidControlFlow))?;
                    self.current = Some(short_block);
                    let short_value = self.emit_constant(
                        ConstantValue::Boolean(operator == BinaryOperator::Or),
                        TypeId::BOOL,
                        self.tree.expression(id).map(|expression| expression.span),
                    )?;
                    let short_end = self
                        .current
                        .ok_or_else(|| one(IrErrorKind::InvalidControlFlow))?;
                    let merge = self
                        .create_block(self.tree.expression(id).map(|expression| expression.span))?;
                    self.current = Some(rhs_end);
                    self.terminate(TerminatorKind::Jump { target: merge }, None)?;
                    self.current = Some(short_end);
                    self.terminate(TerminatorKind::Jump { target: merge }, None)?;
                    let result = self.new_value(TypeId::BOOL)?;
                    self.current = Some(merge);
                    self.emit(
                        InstructionKind::MergeValue {
                            result,
                            incoming: vec![
                                MergeIncoming {
                                    predecessor: rhs_end,
                                    value: rhs,
                                },
                                MergeIncoming {
                                    predecessor: short_block,
                                    value: short_value,
                                },
                            ],
                        },
                        self.tree.expression(id).map(|expression| expression.span),
                    )?;
                    self.set_expression_value(id, result)?;
                }
                ExprTask::FinishCall { id } => {
                    let expression = self
                        .tree
                        .expression(id)
                        .ok_or_else(|| one(IrErrorKind::InvalidAst))?;
                    let ExpressionKind::Call { arguments, .. } = &expression.kind else {
                        return Err(vec![IrError::new(
                            IrErrorKind::InvalidAst,
                            Some(expression.span),
                        )]);
                    };
                    let mut values = Vec::new();
                    values
                        .try_reserve_exact(arguments.len())
                        .map_err(|_| allocation_error())?;
                    for argument in arguments {
                        values.push(self.expression_value(*argument)?);
                    }
                    let callee =
                        self.resolved_symbol(ReferenceSite::DirectCallCallee(id), expression.span)?;
                    let result_type = self.expression_type(id)?;
                    let result = self.emit_call(callee, values, result_type, expression.span)?;
                    self.set_expression_value(id, result)?;
                }
            }
        }
        self.expression_value(root)
    }

    fn expression_value_for_logic(&self, id: ExprId) -> Result<ValueId, Vec<IrError>> {
        let expression = self
            .tree
            .expression(id)
            .ok_or_else(|| one(IrErrorKind::InvalidAst))?;
        let ExpressionKind::Binary { left, .. } = expression.kind else {
            return Err(vec![IrError::new(
                IrErrorKind::InvalidAst,
                Some(expression.span),
            )]);
        };
        self.expression_value(left)
    }

    fn lower_name(
        &mut self,
        symbol: SymbolId,
        ty: TypeId,
        span: Span,
    ) -> Result<ValueId, Vec<IrError>> {
        let record = self
            .semantic
            .symbols
            .get(symbol.index())
            .ok_or_else(|| one(IrErrorKind::InvalidSemanticOutput))?;
        match record.kind {
            SymbolKind::Constant => {
                let value = self
                    .typed
                    .constant_values
                    .get(symbol.index())
                    .copied()
                    .flatten()
                    .ok_or_else(|| vec![IrError::new(IrErrorKind::InvalidConstant, Some(span))])?;
                if value.ty() != ty {
                    return Err(vec![IrError::new(IrErrorKind::InvalidConstant, Some(span))]);
                }
                self.emit_constant(value, ty, Some(span))
            }
            SymbolKind::Parameter | SymbolKind::ImmutableBinding | SymbolKind::MutableBinding => {
                match self.locals.get(symbol.index()).copied().flatten() {
                    Some(LocalRef::Value(value)) => {
                        if self.value_type(value)? != ty {
                            return Err(vec![IrError::new(
                                IrErrorKind::InvalidOperation,
                                Some(span),
                            )]);
                        }
                        Ok(value)
                    }
                    Some(LocalRef::Slot(slot)) => {
                        let result = self.new_value(ty)?;
                        self.emit(InstructionKind::LoadSlot { result, slot }, Some(span))?;
                        Ok(result)
                    }
                    None => Err(vec![IrError::new(IrErrorKind::InvalidSlot, Some(span))]),
                }
            }
            SymbolKind::Function => Err(vec![IrError::new(
                IrErrorKind::InvalidSemanticOutput,
                Some(span),
            )]),
        }
    }

    fn emit_checked_unary(
        &mut self,
        operand: ValueId,
        ty: TypeId,
        span: Span,
    ) -> Result<ValueId, Vec<IrError>> {
        let failure = self.create_failure_block()?;
        let operation = self
            .current
            .ok_or_else(|| one(IrErrorKind::InvalidControlFlow))?;
        let success = self.create_block(Some(span))?;
        self.terminate(
            TerminatorKind::CheckedUnary {
                op: CheckedOp::Negate,
                operand,
                success,
                failure,
            },
            Some(span),
        )?;
        let result = self.new_value(ty)?;
        self.current = Some(success);
        self.emit(
            InstructionKind::SuccessResult { result, operation },
            Some(span),
        )?;
        Ok(result)
    }

    fn emit_checked_binary(
        &mut self,
        op: CheckedOp,
        left: ValueId,
        right: ValueId,
        ty: TypeId,
        span: Span,
    ) -> Result<ValueId, Vec<IrError>> {
        let failure = self.create_failure_block()?;
        let operation = self
            .current
            .ok_or_else(|| one(IrErrorKind::InvalidControlFlow))?;
        let success = self.create_block(Some(span))?;
        self.terminate(
            TerminatorKind::CheckedBinary {
                op,
                left,
                right,
                success,
                failure,
            },
            Some(span),
        )?;
        let result = self.new_value(ty)?;
        self.current = Some(success);
        self.emit(
            InstructionKind::SuccessResult { result, operation },
            Some(span),
        )?;
        Ok(result)
    }

    fn emit_call(
        &mut self,
        callee: SymbolId,
        arguments: Vec<ValueId>,
        ty: TypeId,
        span: Span,
    ) -> Result<ValueId, Vec<IrError>> {
        if self
            .function_ids
            .get(callee.index())
            .copied()
            .flatten()
            .is_none()
        {
            return Err(vec![IrError::new(IrErrorKind::UnknownFunction, Some(span))]);
        }
        let failure = self.create_failure_block()?;
        let operation = self
            .current
            .ok_or_else(|| one(IrErrorKind::InvalidControlFlow))?;
        let success = self.create_block(Some(span))?;
        self.terminate(
            TerminatorKind::Call {
                callee,
                arguments,
                success,
                failure,
            },
            Some(span),
        )?;
        let result = self.new_value(ty)?;
        self.current = Some(success);
        self.emit(
            InstructionKind::SuccessResult { result, operation },
            Some(span),
        )?;
        Ok(result)
    }

    fn emit_compare(
        &mut self,
        op: CompareOp,
        left: ValueId,
        right: ValueId,
        span: Span,
    ) -> Result<ValueId, Vec<IrError>> {
        let result = self.new_value(TypeId::BOOL)?;
        self.emit(
            InstructionKind::Compare {
                result,
                op,
                left,
                right,
            },
            Some(span),
        )?;
        Ok(result)
    }

    fn emit_constant(
        &mut self,
        value: ConstantValue,
        ty: TypeId,
        span: Option<Span>,
    ) -> Result<ValueId, Vec<IrError>> {
        let result = self.new_value(ty)?;
        self.emit(InstructionKind::Constant { result, value }, span)?;
        Ok(result)
    }

    fn create_failure_block(&mut self) -> Result<BlockId, Vec<IrError>> {
        let block = self.create_block(None)?;
        let target = self
            .blocks
            .get_mut(block.0)
            .ok_or_else(|| one(IrErrorKind::UnknownBlock))?;
        target.terminator = Some(Terminator {
            kind: TerminatorKind::ArithmeticFailure,
            span: None,
        });
        Ok(block)
    }

    fn finish_unit_fallthrough(&mut self) -> Result<(), Vec<IrError>> {
        if let Some(current) = self.current {
            if self.result != TypeId::UNIT {
                return Err(vec![IrError::new(
                    IrErrorKind::InvalidReturn,
                    Some(self.span),
                )]);
            }
            let value = self.emit_constant(ConstantValue::Unit, TypeId::UNIT, Some(self.span))?;
            self.current = Some(current);
            self.terminate(TerminatorKind::Return { value }, Some(self.span))?;
            self.current = None;
        }
        Ok(())
    }

    fn finish(self) -> Result<IrFunction, Vec<IrError>> {
        if self.blocks.iter().any(|block| block.terminator.is_none()) {
            return Err(one(IrErrorKind::MissingTerminator));
        }
        Ok(IrFunction {
            symbol: self.symbol,
            name: self.name,
            parameters: self.parameters,
            result: self.result,
            value_types: self.value_types,
            slots: self.slots,
            blocks: self.blocks,
            entry: BlockId(0),
            span: self.span,
        })
    }

    fn create_block(&mut self, span: Option<Span>) -> Result<BlockId, Vec<IrError>> {
        if self.blocks.len() >= MAX_IR_BLOCKS_PER_FUNCTION {
            return Err(one(IrErrorKind::ResourceLimit));
        }
        self.blocks.try_reserve(1).map_err(|_| allocation_error())?;
        let id = BlockId(self.blocks.len());
        self.blocks.push(BasicBlock {
            id,
            span,
            instructions: Vec::new(),
            terminator: None,
        });
        Ok(id)
    }

    fn new_value(&mut self, ty: TypeId) -> Result<ValueId, Vec<IrError>> {
        if self.value_types.len() >= MAX_IR_VALUES_PER_FUNCTION {
            return Err(one(IrErrorKind::ResourceLimit));
        }
        self.value_types
            .try_reserve(1)
            .map_err(|_| allocation_error())?;
        let id = ValueId(self.value_types.len());
        self.value_types.push(ty);
        Ok(id)
    }

    fn new_slot(
        &mut self,
        symbol: SymbolId,
        ty: TypeId,
        mutable: bool,
        span: Span,
    ) -> Result<SlotId, Vec<IrError>> {
        if self.slots.len() >= MAX_IR_VALUES_PER_FUNCTION {
            return Err(one(IrErrorKind::ResourceLimit));
        }
        self.slots.try_reserve(1).map_err(|_| allocation_error())?;
        let id = SlotId(self.slots.len());
        self.slots.push(IrSlot {
            id,
            symbol,
            ty,
            mutable,
            span,
        });
        Ok(id)
    }

    fn emit(&mut self, kind: InstructionKind, span: Option<Span>) -> Result<(), Vec<IrError>> {
        let block_id = self
            .current
            .ok_or_else(|| one(IrErrorKind::InvalidControlFlow))?;
        if self.instruction_count >= MAX_IR_INSTRUCTIONS_PER_FUNCTION {
            return Err(one(IrErrorKind::ResourceLimit));
        }
        let block = self
            .blocks
            .get_mut(block_id.0)
            .ok_or_else(|| one(IrErrorKind::UnknownBlock))?;
        block
            .instructions
            .try_reserve(1)
            .map_err(|_| allocation_error())?;
        block.instructions.push(Instruction { kind, span });
        self.instruction_count += 1;
        Ok(())
    }

    fn terminate(&mut self, kind: TerminatorKind, span: Option<Span>) -> Result<(), Vec<IrError>> {
        let block_id = self
            .current
            .ok_or_else(|| one(IrErrorKind::InvalidControlFlow))?;
        let block = self
            .blocks
            .get_mut(block_id.0)
            .ok_or_else(|| one(IrErrorKind::UnknownBlock))?;
        if block.terminator.is_some() {
            return Err(vec![IrError::new(IrErrorKind::InvalidControlFlow, span)]);
        }
        block.terminator = Some(Terminator { kind, span });
        Ok(())
    }

    fn set_expression_value(&mut self, id: ExprId, value: ValueId) -> Result<(), Vec<IrError>> {
        let slot = self
            .expression_values
            .get_mut(id.index())
            .ok_or_else(|| one(IrErrorKind::InvalidAst))?;
        if slot.replace(value).is_some() {
            return Err(one(IrErrorKind::InvalidAst));
        }
        Ok(())
    }

    fn expression_value(&self, id: ExprId) -> Result<ValueId, Vec<IrError>> {
        self.expression_values
            .get(id.index())
            .copied()
            .flatten()
            .ok_or_else(|| one(IrErrorKind::InvalidAst))
    }

    fn expression_type(&self, id: ExprId) -> Result<TypeId, Vec<IrError>> {
        match self.typed.expression_types.get(id.index()) {
            Some(ExpressionType::Known(ty)) => Ok(*ty),
            _ => Err(one(IrErrorKind::InvalidTypeCheckOutput)),
        }
    }

    fn value_type(&self, id: ValueId) -> Result<TypeId, Vec<IrError>> {
        self.value_types
            .get(id.0)
            .copied()
            .ok_or_else(|| one(IrErrorKind::UndefinedValue))
    }

    fn resolved_symbol(&self, site: ReferenceSite, span: Span) -> Result<SymbolId, Vec<IrError>> {
        self.semantic
            .references
            .iter()
            .find_map(|reference| {
                if reference.site == site
                    && let ResolutionTarget::Resolved(symbol) = reference.target
                {
                    return Some(symbol);
                }
                None
            })
            .ok_or_else(|| vec![IrError::new(IrErrorKind::InvalidSemanticOutput, Some(span))])
    }
}

fn parse_magnitude(text: &str) -> Option<u128> {
    let mut value = 0_u128;
    let mut digits = 0_usize;
    for byte in text.bytes() {
        if byte == b'_' {
            continue;
        }
        if !byte.is_ascii_digit() {
            return None;
        }
        value = value
            .checked_mul(10)?
            .checked_add(u128::from(byte - b'0'))?;
        digits += 1;
    }
    (digits > 0).then_some(value)
}

fn grouped_integer_literal(
    tree: &SyntaxTree,
    mut id: ExprId,
) -> Result<Option<ExprId>, Vec<IrError>> {
    loop {
        match tree
            .expression(id)
            .ok_or_else(|| one(IrErrorKind::InvalidAst))?
            .kind
        {
            ExpressionKind::Group(child) => id = child,
            ExpressionKind::IntegerLiteral => return Ok(Some(id)),
            _ => return Ok(None),
        }
    }
}
