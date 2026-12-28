//! Frontend-boundary validation and static type checking over source-linked AST arenas.

use std::collections::HashMap;

use saenvar_ast::{
    BinaryOperator, BlockId, ExprId, ExpressionKind, ItemKind, StatementKind, SyntaxTree,
    UnaryOperator,
};
use saenvar_lexer::{
    Diagnostic, DiagnosticCode, LexOutput, SecondaryLocation, Severity, Source, SourceId, Span,
    TokenKind,
};
use saenvar_parser::ParseOutput;
use saenvar_sema::{
    AnalysisStatus, DeclarationNode, DeferredReason, LoopTargetKind, Namespace, ReferenceSite,
    ResolutionTarget, SemanticOutput, SymbolId, SymbolKind,
};

use crate::calls::FunctionSignature;
use crate::const_eval::{ConstEvalContext, ConstEvalError, ConstantValue, evaluate_constant};
use crate::contextual_typing::{LiteralFitError, contextual_integer};
use crate::diagnostics::{DiagnosticDetail, DiagnosticType};
use crate::integer_domain::integer_domain;
use crate::limits::{
    MAX_CONST_EVAL_STEPS, MAX_TYPE_DIAGNOSTICS, MAX_TYPE_RECORDS, MAX_TYPE_WORKLIST,
    TypeCheckFailure, TypeCheckStatus,
};
use crate::primitive::is_integer;
use crate::reachability::ReachabilityState;
use crate::returns::ReturnFlow;
use crate::target_properties::TargetProperties;
use crate::type_id::TypeId;

/// Type fact for one AST expression. Invalid states suppress dependent diagnostic cascades.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ExpressionType {
    Known(TypeId),
    Undetermined,
    Invalid,
}

/// Source- and AST-linked static type-check result. Side tables use AST/Symbol IDs from inputs.
#[derive(Clone, Debug)]
pub struct TypeCheckOutput {
    pub source_id: SourceId,
    pub tree_span: Span,
    /// Explicit target-width properties used to type `isize` and `usize`.
    target_properties: TargetProperties,
    pub status: TypeCheckStatus,
    pub symbol_types: Vec<Option<TypeId>>,
    pub expression_types: Vec<ExpressionType>,
    pub function_signatures: Vec<FunctionSignature>,
    pub constant_values: Vec<Option<ConstantValue>>,
    pub reachability: Vec<ReachabilityState>,
    pub lexical_diagnostics: Vec<Diagnostic>,
    pub syntax_diagnostics: Vec<Diagnostic>,
    pub semantic_diagnostics: Vec<Diagnostic>,
    pub diagnostics: Vec<Diagnostic>,
    pub details: Vec<DiagnosticDetail>,
    pub failure: Option<TypeCheckFailure>,
}

impl TypeCheckOutput {
    /// Explicit target-width properties used during this check.
    #[must_use]
    pub const fn target_properties(&self) -> TargetProperties {
        self.target_properties
    }

    #[must_use]
    pub const fn is_success(&self) -> bool {
        matches!(self.status, TypeCheckStatus::Complete)
    }

    #[must_use]
    pub fn has_errors(&self) -> bool {
        self.failure.is_some()
            || self
                .lexical_diagnostics
                .iter()
                .any(|d| d.severity == Severity::Error)
            || self
                .syntax_diagnostics
                .iter()
                .any(|d| d.severity == Severity::Error)
            || self
                .semantic_diagnostics
                .iter()
                .any(|d| d.severity == Severity::Error)
            || self
                .diagnostics
                .iter()
                .any(|d| d.severity == Severity::Error)
    }
}

/// Validates all preceding stage records, then checks the authorized Core 0.1 type subset.
#[must_use]
pub fn check_types(
    source: &Source,
    lex: &LexOutput,
    parse: &ParseOutput,
    semantic: &SemanticOutput,
    target: TargetProperties,
) -> TypeCheckOutput {
    let tree = parse.tree.as_ref();
    let mut output = empty_output(
        source.id(),
        tree.map_or(source.eof_span(), SyntaxTree::span),
        target,
        lex,
        parse,
        semantic,
    );
    let tree = match validate_inputs(source, lex, parse, semantic) {
        Ok(tree) => tree,
        Err(failure) => {
            output.failure = Some(failure);
            output.status = if matches!(
                failure,
                TypeCheckFailure::LexicalErrors
                    | TypeCheckFailure::SyntaxErrors
                    | TypeCheckFailure::SemanticErrors
            ) {
                TypeCheckStatus::Blocked
            } else {
                TypeCheckStatus::Failed
            };
            return output;
        }
    };
    let initialized = TypeAnalyzer::new(source, tree, semantic, target, output.clone());
    if let Err(failure) = initialized.and_then(|analyzer| analyzer.run_into(&mut output)) {
        output.failure = Some(failure);
        output.status = TypeCheckStatus::Failed;
        return output;
    }
    output.status = if output
        .diagnostics
        .iter()
        .any(|d| d.severity == Severity::Error)
    {
        TypeCheckStatus::Errors
    } else {
        TypeCheckStatus::Complete
    };
    output
}

fn empty_output(
    source_id: SourceId,
    tree_span: Span,
    target_properties: TargetProperties,
    lex: &LexOutput,
    parse: &ParseOutput,
    semantic: &SemanticOutput,
) -> TypeCheckOutput {
    TypeCheckOutput {
        source_id,
        tree_span,
        target_properties,
        status: TypeCheckStatus::Failed,
        symbol_types: Vec::new(),
        expression_types: Vec::new(),
        function_signatures: Vec::new(),
        constant_values: Vec::new(),
        reachability: Vec::new(),
        lexical_diagnostics: lex.diagnostics.clone(),
        syntax_diagnostics: parse.diagnostics.clone(),
        semantic_diagnostics: semantic.diagnostics.clone(),
        diagnostics: Vec::new(),
        details: Vec::new(),
        failure: None,
    }
}

fn validate_inputs<'a>(
    source: &Source,
    lex: &LexOutput,
    parse: &'a ParseOutput,
    semantic: &SemanticOutput,
) -> Result<&'a SyntaxTree, TypeCheckFailure> {
    if source.text().is_err() {
        return Err(TypeCheckFailure::InvalidSource);
    }
    if let Some(failure) = lex.failure {
        let _ = failure;
        return Err(TypeCheckFailure::LexingFailed);
    }
    if !lex.is_complete() || lex.tokens.len() > MAX_TYPE_RECORDS {
        return Err(TypeCheckFailure::InvalidLexOutput);
    }
    if lex
        .diagnostics
        .iter()
        .any(|d| d.severity == Severity::Error)
    {
        return Err(TypeCheckFailure::LexicalErrors);
    }
    let last = lex
        .tokens
        .last()
        .ok_or(TypeCheckFailure::InvalidLexOutput)?;
    if last.kind != TokenKind::Eof
        || last.span.source_id() != source.id()
        || last.span.start() != source.len()
        || last.span.end() != source.len()
    {
        return Err(TypeCheckFailure::InvalidLexOutput);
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
            return Err(TypeCheckFailure::InvalidLexOutput);
        }
        previous_end = token.span.end();
    }
    if parse.failure.is_some() {
        return Err(TypeCheckFailure::ParsingFailed);
    }
    if parse
        .diagnostics
        .iter()
        .any(|d| d.severity == Severity::Error)
    {
        return Err(TypeCheckFailure::SyntaxErrors);
    }
    let tree = parse
        .tree
        .as_ref()
        .ok_or(TypeCheckFailure::MissingSyntaxTree)?;
    if tree.source_id() != source.id()
        || tree.span().source_id() != source.id()
        || tree.span().start() != 0
        || tree.span().end() != source.len()
    {
        return Err(TypeCheckFailure::SourceIdentityMismatch);
    }
    if semantic.source_id != source.id() {
        return Err(TypeCheckFailure::SourceIdentityMismatch);
    }
    if semantic.lexical_diagnostics != lex.diagnostics
        || semantic.syntax_diagnostics != parse.diagnostics
    {
        return Err(TypeCheckFailure::InvalidSemanticOutput);
    }
    if semantic.failure.is_some() {
        return Err(TypeCheckFailure::InvalidSemanticOutput);
    }
    if semantic
        .lexical_diagnostics
        .iter()
        .any(|d| d.severity == Severity::Error)
        || semantic
            .syntax_diagnostics
            .iter()
            .any(|d| d.severity == Severity::Error)
    {
        return Err(TypeCheckFailure::SemanticErrors);
    }
    if semantic
        .diagnostics
        .iter()
        .any(|d| d.severity == Severity::Error)
    {
        return Err(TypeCheckFailure::SemanticErrors);
    }
    let deferred = semantic
        .references
        .iter()
        .filter(|reference| matches!(reference.target, ResolutionTarget::Deferred(_)))
        .count();
    match semantic.status {
        AnalysisStatus::Complete if deferred == 0 => {}
        AnalysisStatus::Incomplete if deferred > 0 && semantic.references.iter().all(|r| !matches!(r.target, ResolutionTarget::Deferred(reason) if reason != DeferredReason::ConstantInitializerCall)) => {}
        AnalysisStatus::Errors => return Err(TypeCheckFailure::SemanticErrors),
        _ => return Err(TypeCheckFailure::OtherDeferredReason),
    }
    let total_records = semantic
        .symbols
        .len()
        .checked_add(semantic.scopes.len())
        .and_then(|count| count.checked_add(semantic.references.len()))
        .and_then(|count| count.checked_add(semantic.loop_targets.len()))
        .and_then(|count| count.checked_add(tree.expression_count()))
        .and_then(|count| count.checked_add(tree.statement_count()))
        .and_then(|count| count.checked_add(tree.block_count()))
        .ok_or(TypeCheckFailure::RecordLimit)?;
    if total_records > MAX_TYPE_RECORDS {
        return Err(TypeCheckFailure::RecordLimit);
    }
    for (index, symbol) in semantic.symbols.iter().enumerate() {
        if symbol.id.index() != index
            || symbol.name_span.source_id() != source.id()
            || symbol.declaration_span.source_id() != source.id()
            || source.slice(symbol.name_span).is_err()
            || source.slice(symbol.declaration_span).is_err()
            || symbol.scope.index() >= semantic.scopes.len()
        {
            return Err(TypeCheckFailure::InvalidSemanticOutput);
        }
    }
    for (index, scope) in semantic.scopes.iter().enumerate() {
        if scope.id.index() != index
            || scope.span.source_id() != source.id()
            || source.slice(scope.span).is_err()
            || scope
                .parent
                .is_some_and(|id| id.index() >= semantic.scopes.len())
            || scope
                .declarations
                .iter()
                .any(|id| id.index() >= semantic.symbols.len())
        {
            return Err(TypeCheckFailure::InvalidSemanticOutput);
        }
    }
    for reference in &semantic.references {
        if reference.name_span.source_id() != source.id()
            || source.slice(reference.name_span).is_err()
        {
            return Err(TypeCheckFailure::InvalidSemanticOutput);
        }
        let valid_site = match reference.site {
            ReferenceSite::ValueExpression(id) | ReferenceSite::DirectCallCallee(id) => {
                tree.expression(id).is_some()
            }
            ReferenceSite::AssignmentTarget(id) => tree.statement(id).is_some(),
        };
        if !valid_site {
            return Err(TypeCheckFailure::InvalidSemanticOutput);
        }
        match reference.target {
            ResolutionTarget::Resolved(id) if id.index() >= semantic.symbols.len() => {
                return Err(TypeCheckFailure::InvalidSemanticOutput);
            }
            ResolutionTarget::Unresolved => return Err(TypeCheckFailure::InvalidSemanticOutput),
            _ => {}
        }
    }
    for target in &semantic.loop_targets {
        if tree.statement(target.transfer).is_none() {
            return Err(TypeCheckFailure::InvalidSemanticOutput);
        }
    }
    validate_semantic_maps(source, tree, semantic)?;
    for item in tree.items() {
        if matches!(item.kind, ItemKind::Error) {
            return Err(TypeCheckFailure::InvalidAst);
        }
    }
    for (_, statement) in tree.statements() {
        if matches!(statement.kind, StatementKind::Error) {
            return Err(TypeCheckFailure::InvalidAst);
        }
    }
    for (_, expression) in tree.expressions() {
        if matches!(expression.kind, ExpressionKind::Error) {
            return Err(TypeCheckFailure::InvalidAst);
        }
    }
    Ok(tree)
}

fn validate_semantic_maps(
    source: &Source,
    tree: &SyntaxTree,
    semantic: &SemanticOutput,
) -> Result<(), TypeCheckFailure> {
    let valid_span = |span: Span| span.source_id() == source.id() && source.slice(span).is_ok();
    let mut constant_expressions = vec![false; tree.expression_count()];
    let mut work = Vec::new();
    for item in tree.items() {
        if !valid_span(item.span)
            || item.span.start() < tree.span().start()
            || item.span.end() > tree.span().end()
        {
            return Err(TypeCheckFailure::InvalidAst);
        }
        match &item.kind {
            ItemKind::Constant(constant) => {
                if !valid_span(constant.span)
                    || !valid_span(constant.name.span)
                    || !valid_span(constant.ty.span)
                    || !contained(item.span, constant.span)
                    || !contained(constant.span, constant.name.span)
                    || !contained(constant.span, constant.ty.span)
                {
                    return Err(TypeCheckFailure::InvalidAst);
                }
                work.try_reserve(1)
                    .map_err(|_| TypeCheckFailure::Allocation)?;
                work.push(constant.initializer);
            }
            ItemKind::Function(function) => {
                if !valid_span(function.span)
                    || !valid_span(function.name.span)
                    || !valid_span(function.result.span)
                    || !contained(item.span, function.span)
                    || !contained(function.span, function.name.span)
                    || !contained(function.span, function.result.span)
                {
                    return Err(TypeCheckFailure::InvalidAst);
                }
                for parameter in &function.parameters {
                    if !valid_span(parameter.span)
                        || !valid_span(parameter.name.span)
                        || !valid_span(parameter.ty.span)
                        || !contained(function.span, parameter.span)
                        || !contained(parameter.span, parameter.name.span)
                        || !contained(parameter.span, parameter.ty.span)
                    {
                        return Err(TypeCheckFailure::InvalidAst);
                    }
                }
            }
            ItemKind::Error => return Err(TypeCheckFailure::InvalidAst),
        }
    }
    let mut constant_steps = 0_usize;
    while let Some(id) = work.pop() {
        constant_steps += 1;
        if constant_steps > MAX_TYPE_WORKLIST {
            return Err(TypeCheckFailure::WorklistLimit);
        }
        let expression = tree.expression(id).ok_or(TypeCheckFailure::InvalidAst)?;
        if !valid_span(expression.span) {
            return Err(TypeCheckFailure::InvalidAst);
        }
        constant_expressions[id.index()] = true;
        match &expression.kind {
            ExpressionKind::Name(name) => {
                if !valid_span(name.span) || !contained(expression.span, name.span) {
                    return Err(TypeCheckFailure::InvalidAst);
                }
            }
            ExpressionKind::Call { callee, arguments } => {
                if !valid_span(callee.span) || !contained(expression.span, callee.span) {
                    return Err(TypeCheckFailure::InvalidAst);
                }
                for child in arguments {
                    work.try_reserve(1)
                        .map_err(|_| TypeCheckFailure::Allocation)?;
                    work.push(*child);
                }
            }
            ExpressionKind::Unary { operand, .. } | ExpressionKind::Group(operand) => {
                work.try_reserve(1)
                    .map_err(|_| TypeCheckFailure::Allocation)?;
                work.push(*operand);
            }
            ExpressionKind::Binary { left, right, .. } => {
                work.try_reserve(2)
                    .map_err(|_| TypeCheckFailure::Allocation)?;
                work.push(*left);
                work.push(*right);
            }
            ExpressionKind::IntegerLiteral
            | ExpressionKind::BooleanLiteral(_)
            | ExpressionKind::UnitLiteral => {}
            ExpressionKind::Error => return Err(TypeCheckFailure::InvalidAst),
        }
    }
    for (symbol_index, symbol) in semantic.symbols.iter().enumerate() {
        if symbol.id.index() != symbol_index {
            return Err(TypeCheckFailure::InvalidSemanticOutput);
        }
        let valid_declaration = match symbol.declaration {
            DeclarationNode::Constant { item_index } => {
                matches!(tree.items().get(item_index).map(|item| &item.kind), Some(ItemKind::Constant(constant)) if symbol.kind == SymbolKind::Constant && symbol.name_span == constant.name.span && symbol.declaration_span == constant.span)
            }
            DeclarationNode::Function { item_index } => {
                matches!(tree.items().get(item_index).map(|item| &item.kind), Some(ItemKind::Function(function)) if symbol.kind == SymbolKind::Function && symbol.name_span == function.name.span && symbol.declaration_span == function.span)
            }
            DeclarationNode::Parameter {
                function_item_index,
                parameter_index,
            } => {
                matches!(tree.items().get(function_item_index).map(|item| &item.kind), Some(ItemKind::Function(function)) if function.parameters.get(parameter_index).is_some_and(|p| symbol.kind == SymbolKind::Parameter && symbol.name_span == p.name.span && symbol.declaration_span == p.span))
            }
            DeclarationNode::LocalBinding { statement } => {
                matches!(tree.statement(statement).map(|statement| &statement.kind), Some(StatementKind::Binding { mutable, name, .. }) if symbol.kind == if *mutable { SymbolKind::MutableBinding } else { SymbolKind::ImmutableBinding } && symbol.name_span == name.span && symbol.declaration_span == tree.statement(statement).map(|s| s.span).unwrap_or(symbol.declaration_span))
            }
        };
        if !valid_declaration {
            return Err(TypeCheckFailure::InvalidSemanticOutput);
        }
    }
    let mut scope_membership = vec![false; semantic.symbols.len()];
    for scope in &semantic.scopes {
        for symbol_id in &scope.declarations {
            let Some(member) = scope_membership.get_mut(symbol_id.index()) else {
                return Err(TypeCheckFailure::InvalidSemanticOutput);
            };
            if *member || semantic.symbols[symbol_id.index()].scope != scope.id {
                return Err(TypeCheckFailure::InvalidSemanticOutput);
            }
            *member = true;
        }
    }
    if scope_membership.iter().any(|member| !member) {
        return Err(TypeCheckFailure::InvalidSemanticOutput);
    }

    let mut value_sites = vec![false; tree.expression_count()];
    let mut call_sites = vec![false; tree.expression_count()];
    let mut assignment_sites = vec![false; tree.statement_count()];
    for reference in &semantic.references {
        let (namespace, already_seen, expected_span) = match reference.site {
            ReferenceSite::ValueExpression(id) => {
                let Some(expression) = tree.expression(id) else {
                    return Err(TypeCheckFailure::InvalidSemanticOutput);
                };
                let ExpressionKind::Name(name) = &expression.kind else {
                    return Err(TypeCheckFailure::InvalidSemanticOutput);
                };
                let Some(seen) = value_sites.get_mut(id.index()) else {
                    return Err(TypeCheckFailure::InvalidSemanticOutput);
                };
                let duplicate = *seen;
                *seen = true;
                (Namespace::Value, duplicate, name.span)
            }
            ReferenceSite::DirectCallCallee(id) => {
                let Some(expression) = tree.expression(id) else {
                    return Err(TypeCheckFailure::InvalidSemanticOutput);
                };
                let ExpressionKind::Call { callee, .. } = &expression.kind else {
                    return Err(TypeCheckFailure::InvalidSemanticOutput);
                };
                let Some(seen) = call_sites.get_mut(id.index()) else {
                    return Err(TypeCheckFailure::InvalidSemanticOutput);
                };
                let duplicate = *seen;
                *seen = true;
                (Namespace::Function, duplicate, callee.span)
            }
            ReferenceSite::AssignmentTarget(id) => {
                let Some(statement) = tree.statement(id) else {
                    return Err(TypeCheckFailure::InvalidSemanticOutput);
                };
                let StatementKind::Assignment { target, .. } = &statement.kind else {
                    return Err(TypeCheckFailure::InvalidSemanticOutput);
                };
                let Some(seen) = assignment_sites.get_mut(id.index()) else {
                    return Err(TypeCheckFailure::InvalidSemanticOutput);
                };
                let duplicate = *seen;
                *seen = true;
                (Namespace::Value, duplicate, target.span)
            }
        };
        if already_seen || reference.namespace != namespace || reference.name_span != expected_span
        {
            return Err(TypeCheckFailure::InvalidSemanticOutput);
        }
        match reference.target {
            ResolutionTarget::Resolved(id) => {
                let symbol = semantic
                    .symbols
                    .get(id.index())
                    .ok_or(TypeCheckFailure::InvalidSemanticOutput)?;
                if symbol.namespace != namespace || !symbol.visible {
                    return Err(TypeCheckFailure::InvalidSemanticOutput);
                }
            }
            ResolutionTarget::Deferred(DeferredReason::ConstantInitializerCall) => {
                let ReferenceSite::DirectCallCallee(id) = reference.site else {
                    return Err(TypeCheckFailure::InvalidSemanticOutput);
                };
                if !constant_expressions
                    .get(id.index())
                    .copied()
                    .unwrap_or(false)
                {
                    return Err(TypeCheckFailure::InvalidSemanticOutput);
                }
            }
            ResolutionTarget::Unresolved => return Err(TypeCheckFailure::InvalidSemanticOutput),
        }
    }
    for (id, expression) in tree.expressions() {
        match expression.kind {
            ExpressionKind::Name(_) if !value_sites[id.index()] => {
                return Err(TypeCheckFailure::InvalidSemanticOutput);
            }
            ExpressionKind::Call { .. } if !call_sites[id.index()] => {
                return Err(TypeCheckFailure::InvalidSemanticOutput);
            }
            _ => {}
        }
    }
    for (id, statement) in tree.statements() {
        if matches!(statement.kind, StatementKind::Assignment { .. })
            && !assignment_sites[id.index()]
        {
            return Err(TypeCheckFailure::InvalidSemanticOutput);
        }
    }
    let function_items: Vec<_> = tree
        .items()
        .iter()
        .enumerate()
        .filter_map(|(index, item)| matches!(item.kind, ItemKind::Function(_)).then_some(index))
        .collect();
    if semantic.functions.len() != function_items.len() {
        return Err(TypeCheckFailure::InvalidSemanticOutput);
    }
    for function in &semantic.functions {
        let Some(ItemKind::Function(declaration)) =
            tree.items().get(function.item_index).map(|item| &item.kind)
        else {
            return Err(TypeCheckFailure::InvalidSemanticOutput);
        };
        let symbol = semantic
            .symbols
            .iter()
            .find(|symbol| {
                symbol.declaration
                    == DeclarationNode::Function {
                        item_index: function.item_index,
                    }
            })
            .ok_or(TypeCheckFailure::InvalidSemanticOutput)?;
        if !function_items.contains(&function.item_index)
            || function.body != declaration.body
            || function.symbol != symbol.id
        {
            return Err(TypeCheckFailure::InvalidSemanticOutput);
        }
    }
    let mut expected_loops = vec![None; tree.statement_count()];
    let mut block_work = Vec::new();
    for function_index in function_items {
        let Some(ItemKind::Function(function)) =
            tree.items().get(function_index).map(|item| &item.kind)
        else {
            return Err(TypeCheckFailure::InvalidAst);
        };
        block_work
            .try_reserve(1)
            .map_err(|_| TypeCheckFailure::Allocation)?;
        block_work.push((function.body, None));
    }
    while let Some((block_id, loop_id)) = block_work.pop() {
        let block = tree.block(block_id).ok_or(TypeCheckFailure::InvalidAst)?;
        for statement_id in &block.statements {
            let statement = tree
                .statement(*statement_id)
                .ok_or(TypeCheckFailure::InvalidAst)?;
            match &statement.kind {
                StatementKind::Break | StatementKind::Continue => {
                    expected_loops[statement_id.index()] = loop_id
                }
                StatementKind::If {
                    then_block,
                    else_block,
                    ..
                } => {
                    block_work
                        .try_reserve(1 + usize::from(else_block.is_some()))
                        .map_err(|_| TypeCheckFailure::Allocation)?;
                    if let Some(other) = else_block {
                        block_work.push((*other, loop_id));
                    }
                    block_work.push((*then_block, loop_id));
                }
                StatementKind::While { body, .. } => {
                    block_work
                        .try_reserve(1)
                        .map_err(|_| TypeCheckFailure::Allocation)?;
                    block_work.push((*body, Some(*statement_id)));
                }
                StatementKind::Block(nested) => {
                    block_work
                        .try_reserve(1)
                        .map_err(|_| TypeCheckFailure::Allocation)?;
                    block_work.push((*nested, loop_id));
                }
                _ => {}
            }
            if block_work.len() > MAX_TYPE_WORKLIST {
                return Err(TypeCheckFailure::WorklistLimit);
            }
        }
    }
    let mut transfer_seen = vec![false; tree.statement_count()];
    for target in &semantic.loop_targets {
        let statement = tree
            .statement(target.transfer)
            .ok_or(TypeCheckFailure::InvalidSemanticOutput)?;
        if !matches!(
            statement.kind,
            StatementKind::Break | StatementKind::Continue
        ) || transfer_seen[target.transfer.index()]
        {
            return Err(TypeCheckFailure::InvalidSemanticOutput);
        }
        transfer_seen[target.transfer.index()] = true;
        match target.kind {
            LoopTargetKind::While(expected)
                if tree.statement(expected).is_some_and(|statement| {
                    matches!(statement.kind, StatementKind::While { .. })
                }) && expected_loops[target.transfer.index()] == Some(expected) => {}
            _ => return Err(TypeCheckFailure::InvalidSemanticOutput),
        }
    }
    for (id, statement) in tree.statements() {
        if matches!(
            statement.kind,
            StatementKind::Break | StatementKind::Continue
        ) && !transfer_seen[id.index()]
        {
            return Err(TypeCheckFailure::InvalidSemanticOutput);
        }
    }
    Ok(())
}

fn contained(parent: Span, child: Span) -> bool {
    parent.source_id() == child.source_id()
        && parent.start() <= child.start()
        && parent.end() >= child.end()
}

#[derive(Clone, Copy)]
enum ExprTask {
    Visit(ExprId, Option<TypeId>),
    Finish(ExprId, Option<TypeId>),
    InferOtherOperand(BinaryOperator, ExprId, ExprId, bool),
}

#[derive(Clone, Copy)]
enum FlowTask {
    Visit(BlockId),
    Finish(BlockId),
}

struct TypeAnalyzer<'a> {
    source: &'a Source,
    tree: &'a SyntaxTree,
    semantic: &'a SemanticOutput,
    target: TargetProperties,
    value_refs: HashMap<ExprId, SymbolId>,
    call_refs: HashMap<ExprId, ResolutionTarget>,
    assignment_refs: HashMap<saenvar_ast::StmtId, SymbolId>,
    signatures_by_symbol: Vec<Option<usize>>,
    flow_cache: Vec<Option<ReturnFlow>>,
    output: TypeCheckOutput,
}

impl<'a> TypeAnalyzer<'a> {
    fn new(
        source: &'a Source,
        tree: &'a SyntaxTree,
        semantic: &'a SemanticOutput,
        target: TargetProperties,
        mut output: TypeCheckOutput,
    ) -> Result<Self, TypeCheckFailure> {
        output
            .symbol_types
            .try_reserve_exact(semantic.symbols.len())
            .map_err(|_| TypeCheckFailure::Allocation)?;
        output.symbol_types.resize(semantic.symbols.len(), None);
        output
            .expression_types
            .try_reserve_exact(tree.expression_count())
            .map_err(|_| TypeCheckFailure::Allocation)?;
        output
            .expression_types
            .resize(tree.expression_count(), ExpressionType::Undetermined);
        output
            .constant_values
            .try_reserve_exact(semantic.symbols.len())
            .map_err(|_| TypeCheckFailure::Allocation)?;
        output.constant_values.resize(semantic.symbols.len(), None);
        output
            .reachability
            .try_reserve_exact(tree.statement_count())
            .map_err(|_| TypeCheckFailure::Allocation)?;
        output
            .reachability
            .resize(tree.statement_count(), ReachabilityState::Reachable);
        let mut value_refs = HashMap::new();
        let mut call_refs = HashMap::new();
        let mut assignment_refs = HashMap::new();
        value_refs
            .try_reserve(semantic.references.len())
            .map_err(|_| TypeCheckFailure::Allocation)?;
        call_refs
            .try_reserve(semantic.references.len())
            .map_err(|_| TypeCheckFailure::Allocation)?;
        assignment_refs
            .try_reserve(semantic.references.len())
            .map_err(|_| TypeCheckFailure::Allocation)?;
        for reference in &semantic.references {
            match (reference.site, reference.target) {
                (ReferenceSite::ValueExpression(id), ResolutionTarget::Resolved(symbol)) => {
                    value_refs.insert(id, symbol);
                }
                (ReferenceSite::DirectCallCallee(id), target) => {
                    call_refs.insert(id, target);
                }
                (ReferenceSite::AssignmentTarget(id), ResolutionTarget::Resolved(symbol)) => {
                    assignment_refs.insert(id, symbol);
                }
                _ => {}
            }
        }
        let mut signatures_by_symbol = Vec::new();
        signatures_by_symbol
            .try_reserve_exact(semantic.symbols.len())
            .map_err(|_| TypeCheckFailure::Allocation)?;
        signatures_by_symbol.resize(semantic.symbols.len(), None);
        let mut flow_cache = Vec::new();
        flow_cache
            .try_reserve_exact(tree.block_count())
            .map_err(|_| TypeCheckFailure::Allocation)?;
        flow_cache.resize(tree.block_count(), None);
        Ok(Self {
            source,
            tree,
            semantic,
            target,
            value_refs,
            call_refs,
            assignment_refs,
            signatures_by_symbol,
            flow_cache,
            output,
        })
    }

    fn run_into(mut self, output: &mut TypeCheckOutput) -> Result<(), TypeCheckFailure> {
        self.initialize_declarations()?;
        self.report_target_widths()?;
        self.check_constants()?;
        self.check_functions()?;
        self.evaluate_constants()?;
        *output = self.output;
        Ok(())
    }

    fn initialize_declarations(&mut self) -> Result<(), TypeCheckFailure> {
        for (index, symbol) in self.semantic.symbols.iter().enumerate() {
            let ty = match symbol.declaration {
                DeclarationNode::Constant { item_index } => {
                    match self.tree.items().get(item_index).map(|i| &i.kind) {
                        Some(ItemKind::Constant(c)) => Some(TypeId::from_primitive(c.ty.primitive)),
                        _ => return Err(TypeCheckFailure::InvalidSemanticOutput),
                    }
                }
                DeclarationNode::Parameter {
                    function_item_index,
                    parameter_index,
                } => match self.tree.items().get(function_item_index).map(|i| &i.kind) {
                    Some(ItemKind::Function(f)) => f
                        .parameters
                        .get(parameter_index)
                        .map(|p| TypeId::from_primitive(p.ty.primitive)),
                    _ => return Err(TypeCheckFailure::InvalidSemanticOutput),
                },
                DeclarationNode::LocalBinding { .. } | DeclarationNode::Function { .. } => None,
            };
            if matches!(symbol.declaration, DeclarationNode::Parameter { .. }) && ty.is_none() {
                return Err(TypeCheckFailure::InvalidSemanticOutput);
            }
            self.output.symbol_types[index] = ty;
        }
        for (item_index, item) in self.tree.items().iter().enumerate() {
            if let ItemKind::Function(function) = &item.kind {
                let symbol = self
                    .semantic
                    .symbols
                    .iter()
                    .find(|s| s.declaration == DeclarationNode::Function { item_index })
                    .ok_or(TypeCheckFailure::InvalidSemanticOutput)?
                    .id;
                let mut parameters = Vec::new();
                parameters
                    .try_reserve_exact(function.parameters.len())
                    .map_err(|_| TypeCheckFailure::Allocation)?;
                parameters.extend(
                    function
                        .parameters
                        .iter()
                        .map(|parameter| TypeId::from_primitive(parameter.ty.primitive)),
                );
                let signature = FunctionSignature {
                    symbol,
                    item_index,
                    parameters,
                    result: TypeId::from_primitive(function.result.primitive),
                };
                let signature_index = self.output.function_signatures.len();
                self.output
                    .function_signatures
                    .try_reserve(1)
                    .map_err(|_| TypeCheckFailure::Allocation)?;
                self.output.function_signatures.push(signature);
                self.signatures_by_symbol[symbol.index()] = Some(signature_index);
            }
        }
        Ok(())
    }

    fn report_target_widths(&mut self) -> Result<(), TypeCheckFailure> {
        if self.target.pointer_width().is_some() {
            return Ok(());
        }
        for item in self.tree.items() {
            match &item.kind {
                ItemKind::Constant(constant)
                    if matches!(
                        TypeId::from_primitive(constant.ty.primitive),
                        TypeId::ISIZE | TypeId::USIZE
                    ) =>
                {
                    self.emit(
                        DiagnosticCode::MissingTargetWidth,
                        "target width is required for this primitive type",
                        constant.ty.span,
                        "SR-TYPE-001",
                        None,
                    )?
                }
                ItemKind::Function(function) => {
                    if matches!(
                        TypeId::from_primitive(function.result.primitive),
                        TypeId::ISIZE | TypeId::USIZE
                    ) {
                        self.emit(
                            DiagnosticCode::MissingTargetWidth,
                            "target width is required for this primitive type",
                            function.result.span,
                            "SR-TYPE-001",
                            None,
                        )?;
                    }
                    for parameter in &function.parameters {
                        if matches!(
                            TypeId::from_primitive(parameter.ty.primitive),
                            TypeId::ISIZE | TypeId::USIZE
                        ) {
                            self.emit(
                                DiagnosticCode::MissingTargetWidth,
                                "target width is required for this primitive type",
                                parameter.ty.span,
                                "SR-TYPE-001",
                                None,
                            )?;
                        }
                    }
                }
                _ => {}
            }
        }
        for (_, statement) in self.tree.statements() {
            if let StatementKind::Binding {
                annotation: Some(ty),
                ..
            } = &statement.kind
                && matches!(
                    TypeId::from_primitive(ty.primitive),
                    TypeId::ISIZE | TypeId::USIZE
                )
            {
                self.emit(
                    DiagnosticCode::MissingTargetWidth,
                    "target width is required for this primitive type",
                    ty.span,
                    "SR-TYPE-001",
                    None,
                )?;
            }
        }
        Ok(())
    }

    fn check_constants(&mut self) -> Result<(), TypeCheckFailure> {
        for item in self.tree.items() {
            if let ItemKind::Constant(constant) = &item.kind {
                let expected = TypeId::from_primitive(constant.ty.primitive);
                let actual = self.check_expression(constant.initializer, Some(expected))?;
                self.expect(
                    actual,
                    expected,
                    self.tree
                        .expression(constant.initializer)
                        .ok_or(TypeCheckFailure::InvalidAst)?
                        .span,
                    DiagnosticCode::TypeMismatch,
                    "SR-TYPE-003",
                    None,
                )?;
            }
        }
        Ok(())
    }

    fn check_functions(&mut self) -> Result<(), TypeCheckFailure> {
        let signature_count = self.output.function_signatures.len();
        for signature_index in 0..signature_count {
            let (item_index, function_result) = {
                let signature = self
                    .output
                    .function_signatures
                    .get(signature_index)
                    .ok_or(TypeCheckFailure::InvalidSemanticOutput)?;
                (signature.item_index, signature.result)
            };
            let item = self
                .tree
                .items()
                .get(item_index)
                .ok_or(TypeCheckFailure::InvalidSemanticOutput)?;
            let ItemKind::Function(function) = &item.kind else {
                return Err(TypeCheckFailure::InvalidSemanticOutput);
            };
            let mut statements = Vec::new();
            self.collect_statements(function.body, &mut statements)?;
            statements.sort_by_key(|id| {
                self.tree
                    .statement(*id)
                    .map_or(usize::MAX, |statement| statement.span.start())
            });
            for statement_id in statements.iter().copied() {
                let statement = self
                    .tree
                    .statement(statement_id)
                    .ok_or(TypeCheckFailure::InvalidAst)?;
                match &statement.kind {
                    StatementKind::Binding {
                        mutable: _,
                        annotation,
                        initializer,
                        ..
                    } => {
                        let expected = annotation.map(|ty| TypeId::from_primitive(ty.primitive));
                        let actual = self.check_expression(*initializer, expected)?;
                        if let Some(expected) = expected {
                            self.expect(
                                actual,
                                expected,
                                self.tree
                                    .expression(*initializer)
                                    .ok_or(TypeCheckFailure::InvalidAst)?
                                    .span,
                                DiagnosticCode::TypeMismatch,
                                "SR-TYPE-003",
                                None,
                            )?;
                        }
                        let symbol = self
                            .semantic
                            .symbols
                            .iter()
                            .find(|symbol| {
                                symbol.declaration
                                    == DeclarationNode::LocalBinding {
                                        statement: statement_id,
                                    }
                            })
                            .ok_or(TypeCheckFailure::InvalidSemanticOutput)?
                            .id;
                        if !self.semantic.symbols[symbol.index()].visible {
                            continue;
                        }
                        let inferred = match (expected, known(actual)) {
                            (Some(expected), Some(observed)) if expected == observed => {
                                Some(expected)
                            }
                            (Some(_), _) => None,
                            (None, inferred) => inferred,
                        };
                        self.output.symbol_types[symbol.index()] = inferred;
                    }
                    StatementKind::Assignment { value, .. } => {
                        let symbol = *self
                            .assignment_refs
                            .get(&statement_id)
                            .ok_or(TypeCheckFailure::InvalidSemanticOutput)?;
                        let record = self
                            .semantic
                            .symbols
                            .get(symbol.index())
                            .ok_or(TypeCheckFailure::InvalidSemanticOutput)?;
                        let Some(expected) = self.output.symbol_types[symbol.index()] else {
                            return Err(TypeCheckFailure::InvalidSemanticOutput);
                        };
                        if record.kind != SymbolKind::MutableBinding {
                            self.emit(
                                DiagnosticCode::ImmutableAssignment,
                                "assignment target is not a mutable local binding",
                                record.name_span,
                                "SR-TYPE-005",
                                Some(DiagnosticType::TypeMismatch {
                                    expected,
                                    observed: expected,
                                    related: Some(record.declaration_span),
                                }),
                            )?;
                        }
                        let actual = self.check_expression(*value, Some(expected))?;
                        self.expect(
                            actual,
                            expected,
                            self.tree
                                .expression(*value)
                                .ok_or(TypeCheckFailure::InvalidAst)?
                                .span,
                            DiagnosticCode::AssignmentTypeMismatch,
                            "SR-TYPE-005",
                            Some(record.declaration_span),
                        )?;
                    }
                    StatementKind::Call(expression) => {
                        self.check_expression(*expression, None)?;
                    }
                    StatementKind::Return(expression) => {
                        if let Some(expression) = expression {
                            let actual =
                                self.check_expression(*expression, Some(function_result))?;
                            self.expect(
                                actual,
                                function_result,
                                self.tree
                                    .expression(*expression)
                                    .ok_or(TypeCheckFailure::InvalidAst)?
                                    .span,
                                DiagnosticCode::ReturnTypeMismatch,
                                "SR-TYPE-007",
                                None,
                            )?;
                        } else if function_result != TypeId::UNIT {
                            self.emit(
                                DiagnosticCode::ReturnTypeMismatch,
                                "return without a value requires unit result",
                                statement.span,
                                "SR-TYPE-007",
                                Some(DiagnosticType::TypeMismatch {
                                    expected: function_result,
                                    observed: TypeId::UNIT,
                                    related: None,
                                }),
                            )?;
                        }
                    }
                    StatementKind::If { condition, .. }
                    | StatementKind::While { condition, .. } => {
                        let actual = self.check_expression(*condition, Some(TypeId::BOOL))?;
                        self.expect(
                            actual,
                            TypeId::BOOL,
                            self.tree
                                .expression(*condition)
                                .ok_or(TypeCheckFailure::InvalidAst)?
                                .span,
                            DiagnosticCode::ConditionTypeMismatch,
                            "SR-TYPE-004",
                            None,
                        )?;
                    }
                    StatementKind::Break | StatementKind::Continue | StatementKind::Block(_) => {}
                    StatementKind::Error => return Err(TypeCheckFailure::InvalidAst),
                }
            }
            let body_flow = self.flow_summary(function.body)?;
            self.compute_reachability(function.body)?;
            if function_result != TypeId::UNIT && !body_flow.always_returns {
                let body_span = self
                    .tree
                    .block(function.body)
                    .ok_or(TypeCheckFailure::InvalidAst)?
                    .span;
                self.emit(
                    DiagnosticCode::MissingReturn,
                    "non-unit function can reach its end without returning a value",
                    body_span,
                    "SR-TYPE-007",
                    Some(DiagnosticType::MissingReturn {
                        expected: function_result,
                    }),
                )?;
            }
        }
        Ok(())
    }

    fn collect_statements(
        &self,
        root: BlockId,
        statements: &mut Vec<saenvar_ast::StmtId>,
    ) -> Result<(), TypeCheckFailure> {
        let mut blocks = Vec::new();
        blocks
            .try_reserve(1)
            .map_err(|_| TypeCheckFailure::Allocation)?;
        blocks.push(root);
        while let Some(block_id) = blocks.pop() {
            let block = self
                .tree
                .block(block_id)
                .ok_or(TypeCheckFailure::InvalidAst)?;
            for id in &block.statements {
                statements
                    .try_reserve(1)
                    .map_err(|_| TypeCheckFailure::Allocation)?;
                statements.push(*id);
                match &self
                    .tree
                    .statement(*id)
                    .ok_or(TypeCheckFailure::InvalidAst)?
                    .kind
                {
                    StatementKind::If {
                        then_block,
                        else_block,
                        ..
                    } => {
                        blocks
                            .try_reserve(2)
                            .map_err(|_| TypeCheckFailure::Allocation)?;
                        blocks.push(*then_block);
                        if let Some(other) = else_block {
                            blocks.push(*other);
                        }
                    }
                    StatementKind::While { body, .. } | StatementKind::Block(body) => {
                        blocks
                            .try_reserve(1)
                            .map_err(|_| TypeCheckFailure::Allocation)?;
                        blocks.push(*body);
                    }
                    _ => {}
                }
                if blocks.len() > MAX_TYPE_WORKLIST || statements.len() > MAX_TYPE_RECORDS {
                    return Err(TypeCheckFailure::WorklistLimit);
                }
            }
        }
        Ok(())
    }

    fn check_expression(
        &mut self,
        root: ExprId,
        expected: Option<TypeId>,
    ) -> Result<ExpressionType, TypeCheckFailure> {
        let mut work = Vec::new();
        work.try_reserve(1)
            .map_err(|_| TypeCheckFailure::Allocation)?;
        work.push(ExprTask::Visit(root, expected));
        let mut steps = 0_usize;
        while let Some(task) = work.pop() {
            steps = steps
                .checked_add(1)
                .ok_or(TypeCheckFailure::WorklistLimit)?;
            if steps > MAX_TYPE_WORKLIST {
                return Err(TypeCheckFailure::WorklistLimit);
            }
            match task {
                ExprTask::Visit(id, context) => {
                    let expression = self
                        .tree
                        .expression(id)
                        .ok_or(TypeCheckFailure::InvalidAst)?;
                    if let ExpressionKind::Unary {
                        operator: UnaryOperator::Negate,
                        operand,
                    } = expression.kind
                        && let Some(literal) = self.grouped_literal(operand)?
                    {
                        self.type_negative_literal(id, operand, literal, context)?;
                        continue;
                    }
                    work.try_reserve(1)
                        .map_err(|_| TypeCheckFailure::Allocation)?;
                    work.push(ExprTask::Finish(id, context));
                    match &expression.kind {
                        ExpressionKind::Group(child) => {
                            self.push_expr_task(&mut work, *child, context)?
                        }
                        ExpressionKind::Unary { operator, operand } => {
                            let child_context = if *operator == UnaryOperator::Not {
                                Some(TypeId::BOOL)
                            } else {
                                context.filter(|ty| is_integer(*ty))
                            };
                            self.push_expr_task(&mut work, *operand, child_context)?;
                        }
                        ExpressionKind::Binary {
                            operator,
                            left,
                            right,
                        } => {
                            let child_context =
                                self.binary_context(*operator, *left, *right, context);
                            let left_is_literal = self.grouped_literal(*left)?.is_some();
                            let right_is_literal = self.grouped_literal(*right)?.is_some();
                            if child_context.is_none() && left_is_literal != right_is_literal {
                                let first_is_left = !left_is_literal;
                                let first = if first_is_left { *left } else { *right };
                                work.try_reserve(2)
                                    .map_err(|_| TypeCheckFailure::Allocation)?;
                                work.push(ExprTask::InferOtherOperand(
                                    *operator,
                                    *left,
                                    *right,
                                    first_is_left,
                                ));
                                work.push(ExprTask::Visit(first, None));
                            } else {
                                self.push_expr_task(&mut work, *right, child_context)?;
                                self.push_expr_task(&mut work, *left, child_context)?;
                            }
                        }
                        ExpressionKind::Call { arguments, .. } => {
                            let signature = self.call_signature(id);
                            for (index, argument) in arguments.iter().enumerate().rev() {
                                let context =
                                    signature.and_then(|sig| sig.parameters.get(index).copied());
                                self.push_expr_task(&mut work, *argument, context)?;
                            }
                        }
                        ExpressionKind::IntegerLiteral
                        | ExpressionKind::BooleanLiteral(_)
                        | ExpressionKind::UnitLiteral
                        | ExpressionKind::Name(_)
                        | ExpressionKind::Error => {}
                    }
                }
                ExprTask::Finish(id, context) => self.finish_expression(id, context)?,
                ExprTask::InferOtherOperand(operator, left, right, first_is_left) => {
                    let first = if first_is_left { left } else { right };
                    let other = if first_is_left { right } else { left };
                    let inferred = known(self.expr_type(first)?).filter(|ty| match operator {
                        BinaryOperator::Add
                        | BinaryOperator::Subtract
                        | BinaryOperator::Multiply
                        | BinaryOperator::Divide
                        | BinaryOperator::Remainder
                        | BinaryOperator::Less
                        | BinaryOperator::LessEqual
                        | BinaryOperator::Greater
                        | BinaryOperator::GreaterEqual => is_integer(*ty),
                        BinaryOperator::Equal | BinaryOperator::NotEqual => true,
                        BinaryOperator::And | BinaryOperator::Or => *ty == TypeId::BOOL,
                    });
                    self.push_expr_task(&mut work, other, inferred)?;
                }
            }
        }
        self.output
            .expression_types
            .get(root.index())
            .copied()
            .ok_or(TypeCheckFailure::InvalidAst)
    }

    fn push_expr_task(
        &self,
        work: &mut Vec<ExprTask>,
        id: ExprId,
        context: Option<TypeId>,
    ) -> Result<(), TypeCheckFailure> {
        if work.len() >= MAX_TYPE_WORKLIST {
            return Err(TypeCheckFailure::WorklistLimit);
        }
        work.try_reserve(1)
            .map_err(|_| TypeCheckFailure::Allocation)?;
        work.push(ExprTask::Visit(id, context));
        Ok(())
    }

    fn binary_context(
        &self,
        op: BinaryOperator,
        left: ExprId,
        right: ExprId,
        expected: Option<TypeId>,
    ) -> Option<TypeId> {
        if matches!(op, BinaryOperator::And | BinaryOperator::Or) {
            return Some(TypeId::BOOL);
        }
        if matches!(
            op,
            BinaryOperator::Add
                | BinaryOperator::Subtract
                | BinaryOperator::Multiply
                | BinaryOperator::Divide
                | BinaryOperator::Remainder
        ) {
            if expected.is_some_and(is_integer) {
                return expected;
            }
            return self
                .shallow_type(left)
                .filter(|ty| is_integer(*ty))
                .or_else(|| self.shallow_type(right).filter(|ty| is_integer(*ty)));
        }
        self.shallow_type(left).or_else(|| self.shallow_type(right))
    }

    fn shallow_type(&self, id: ExprId) -> Option<TypeId> {
        let expression = self.tree.expression(id)?;
        match &expression.kind {
            ExpressionKind::BooleanLiteral(_) => Some(TypeId::BOOL),
            ExpressionKind::UnitLiteral => Some(TypeId::UNIT),
            ExpressionKind::Name(_) => self.value_refs.get(&id).and_then(|symbol| {
                self.output
                    .symbol_types
                    .get(symbol.index())
                    .copied()
                    .flatten()
            }),
            ExpressionKind::Call { .. } => self.call_signature(id).map(|s| s.result),
            ExpressionKind::Group(inner) => self.shallow_type(*inner),
            ExpressionKind::Unary {
                operator: UnaryOperator::Not,
                ..
            } => Some(TypeId::BOOL),
            ExpressionKind::Unary {
                operator: UnaryOperator::Negate,
                operand,
            } => self.shallow_type(*operand).filter(|ty| is_integer(*ty)),
            _ => None,
        }
    }

    fn finish_expression(
        &mut self,
        id: ExprId,
        expected: Option<TypeId>,
    ) -> Result<(), TypeCheckFailure> {
        let expression = self
            .tree
            .expression(id)
            .ok_or(TypeCheckFailure::InvalidAst)?;
        let result = match &expression.kind {
            ExpressionKind::IntegerLiteral => self.type_integer_literal(id, expected)?,
            ExpressionKind::BooleanLiteral(_) => Some(TypeId::BOOL),
            ExpressionKind::UnitLiteral => Some(TypeId::UNIT),
            ExpressionKind::Name(_) => self.value_refs.get(&id).and_then(|symbol| {
                self.output
                    .symbol_types
                    .get(symbol.index())
                    .copied()
                    .flatten()
            }),
            ExpressionKind::Group(child) => known(self.expr_type(*child)?),
            ExpressionKind::Call { arguments, .. } => {
                if let Some(signature) = self.call_signature(id).cloned() {
                    let call_span = expression.span;
                    if arguments.len() != signature.parameters.len() {
                        self.emit(
                            DiagnosticCode::InvalidCall,
                            "function call argument count does not match its signature",
                            call_span,
                            "SR-TYPE-006",
                            Some(DiagnosticType::WrongArgumentCount {
                                expected: signature.parameters.len(),
                                observed: arguments.len(),
                            }),
                        )?;
                    }
                    for (index, argument) in arguments
                        .iter()
                        .enumerate()
                        .take(signature.parameters.len())
                    {
                        let actual = self.expr_type(*argument)?;
                        self.expect(
                            actual,
                            signature.parameters[index],
                            self.tree
                                .expression(*argument)
                                .ok_or(TypeCheckFailure::InvalidAst)?
                                .span,
                            DiagnosticCode::ArgumentTypeMismatch,
                            "SR-TYPE-006",
                            None,
                        )?;
                    }
                    Some(signature.result)
                } else {
                    self.emit(
                        DiagnosticCode::InvalidConstantExpression,
                        "function calls are not eligible in constant expressions",
                        expression.span,
                        "SR-TYPE-008",
                        Some(DiagnosticType::NonConstantExpression),
                    )?;
                    None
                }
            }
            ExpressionKind::Unary { operator, operand } => {
                let operand_type = known(self.expr_type(*operand)?);
                match (*operator, operand_type) {
                    (UnaryOperator::Not, Some(TypeId::BOOL)) => Some(TypeId::BOOL),
                    (UnaryOperator::Negate, Some(ty))
                        if is_integer(ty)
                            && integer_domain(ty, self.target)
                                .is_ok_and(|domain| domain.is_signed()) =>
                    {
                        Some(ty)
                    }
                    (UnaryOperator::Not, Some(observed)) => {
                        self.emit(
                            DiagnosticCode::InvalidOperands,
                            "logical negation requires bool",
                            expression.span,
                            "SR-TYPE-004",
                            Some(DiagnosticType::IncompatibleOperands {
                                left: observed,
                                right: TypeId::BOOL,
                            }),
                        )?;
                        None
                    }
                    (UnaryOperator::Negate, Some(observed)) => {
                        self.emit(
                            DiagnosticCode::InvalidOperands,
                            "unary minus requires a signed integer",
                            expression.span,
                            "SR-TYPE-004",
                            Some(DiagnosticType::IncompatibleOperands {
                                left: observed,
                                right: observed,
                            }),
                        )?;
                        None
                    }
                    (_, None) => None,
                }
            }
            ExpressionKind::Binary {
                operator,
                left,
                right,
            } => self.type_binary(*operator, *left, *right, expression.span)?,
            ExpressionKind::Error => return Err(TypeCheckFailure::InvalidAst),
        };
        let record = if let Some(ty) = result {
            ExpressionType::Known(ty)
        } else {
            ExpressionType::Invalid
        };
        self.set_expr_type(id, record)
    }

    fn type_integer_literal(
        &mut self,
        id: ExprId,
        expected: Option<TypeId>,
    ) -> Result<Option<TypeId>, TypeCheckFailure> {
        let expression = self
            .tree
            .expression(id)
            .ok_or(TypeCheckFailure::InvalidAst)?;
        let spelling = self
            .source
            .slice(expression.span)
            .map_err(|_| TypeCheckFailure::InvalidAst)?;
        let Some(magnitude) = magnitude_value(crate::literals::decimal_magnitude(spelling)) else {
            self.emit(
                DiagnosticCode::IntegerOutOfRange,
                "integer literal exceeds supported Core 0.1 domains",
                expression.span,
                "SR-TYPE-002",
                Some(DiagnosticType::IntegerOutOfRange {
                    expected: expected.unwrap_or(TypeId::I32),
                }),
            )?;
            return Ok(None);
        };
        let ty = expected.filter(|ty| is_integer(*ty)).unwrap_or(TypeId::I32);
        match contextual_integer(magnitude, false, ty, self.target) {
            Ok(_) => Ok(Some(ty)),
            Err(LiteralFitError::MissingPointerWidth) => {
                self.emit(
                    DiagnosticCode::MissingTargetWidth,
                    "target width is required for this integer type",
                    expression.span,
                    "SR-TYPE-001",
                    None,
                )?;
                Ok(None)
            }
            Err(LiteralFitError::OutOfRange | LiteralFitError::TooLarge) => {
                self.emit(
                    DiagnosticCode::IntegerOutOfRange,
                    "integer literal is outside the selected type domain",
                    expression.span,
                    "SR-TYPE-002",
                    Some(DiagnosticType::IntegerOutOfRange { expected: ty }),
                )?;
                Ok(None)
            }
            Err(_) => Ok(None),
        }
    }

    fn type_negative_literal(
        &mut self,
        unary: ExprId,
        operand: ExprId,
        literal: ExprId,
        expected: Option<TypeId>,
    ) -> Result<(), TypeCheckFailure> {
        let expression = self
            .tree
            .expression(literal)
            .ok_or(TypeCheckFailure::InvalidAst)?;
        let spelling = self
            .source
            .slice(expression.span)
            .map_err(|_| TypeCheckFailure::InvalidAst)?;
        let Some(magnitude) = magnitude_value(crate::literals::decimal_magnitude(spelling)) else {
            self.emit(
                DiagnosticCode::IntegerOutOfRange,
                "negative integer literal exceeds supported Core 0.1 domains",
                expression.span,
                "SR-TYPE-002",
                Some(DiagnosticType::IntegerOutOfRange {
                    expected: expected.unwrap_or(TypeId::I32),
                }),
            )?;
            self.assign_group_type(operand, None)?;
            self.set_expr_type(unary, ExpressionType::Invalid)?;
            return Ok(());
        };
        let ty = expected.filter(|ty| is_integer(*ty)).unwrap_or(TypeId::I32);
        match contextual_integer(magnitude, true, ty, self.target) {
            Ok(_) => {
                self.assign_group_type(operand, Some(ty))?;
                self.set_expr_type(unary, ExpressionType::Known(ty))?;
            }
            Err(LiteralFitError::UnsignedNegation | LiteralFitError::NonIntegerContext) => {
                self.emit(
                    DiagnosticCode::InvalidOperands,
                    "unary minus requires a signed integer type",
                    self.tree
                        .expression(unary)
                        .ok_or(TypeCheckFailure::InvalidAst)?
                        .span,
                    "SR-TYPE-004",
                    None,
                )?;
                self.assign_group_type(operand, Some(ty))?;
                self.set_expr_type(unary, ExpressionType::Invalid)?;
            }
            Err(LiteralFitError::MissingPointerWidth) => {
                self.emit(
                    DiagnosticCode::MissingTargetWidth,
                    "target width is required for this integer type",
                    expression.span,
                    "SR-TYPE-001",
                    None,
                )?;
                self.assign_group_type(operand, Some(ty))?;
                self.set_expr_type(unary, ExpressionType::Invalid)?;
            }
            Err(_) => {
                self.emit(
                    DiagnosticCode::IntegerOutOfRange,
                    "negative integer literal is outside the selected type domain",
                    expression.span,
                    "SR-TYPE-002",
                    Some(DiagnosticType::IntegerOutOfRange { expected: ty }),
                )?;
                self.assign_group_type(operand, Some(ty))?;
                self.set_expr_type(unary, ExpressionType::Invalid)?;
            }
        }
        Ok(())
    }

    fn grouped_literal(&self, mut id: ExprId) -> Result<Option<ExprId>, TypeCheckFailure> {
        loop {
            match &self
                .tree
                .expression(id)
                .ok_or(TypeCheckFailure::InvalidAst)?
                .kind
            {
                ExpressionKind::Group(child) => id = *child,
                ExpressionKind::IntegerLiteral => return Ok(Some(id)),
                _ => return Ok(None),
            }
        }
    }

    fn assign_group_type(
        &mut self,
        mut id: ExprId,
        ty: Option<TypeId>,
    ) -> Result<(), TypeCheckFailure> {
        loop {
            let node = self
                .tree
                .expression(id)
                .ok_or(TypeCheckFailure::InvalidAst)?;
            if let ExpressionKind::Group(child) = node.kind {
                self.set_expr_type(
                    id,
                    ty.map_or(ExpressionType::Invalid, ExpressionType::Known),
                )?;
                id = child;
            } else {
                self.set_expr_type(
                    id,
                    ty.map_or(ExpressionType::Invalid, ExpressionType::Known),
                )?;
                return Ok(());
            }
        }
    }

    fn type_binary(
        &mut self,
        operator: BinaryOperator,
        left: ExprId,
        right: ExprId,
        span: Span,
    ) -> Result<Option<TypeId>, TypeCheckFailure> {
        let left_type = known(self.expr_type(left)?);
        let right_type = known(self.expr_type(right)?);
        if left_type.is_none() || right_type.is_none() {
            return Ok(None);
        }
        let left_type = left_type.unwrap();
        let right_type = right_type.unwrap();
        let valid = match operator {
            BinaryOperator::And | BinaryOperator::Or => {
                left_type == TypeId::BOOL && right_type == TypeId::BOOL
            }
            BinaryOperator::Add
            | BinaryOperator::Subtract
            | BinaryOperator::Multiply
            | BinaryOperator::Divide
            | BinaryOperator::Remainder => left_type == right_type && is_integer(left_type),
            BinaryOperator::Less
            | BinaryOperator::LessEqual
            | BinaryOperator::Greater
            | BinaryOperator::GreaterEqual => left_type == right_type && is_integer(left_type),
            BinaryOperator::Equal | BinaryOperator::NotEqual => left_type == right_type,
        };
        if !valid {
            self.emit(
                DiagnosticCode::InvalidOperands,
                "binary operator operands do not match an approved signature",
                span,
                "SR-TYPE-004",
                Some(DiagnosticType::IncompatibleOperands {
                    left: left_type,
                    right: right_type,
                }),
            )?;
            return Ok(None);
        }
        Ok(Some(match operator {
            BinaryOperator::And
            | BinaryOperator::Or
            | BinaryOperator::Less
            | BinaryOperator::LessEqual
            | BinaryOperator::Greater
            | BinaryOperator::GreaterEqual
            | BinaryOperator::Equal
            | BinaryOperator::NotEqual => TypeId::BOOL,
            _ => left_type,
        }))
    }

    fn call_signature(&self, id: ExprId) -> Option<&FunctionSignature> {
        let target = self.call_refs.get(&id)?;
        let ResolutionTarget::Resolved(symbol) = target else {
            return None;
        };
        let index = self
            .signatures_by_symbol
            .get(symbol.index())
            .copied()
            .flatten()?;
        self.output.function_signatures.get(index)
    }

    fn expr_type(&self, id: ExprId) -> Result<ExpressionType, TypeCheckFailure> {
        self.output
            .expression_types
            .get(id.index())
            .copied()
            .ok_or(TypeCheckFailure::InvalidAst)
    }
    fn set_expr_type(&mut self, id: ExprId, ty: ExpressionType) -> Result<(), TypeCheckFailure> {
        let slot = self
            .output
            .expression_types
            .get_mut(id.index())
            .ok_or(TypeCheckFailure::InvalidAst)?;
        *slot = ty;
        Ok(())
    }

    fn expect(
        &mut self,
        actual: ExpressionType,
        expected: TypeId,
        span: Span,
        code: DiagnosticCode,
        rule: &'static str,
        related: Option<Span>,
    ) -> Result<(), TypeCheckFailure> {
        if let ExpressionType::Known(observed) = actual
            && observed != expected
        {
            let detail = DiagnosticType::TypeMismatch {
                expected,
                observed,
                related,
            };
            self.emit(
                code,
                format!("expected `{expected}`, found `{observed}`"),
                span,
                rule,
                Some(detail),
            )?;
        }
        Ok(())
    }

    fn emit(
        &mut self,
        code: DiagnosticCode,
        message: impl Into<String>,
        primary: Span,
        rule: &'static str,
        detail: Option<DiagnosticType>,
    ) -> Result<(), TypeCheckFailure> {
        if self.output.diagnostics.len() >= MAX_TYPE_DIAGNOSTICS {
            return Err(TypeCheckFailure::DiagnosticLimit);
        }
        self.output
            .diagnostics
            .try_reserve(1)
            .map_err(|_| TypeCheckFailure::Allocation)?;
        let mut diagnostic = Diagnostic::error(code, message, primary, rule);
        if let Some(DiagnosticType::TypeMismatch {
            related: Some(span),
            ..
        }) = detail
        {
            diagnostic.secondary.push(SecondaryLocation {
                label: "declaration".to_owned(),
                span,
            });
        }
        let diagnostic_index = self.output.diagnostics.len();
        self.output.diagnostics.push(diagnostic);
        if let Some(kind) = detail {
            self.output
                .details
                .try_reserve(1)
                .map_err(|_| TypeCheckFailure::Allocation)?;
            self.output.details.push(DiagnosticDetail {
                diagnostic_index,
                kind,
            });
        }
        Ok(())
    }

    fn emit_warning(
        &mut self,
        code: DiagnosticCode,
        message: impl Into<String>,
        primary: Span,
        rule: &'static str,
    ) -> Result<(), TypeCheckFailure> {
        if self.output.diagnostics.len() >= MAX_TYPE_DIAGNOSTICS {
            return Err(TypeCheckFailure::DiagnosticLimit);
        }
        self.output
            .diagnostics
            .try_reserve(1)
            .map_err(|_| TypeCheckFailure::Allocation)?;
        self.output.diagnostics.push(Diagnostic {
            code,
            severity: Severity::Warning,
            message: message.into(),
            primary,
            secondary: Vec::new(),
            rule_id: rule,
        });
        Ok(())
    }

    fn flow_summary(&mut self, root: BlockId) -> Result<ReturnFlow, TypeCheckFailure> {
        let mut work = Vec::new();
        work.try_reserve(1)
            .map_err(|_| TypeCheckFailure::Allocation)?;
        work.push(FlowTask::Visit(root));
        let mut steps = 0_usize;
        while let Some(task) = work.pop() {
            steps = steps
                .checked_add(1)
                .ok_or(TypeCheckFailure::WorklistLimit)?;
            if steps > MAX_TYPE_WORKLIST {
                return Err(TypeCheckFailure::WorklistLimit);
            }
            match task {
                FlowTask::Visit(block_id) => {
                    let cached = self
                        .flow_cache
                        .get(block_id.index())
                        .ok_or(TypeCheckFailure::InvalidAst)?;
                    if cached.is_some() {
                        continue;
                    }
                    let block = self
                        .tree
                        .block(block_id)
                        .ok_or(TypeCheckFailure::InvalidAst)?;
                    work.try_reserve(1)
                        .map_err(|_| TypeCheckFailure::Allocation)?;
                    work.push(FlowTask::Finish(block_id));
                    for statement_id in block.statements.iter().rev() {
                        match &self
                            .tree
                            .statement(*statement_id)
                            .ok_or(TypeCheckFailure::InvalidAst)?
                            .kind
                        {
                            StatementKind::If {
                                then_block,
                                else_block,
                                ..
                            } => {
                                work.try_reserve(1 + usize::from(else_block.is_some()))
                                    .map_err(|_| TypeCheckFailure::Allocation)?;
                                if let Some(other) = else_block {
                                    work.push(FlowTask::Visit(*other));
                                }
                                work.push(FlowTask::Visit(*then_block));
                            }
                            StatementKind::While { body, .. } | StatementKind::Block(body) => {
                                work.try_reserve(1)
                                    .map_err(|_| TypeCheckFailure::Allocation)?;
                                work.push(FlowTask::Visit(*body));
                            }
                            _ => {}
                        }
                    }
                }
                FlowTask::Finish(block_id) => {
                    let block = self
                        .tree
                        .block(block_id)
                        .ok_or(TypeCheckFailure::InvalidAst)?;
                    let mut summary = ReturnFlow {
                        always_returns: false,
                        always_transfers: false,
                    };
                    for statement_id in &block.statements {
                        let statement = self
                            .tree
                            .statement(*statement_id)
                            .ok_or(TypeCheckFailure::InvalidAst)?;
                        let (transfers, returns) = match &statement.kind {
                            StatementKind::Return(_) => (true, true),
                            StatementKind::Break | StatementKind::Continue => (true, false),
                            StatementKind::Block(nested) => {
                                let child = self
                                    .flow_cache
                                    .get(nested.index())
                                    .copied()
                                    .flatten()
                                    .ok_or(TypeCheckFailure::InvalidAst)?;
                                (child.always_transfers, child.always_returns)
                            }
                            StatementKind::If {
                                then_block,
                                else_block: Some(other),
                                ..
                            } => {
                                let then_flow = self
                                    .flow_cache
                                    .get(then_block.index())
                                    .copied()
                                    .flatten()
                                    .ok_or(TypeCheckFailure::InvalidAst)?;
                                let else_flow = self
                                    .flow_cache
                                    .get(other.index())
                                    .copied()
                                    .flatten()
                                    .ok_or(TypeCheckFailure::InvalidAst)?;
                                let transfers =
                                    then_flow.always_transfers && else_flow.always_transfers;
                                (
                                    transfers,
                                    transfers
                                        && then_flow.always_returns
                                        && else_flow.always_returns,
                                )
                            }
                            _ => (false, false),
                        };
                        if transfers {
                            summary = ReturnFlow {
                                always_returns: returns,
                                always_transfers: true,
                            };
                            break;
                        }
                    }
                    *self
                        .flow_cache
                        .get_mut(block_id.index())
                        .ok_or(TypeCheckFailure::InvalidAst)? = Some(summary);
                }
            }
            if work.len() > MAX_TYPE_WORKLIST {
                return Err(TypeCheckFailure::WorklistLimit);
            }
        }
        self.flow_cache
            .get(root.index())
            .copied()
            .flatten()
            .ok_or(TypeCheckFailure::InvalidAst)
    }

    fn compute_reachability(&mut self, root: BlockId) -> Result<(), TypeCheckFailure> {
        let mut work = vec![root];
        while let Some(block_id) = work.pop() {
            let block = self
                .tree
                .block(block_id)
                .ok_or(TypeCheckFailure::InvalidAst)?;
            let mut reachable = true;
            for id in &block.statements {
                let statement = self
                    .tree
                    .statement(*id)
                    .ok_or(TypeCheckFailure::InvalidAst)?;
                self.output.reachability[id.index()] = if reachable {
                    ReachabilityState::Reachable
                } else {
                    ReachabilityState::Unreachable
                };
                if !reachable {
                    self.emit_warning(
                        DiagnosticCode::UnreachableStatement,
                        "statement is unreachable after an unconditional control transfer",
                        statement.span,
                        "SR-FN-003",
                    )?;
                }
                match &statement.kind {
                    StatementKind::If {
                        then_block,
                        else_block,
                        ..
                    } => {
                        work.push(*then_block);
                        if let Some(other) = else_block {
                            work.push(*other);
                        }
                        if let Some(other) = else_block {
                            let then_transfers = self
                                .flow_cache
                                .get(then_block.index())
                                .copied()
                                .flatten()
                                .is_some_and(|flow| flow.always_transfers);
                            let else_transfers = self
                                .flow_cache
                                .get(other.index())
                                .copied()
                                .flatten()
                                .is_some_and(|flow| flow.always_transfers);
                            if then_transfers && else_transfers {
                                reachable = false;
                            }
                        }
                    }
                    StatementKind::While { body, .. } => work.push(*body),
                    StatementKind::Block(nested) => {
                        work.push(*nested);
                        if self
                            .flow_cache
                            .get(nested.index())
                            .copied()
                            .flatten()
                            .is_some_and(|flow| flow.always_transfers)
                        {
                            reachable = false;
                        }
                    }
                    StatementKind::Return(_) | StatementKind::Break | StatementKind::Continue => {
                        reachable = false
                    }
                    _ => {}
                }
                if work.len() > MAX_TYPE_WORKLIST {
                    return Err(TypeCheckFailure::WorklistLimit);
                }
            }
        }
        Ok(())
    }

    fn evaluate_constants(&mut self) -> Result<(), TypeCheckFailure> {
        let mut resolved = Vec::new();
        resolved
            .try_reserve_exact(self.tree.expression_count())
            .map_err(|_| TypeCheckFailure::Allocation)?;
        resolved.resize(self.tree.expression_count(), None);
        for reference in &self.semantic.references {
            if let (ReferenceSite::ValueExpression(id), ResolutionTarget::Resolved(symbol)) =
                (reference.site, reference.target)
            {
                resolved[id.index()] = Some(symbol);
            }
        }
        let mut types = Vec::new();
        types
            .try_reserve_exact(self.output.expression_types.len())
            .map_err(|_| TypeCheckFailure::Allocation)?;
        types.extend(
            self.output
                .expression_types
                .iter()
                .map(|entry| known(*entry)),
        );
        let mut remaining_steps = MAX_CONST_EVAL_STEPS;
        for (item_index, item) in self.tree.items().iter().enumerate() {
            let ItemKind::Constant(constant) = &item.kind else {
                continue;
            };
            let symbol = self
                .semantic
                .symbols
                .iter()
                .find(|symbol| symbol.declaration == DeclarationNode::Constant { item_index })
                .map(|symbol| symbol.id);
            let Some(symbol) = symbol else {
                return Err(TypeCheckFailure::InvalidSemanticOutput);
            };
            if !matches!(
                self.output
                    .expression_types
                    .get(constant.initializer.index()),
                Some(ExpressionType::Known(_))
            ) {
                continue;
            }
            let mut context = ConstEvalContext {
                source: self.source,
                tree: self.tree,
                expression_types: &types,
                resolved_constants: &resolved,
                constant_values: &self.output.constant_values,
                target: self.target,
                remaining_steps: &mut remaining_steps,
            };
            match evaluate_constant(&mut context, constant.initializer) {
                Ok(value) if value.ty() == TypeId::from_primitive(constant.ty.primitive) => {
                    self.output.constant_values[symbol.index()] = Some(value)
                }
                Ok(_) => self.emit(
                    DiagnosticCode::InvalidConstantExpression,
                    "constant value did not match its declared type",
                    constant.span,
                    "SR-TYPE-008",
                    Some(DiagnosticType::NonConstantExpression),
                )?,
                Err(ConstEvalError::NonConstant | ConstEvalError::ArithmeticFailure) => self.emit(
                    DiagnosticCode::InvalidConstantExpression,
                    "constant initializer is not eligible or checked arithmetic failed",
                    constant.span,
                    "SR-TYPE-008",
                    Some(DiagnosticType::ConstantEvaluationFailure),
                )?,
                Err(ConstEvalError::StepLimit) => return Err(TypeCheckFailure::ConstantStepLimit),
                Err(ConstEvalError::Allocation) => return Err(TypeCheckFailure::Allocation),
                Err(ConstEvalError::InvalidTree) => return Err(TypeCheckFailure::InvalidAst),
            }
        }
        Ok(())
    }
}

fn known(ty: ExpressionType) -> Option<TypeId> {
    if let ExpressionType::Known(ty) = ty {
        Some(ty)
    } else {
        None
    }
}

fn magnitude_value(value: crate::literals::DecimalMagnitude) -> Option<u128> {
    match value {
        crate::literals::DecimalMagnitude::Value(value) => Some(value),
        crate::literals::DecimalMagnitude::TooLarge => None,
    }
}
