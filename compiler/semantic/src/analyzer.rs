//! Frontend-boundary validation and deterministic semantic analysis.

use std::collections::HashMap;

use saenvar_ast::{BlockId, ExprId, ExpressionKind, ItemKind, StatementKind, SyntaxTree};
use saenvar_lexer::{Diagnostic, LexOutput, Severity, Source, SourceId, Span, TokenKind};
use saenvar_parser::ParseOutput;

use crate::control_flow::{LoopTarget, LoopTargetKind};
use crate::declarations::DeclarationNode;
use crate::diagnostics;
use crate::functions::FunctionInfo;
use crate::limits::{
    MAX_SEMANTIC_DIAGNOSTICS, MAX_SEMANTIC_RECORDS, MAX_SEMANTIC_WORKLIST, SemanticFailure,
};
use crate::namespace::Namespace;
use crate::resolution::{DeferredReason, ReferenceResolution, ReferenceSite, ResolutionTarget};
use crate::scope::{Scope, ScopeId, ScopeOwner};
use crate::symbol::{Symbol, SymbolId, SymbolKind};

/// Overall result category for the authorized semantic subset.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AnalysisStatus {
    /// All input checks and all authorized analyses completed without errors or deferred rules.
    Complete,
    /// Semantic name or loop-context diagnostics were produced.
    Errors,
    /// An unapproved rule prevents a complete interpretation.
    Incomplete,
    /// An input, AST, invariant, or resource failure prevented analysis.
    Failed,
}

/// Source-linked output of bounded semantic analysis.
#[derive(Debug)]
pub struct SemanticOutput {
    pub source_id: SourceId,
    pub status: AnalysisStatus,
    pub symbols: Vec<Symbol>,
    pub scopes: Vec<Scope>,
    pub functions: Vec<FunctionInfo>,
    pub references: Vec<ReferenceResolution>,
    pub loop_targets: Vec<LoopTarget>,
    pub lexical_diagnostics: Vec<Diagnostic>,
    pub syntax_diagnostics: Vec<Diagnostic>,
    pub diagnostics: Vec<Diagnostic>,
    pub failure: Option<SemanticFailure>,
}

impl SemanticOutput {
    /// True only when the complete authorized semantic subset succeeded.
    #[must_use]
    pub const fn is_success(&self) -> bool {
        matches!(self.status, AnalysisStatus::Complete)
    }

    /// True when upstream or semantic diagnostics or a fatal failure exists.
    #[must_use]
    pub fn has_errors(&self) -> bool {
        self.failure.is_some()
            || !self.lexical_diagnostics.is_empty()
            || !self.syntax_diagnostics.is_empty()
            || !self.diagnostics.is_empty()
    }

    fn new(source_id: SourceId, lex: &LexOutput, parse: &ParseOutput) -> Self {
        Self {
            source_id,
            status: AnalysisStatus::Failed,
            symbols: Vec::new(),
            scopes: Vec::new(),
            functions: Vec::new(),
            references: Vec::new(),
            loop_targets: Vec::new(),
            lexical_diagnostics: lex.diagnostics.clone(),
            syntax_diagnostics: parse.diagnostics.clone(),
            diagnostics: Vec::new(),
            failure: None,
        }
    }

    fn finish_status(&mut self) {
        self.status = if self.failure.is_some() {
            AnalysisStatus::Failed
        } else if !self.diagnostics.is_empty() {
            AnalysisStatus::Errors
        } else if self
            .references
            .iter()
            .any(|reference| matches!(reference.target, ResolutionTarget::Deferred(_)))
        {
            AnalysisStatus::Incomplete
        } else {
            AnalysisStatus::Complete
        };
    }
}

/// Validates the source, lexer output, parser output, and complete AST before resolving names.
///
/// Lexical recovery diagnostics always block semantic success, even when the recovered tokens
/// happen to form a parseable program. Previous-stage diagnostics are retained separately.
#[must_use]
pub fn analyze(source: &Source, lex: &LexOutput, parse: &ParseOutput) -> SemanticOutput {
    let mut output = SemanticOutput::new(source.id(), lex, parse);
    let tree = match validate_frontend(source, lex, parse) {
        Ok(tree) => tree,
        Err(failure) => {
            output.failure = Some(failure);
            output.finish_status();
            return output;
        }
    };

    let mut analyzer = Analyzer::new(source, tree, output);
    if let Err(failure) = analyzer.run() {
        analyzer.output.failure = Some(failure);
    }
    analyzer.output.finish_status();
    analyzer.output
}

fn validate_frontend<'a>(
    source: &Source,
    lex: &LexOutput,
    parse: &'a ParseOutput,
) -> Result<&'a SyntaxTree, SemanticFailure> {
    if source.text().is_err() {
        return Err(SemanticFailure::InvalidSource);
    }
    if let Some(failure) = lex.failure {
        return Err(SemanticFailure::LexingFailed(failure));
    }
    if !lex.is_complete() {
        return Err(SemanticFailure::InvalidLexOutput);
    }
    if lex
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.severity == Severity::Error)
    {
        return Err(SemanticFailure::LexicalErrors);
    }
    validate_tokens(source, lex)?;

    if let Some(failure) = parse.failure {
        return Err(SemanticFailure::ParsingFailed(failure));
    }
    if parse
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.severity == Severity::Error)
    {
        return Err(SemanticFailure::SyntaxErrors);
    }
    let tree = parse
        .tree
        .as_ref()
        .ok_or(SemanticFailure::MissingSyntaxTree)?;
    if tree.source_id() != source.id() {
        return Err(SemanticFailure::SourceIdentityMismatch);
    }
    validate_tree(source, tree)?;
    Ok(tree)
}

fn validate_tokens(source: &Source, lex: &LexOutput) -> Result<(), SemanticFailure> {
    let Some(last) = lex.tokens.last() else {
        return Err(SemanticFailure::InvalidLexOutput);
    };
    if last.kind != TokenKind::Eof
        || last.span.source_id() != source.id()
        || last.span.start() != source.len()
        || last.span.end() != source.len()
        || lex.tokens.len() > MAX_SEMANTIC_RECORDS
    {
        return Err(SemanticFailure::InvalidLexOutput);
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
            return Err(SemanticFailure::InvalidLexOutput);
        }
        previous_end = token.span.end();
    }
    Ok(())
}

#[derive(Clone, Copy)]
enum AstWork {
    Block(BlockId, Span),
    Statement(saenvar_ast::StmtId, Span),
    Expression(ExprId, Span),
}

fn valid_span(source: &Source, span: Span) -> bool {
    span.source_id() == source.id() && source.slice(span).is_ok()
}

fn contained_by(parent: Span, child: Span) -> bool {
    parent.source_id() == child.source_id()
        && parent.start() <= child.start()
        && parent.end() >= child.end()
}

fn validate_tree(source: &Source, tree: &SyntaxTree) -> Result<(), SemanticFailure> {
    if !valid_span(source, tree.span())
        || tree.span().start() != 0
        || tree.span().end() != source.len()
    {
        return Err(SemanticFailure::InvalidAst);
    }
    let total = tree
        .items()
        .len()
        .checked_add(tree.block_count())
        .and_then(|value| value.checked_add(tree.statement_count()))
        .and_then(|value| value.checked_add(tree.expression_count()))
        .ok_or(SemanticFailure::NodeLimit)?;
    if total > MAX_SEMANTIC_RECORDS {
        return Err(SemanticFailure::NodeLimit);
    }

    let mut seen_blocks = filled_flags(tree.block_count())?;
    let mut seen_statements = filled_flags(tree.statement_count())?;
    let mut seen_expressions = filled_flags(tree.expression_count())?;
    let mut work = Vec::new();
    for item in tree.items() {
        if !valid_span(source, item.span) || !contained_by(tree.span(), item.span) {
            return Err(SemanticFailure::InvalidAst);
        }
        match &item.kind {
            ItemKind::Constant(constant) => {
                if !valid_span(source, constant.span)
                    || !valid_span(source, constant.name.span)
                    || !valid_span(source, constant.ty.span)
                    || !contained_by(item.span, constant.span)
                    || !contained_by(item.span, constant.name.span)
                    || !contained_by(item.span, constant.ty.span)
                {
                    return Err(SemanticFailure::InvalidAst);
                }
                push_work(
                    &mut work,
                    AstWork::Expression(constant.initializer, constant.span),
                )?;
            }
            ItemKind::Function(function) => {
                if !valid_span(source, function.span)
                    || !valid_span(source, function.name.span)
                    || !valid_span(source, function.result.span)
                    || !contained_by(item.span, function.span)
                    || !contained_by(function.span, function.name.span)
                    || !contained_by(function.span, function.result.span)
                {
                    return Err(SemanticFailure::InvalidAst);
                }
                for parameter in &function.parameters {
                    if !valid_span(source, parameter.span)
                        || !valid_span(source, parameter.name.span)
                        || !valid_span(source, parameter.ty.span)
                        || !contained_by(function.span, parameter.span)
                        || !contained_by(parameter.span, parameter.name.span)
                        || !contained_by(parameter.span, parameter.ty.span)
                    {
                        return Err(SemanticFailure::InvalidAst);
                    }
                }
                push_work(&mut work, AstWork::Block(function.body, function.span))?;
            }
            ItemKind::Error => return Err(SemanticFailure::InvalidAst),
        }
    }

    while let Some(node) = work.pop() {
        match node {
            AstWork::Block(id, parent_span) => {
                let block = tree.block(id).ok_or(SemanticFailure::InvalidAst)?;
                let visited = seen_blocks
                    .get_mut(id.index())
                    .ok_or(SemanticFailure::InvalidAst)?;
                if *visited
                    || !valid_span(source, block.span)
                    || !contained_by(parent_span, block.span)
                {
                    return Err(SemanticFailure::InvalidAst);
                }
                *visited = true;
                for statement in &block.statements {
                    push_work(&mut work, AstWork::Statement(*statement, block.span))?;
                }
            }
            AstWork::Statement(id, parent_span) => {
                let statement = tree.statement(id).ok_or(SemanticFailure::InvalidAst)?;
                let visited = seen_statements
                    .get_mut(id.index())
                    .ok_or(SemanticFailure::InvalidAst)?;
                if *visited
                    || !valid_span(source, statement.span)
                    || !contained_by(parent_span, statement.span)
                {
                    return Err(SemanticFailure::InvalidAst);
                }
                *visited = true;
                match &statement.kind {
                    StatementKind::Binding {
                        name,
                        annotation,
                        initializer,
                        ..
                    } => {
                        if !valid_span(source, name.span)
                            || !contained_by(statement.span, name.span)
                            || annotation.is_some_and(|ty| {
                                !valid_span(source, ty.span)
                                    || !contained_by(statement.span, ty.span)
                            })
                        {
                            return Err(SemanticFailure::InvalidAst);
                        }
                        push_work(&mut work, AstWork::Expression(*initializer, statement.span))?;
                    }
                    StatementKind::Assignment { target, value } => {
                        if !valid_span(source, target.span)
                            || !contained_by(statement.span, target.span)
                        {
                            return Err(SemanticFailure::InvalidAst);
                        }
                        push_work(&mut work, AstWork::Expression(*value, statement.span))?;
                    }
                    StatementKind::Call(expression) => {
                        push_work(&mut work, AstWork::Expression(*expression, statement.span))?;
                    }
                    StatementKind::Return(expression) => {
                        if let Some(expression) = expression {
                            push_work(&mut work, AstWork::Expression(*expression, statement.span))?;
                        }
                    }
                    StatementKind::If {
                        condition,
                        then_block,
                        else_block,
                    } => {
                        push_work(&mut work, AstWork::Expression(*condition, statement.span))?;
                        if let Some(block) = else_block {
                            push_work(&mut work, AstWork::Block(*block, statement.span))?;
                        }
                        push_work(&mut work, AstWork::Block(*then_block, statement.span))?;
                    }
                    StatementKind::While { condition, body } => {
                        push_work(&mut work, AstWork::Expression(*condition, statement.span))?;
                        push_work(&mut work, AstWork::Block(*body, statement.span))?;
                    }
                    StatementKind::Break | StatementKind::Continue => {}
                    StatementKind::Block(block) => {
                        push_work(&mut work, AstWork::Block(*block, statement.span))?;
                    }
                    StatementKind::Error => return Err(SemanticFailure::InvalidAst),
                }
            }
            AstWork::Expression(id, parent_span) => {
                let expression = tree.expression(id).ok_or(SemanticFailure::InvalidAst)?;
                let visited = seen_expressions
                    .get_mut(id.index())
                    .ok_or(SemanticFailure::InvalidAst)?;
                if *visited
                    || !valid_span(source, expression.span)
                    || !contained_by(parent_span, expression.span)
                {
                    return Err(SemanticFailure::InvalidAst);
                }
                *visited = true;
                match &expression.kind {
                    ExpressionKind::IntegerLiteral
                    | ExpressionKind::BooleanLiteral(_)
                    | ExpressionKind::UnitLiteral => {}
                    ExpressionKind::Name(name) => {
                        if !valid_span(source, name.span)
                            || !contained_by(expression.span, name.span)
                        {
                            return Err(SemanticFailure::InvalidAst);
                        }
                    }
                    ExpressionKind::Call { callee, arguments } => {
                        if !valid_span(source, callee.span)
                            || !contained_by(expression.span, callee.span)
                        {
                            return Err(SemanticFailure::InvalidAst);
                        }
                        for argument in arguments {
                            push_work(&mut work, AstWork::Expression(*argument, expression.span))?;
                        }
                    }
                    ExpressionKind::Unary { operand, .. } | ExpressionKind::Group(operand) => {
                        push_work(&mut work, AstWork::Expression(*operand, expression.span))?;
                    }
                    ExpressionKind::Binary { left, right, .. } => {
                        push_work(&mut work, AstWork::Expression(*right, expression.span))?;
                        push_work(&mut work, AstWork::Expression(*left, expression.span))?;
                    }
                    ExpressionKind::Error => return Err(SemanticFailure::InvalidAst),
                }
            }
        }
    }

    if seen_blocks.iter().any(|seen| !seen)
        || seen_statements.iter().any(|seen| !seen)
        || seen_expressions.iter().any(|seen| !seen)
    {
        return Err(SemanticFailure::InvalidAst);
    }
    Ok(())
}

fn filled_flags(length: usize) -> Result<Vec<bool>, SemanticFailure> {
    let mut flags = Vec::new();
    flags
        .try_reserve_exact(length)
        .map_err(|_| SemanticFailure::Allocation)?;
    flags.resize(length, false);
    Ok(flags)
}

fn push_work(work: &mut Vec<AstWork>, node: AstWork) -> Result<(), SemanticFailure> {
    if work.len() >= MAX_SEMANTIC_WORKLIST {
        return Err(SemanticFailure::WorklistLimit);
    }
    work.try_reserve(1)
        .map_err(|_| SemanticFailure::Allocation)?;
    work.push(node);
    Ok(())
}

enum SemanticWork {
    Block {
        block: BlockId,
        scope: ScopeId,
        create_scope: bool,
        loop_target: Option<saenvar_ast::StmtId>,
    },
    Statement {
        statement: saenvar_ast::StmtId,
        scope: ScopeId,
        loop_target: Option<saenvar_ast::StmtId>,
    },
}

struct Analyzer<'a> {
    source: &'a Source,
    tree: &'a SyntaxTree,
    output: SemanticOutput,
    lookups: Vec<HashMap<(Namespace, &'a str), SymbolId>>,
}

impl<'a> Analyzer<'a> {
    fn new(source: &'a Source, tree: &'a SyntaxTree, output: SemanticOutput) -> Self {
        Self {
            source,
            tree,
            output,
            lookups: Vec::new(),
        }
    }

    fn run(&mut self) -> Result<(), SemanticFailure> {
        let module = self.create_scope(None, self.tree.span(), ScopeOwner::Module)?;
        for (item_index, item) in self.tree.items().iter().enumerate() {
            if let ItemKind::Constant(constant) = &item.kind {
                self.resolve_expression(constant.initializer, module, true)?;
                self.declare(
                    module,
                    Namespace::Value,
                    SymbolKind::Constant,
                    constant.name.span,
                    constant.span,
                    DeclarationNode::Constant { item_index },
                )?;
            }
        }

        let mut functions = Vec::new();
        for (item_index, item) in self.tree.items().iter().enumerate() {
            if let ItemKind::Function(function) = &item.kind {
                let symbol = self.declare(
                    module,
                    Namespace::Function,
                    SymbolKind::Function,
                    function.name.span,
                    function.span,
                    DeclarationNode::Function { item_index },
                )?;
                functions
                    .try_reserve(1)
                    .map_err(|_| SemanticFailure::Allocation)?;
                functions.push(FunctionInfo {
                    symbol,
                    item_index,
                    body: function.body,
                });
            }
        }

        for info in functions {
            self.output
                .functions
                .try_reserve(1)
                .map_err(|_| SemanticFailure::Allocation)?;
            self.output.functions.push(info);
            self.analyze_function(info, module)?;
        }
        Ok(())
    }

    fn create_scope(
        &mut self,
        parent: Option<ScopeId>,
        span: Span,
        owner: ScopeOwner,
    ) -> Result<ScopeId, SemanticFailure> {
        self.ensure_record_room()?;
        self.output
            .scopes
            .try_reserve(1)
            .map_err(|_| SemanticFailure::Allocation)?;
        self.lookups
            .try_reserve(1)
            .map_err(|_| SemanticFailure::Allocation)?;
        let id = ScopeId::new(self.output.scopes.len());
        self.output.scopes.push(Scope {
            id,
            parent,
            span,
            owner,
            declarations: Vec::new(),
        });
        self.lookups.push(HashMap::new());
        Ok(id)
    }

    #[allow(clippy::too_many_arguments)]
    fn declare(
        &mut self,
        scope: ScopeId,
        namespace: Namespace,
        kind: SymbolKind,
        name_span: Span,
        declaration_span: Span,
        declaration: DeclarationNode,
    ) -> Result<SymbolId, SemanticFailure> {
        self.ensure_record_room()?;
        let name = self
            .source
            .slice(name_span)
            .map_err(|_| SemanticFailure::InvalidAst)?;
        let previous = self
            .lookups
            .get(scope.index())
            .ok_or(SemanticFailure::InvalidAst)?
            .get(&(namespace, name))
            .copied();
        let visible = previous.is_none();
        if let Some(previous_id) = previous {
            let previous_span = self
                .output
                .symbols
                .get(previous_id.index())
                .ok_or(SemanticFailure::InvalidAst)?
                .name_span;
            self.push_diagnostic(diagnostics::duplicate_name(name_span, previous_span))?;
        }
        self.output
            .symbols
            .try_reserve(1)
            .map_err(|_| SemanticFailure::Allocation)?;
        self.output
            .scopes
            .get_mut(scope.index())
            .ok_or(SemanticFailure::InvalidAst)?
            .declarations
            .try_reserve(1)
            .map_err(|_| SemanticFailure::Allocation)?;
        if visible {
            self.lookups[scope.index()]
                .try_reserve(1)
                .map_err(|_| SemanticFailure::Allocation)?;
        }
        let id = SymbolId::new(self.output.symbols.len());
        self.output.symbols.push(Symbol {
            id,
            kind,
            namespace,
            scope,
            declaration_span,
            name_span,
            declaration,
            visible,
        });
        self.output.scopes[scope.index()].declarations.push(id);
        if visible {
            self.lookups[scope.index()].insert((namespace, name), id);
        }
        Ok(id)
    }

    fn lookup(&self, mut scope: ScopeId, namespace: Namespace, name: &str) -> Option<SymbolId> {
        loop {
            if let Some(symbol) = self.lookups.get(scope.index())?.get(&(namespace, name)) {
                return Some(*symbol);
            }
            scope = self.output.scopes.get(scope.index())?.parent?;
        }
    }

    fn add_reference(
        &mut self,
        site: ReferenceSite,
        namespace: Namespace,
        name_span: Span,
        target: ResolutionTarget,
    ) -> Result<(), SemanticFailure> {
        self.ensure_record_room()?;
        if target == ResolutionTarget::Unresolved {
            self.push_diagnostic(diagnostics::unresolved_name(name_span))?;
        }
        self.output
            .references
            .try_reserve(1)
            .map_err(|_| SemanticFailure::Allocation)?;
        self.output.references.push(ReferenceResolution {
            site,
            namespace,
            name_span,
            target,
        });
        Ok(())
    }

    fn resolve_value(
        &mut self,
        scope: ScopeId,
        site: ReferenceSite,
        name_span: Span,
    ) -> Result<(), SemanticFailure> {
        let name = self
            .source
            .slice(name_span)
            .map_err(|_| SemanticFailure::InvalidAst)?;
        let target = self
            .lookup(scope, Namespace::Value, name)
            .map_or(ResolutionTarget::Unresolved, ResolutionTarget::Resolved);
        self.add_reference(site, Namespace::Value, name_span, target)
    }

    fn resolve_function(
        &mut self,
        scope: ScopeId,
        site: ReferenceSite,
        name_span: Span,
    ) -> Result<(), SemanticFailure> {
        let name = self
            .source
            .slice(name_span)
            .map_err(|_| SemanticFailure::InvalidAst)?;
        let target = self
            .lookup(scope, Namespace::Function, name)
            .map_or(ResolutionTarget::Unresolved, ResolutionTarget::Resolved);
        self.add_reference(site, Namespace::Function, name_span, target)
    }

    fn resolve_expression(
        &mut self,
        root: ExprId,
        scope: ScopeId,
        constant_context: bool,
    ) -> Result<(), SemanticFailure> {
        let mut work = Vec::new();
        work.try_reserve(1)
            .map_err(|_| SemanticFailure::Allocation)?;
        work.push(root);
        while let Some(id) = work.pop() {
            let expression = self
                .tree
                .expression(id)
                .ok_or(SemanticFailure::InvalidAst)?;
            match &expression.kind {
                ExpressionKind::Name(name) => {
                    self.resolve_value(scope, ReferenceSite::ValueExpression(id), name.span)?;
                }
                ExpressionKind::Call { callee, arguments } => {
                    if constant_context {
                        self.add_reference(
                            ReferenceSite::DirectCallCallee(id),
                            Namespace::Function,
                            callee.span,
                            ResolutionTarget::Deferred(DeferredReason::ConstantInitializerCall),
                        )?;
                    } else {
                        self.resolve_function(
                            scope,
                            ReferenceSite::DirectCallCallee(id),
                            callee.span,
                        )?;
                    }
                    self.push_expr_children(&mut work, arguments.iter().rev().copied())?;
                }
                ExpressionKind::Unary { operand, .. } | ExpressionKind::Group(operand) => {
                    self.push_expr_children(&mut work, std::iter::once(*operand))?;
                }
                ExpressionKind::Binary { left, right, .. } => {
                    self.push_expr_children(&mut work, [*right, *left])?;
                }
                ExpressionKind::IntegerLiteral
                | ExpressionKind::BooleanLiteral(_)
                | ExpressionKind::UnitLiteral => {}
                ExpressionKind::Error => return Err(SemanticFailure::InvalidAst),
            }
        }
        Ok(())
    }

    fn push_expr_children(
        &self,
        work: &mut Vec<ExprId>,
        children: impl IntoIterator<Item = ExprId>,
    ) -> Result<(), SemanticFailure> {
        for child in children {
            if work.len() >= MAX_SEMANTIC_WORKLIST {
                return Err(SemanticFailure::WorklistLimit);
            }
            work.try_reserve(1)
                .map_err(|_| SemanticFailure::Allocation)?;
            work.push(child);
        }
        Ok(())
    }

    fn analyze_function(
        &mut self,
        info: FunctionInfo,
        module: ScopeId,
    ) -> Result<(), SemanticFailure> {
        let item = self
            .tree
            .items()
            .get(info.item_index)
            .ok_or(SemanticFailure::InvalidAst)?;
        let ItemKind::Function(function) = &item.kind else {
            return Err(SemanticFailure::InvalidAst);
        };
        let function_scope = self.create_scope(
            Some(module),
            function.span,
            ScopeOwner::Function {
                item_index: info.item_index,
                body: function.body,
            },
        )?;
        for (parameter_index, parameter) in function.parameters.iter().enumerate() {
            self.declare(
                function_scope,
                Namespace::Value,
                SymbolKind::Parameter,
                parameter.name.span,
                parameter.span,
                DeclarationNode::Parameter {
                    function_item_index: info.item_index,
                    parameter_index,
                },
            )?;
        }
        self.walk_function_body(function.body, function_scope)
    }

    fn walk_function_body(
        &mut self,
        body: BlockId,
        function_scope: ScopeId,
    ) -> Result<(), SemanticFailure> {
        let mut work = Vec::new();
        work.try_reserve(1)
            .map_err(|_| SemanticFailure::Allocation)?;
        work.push(SemanticWork::Block {
            block: body,
            scope: function_scope,
            create_scope: false,
            loop_target: None,
        });
        while let Some(item) = work.pop() {
            match item {
                SemanticWork::Block {
                    block,
                    scope,
                    create_scope,
                    loop_target,
                } => {
                    let block_node = self.tree.block(block).ok_or(SemanticFailure::InvalidAst)?;
                    let active_scope = if create_scope {
                        self.create_scope(Some(scope), block_node.span, ScopeOwner::Block(block))?
                    } else {
                        scope
                    };
                    for statement in block_node.statements.iter().rev() {
                        self.push_semantic_work(
                            &mut work,
                            SemanticWork::Statement {
                                statement: *statement,
                                scope: active_scope,
                                loop_target,
                            },
                        )?;
                    }
                }
                SemanticWork::Statement {
                    statement,
                    scope,
                    loop_target,
                } => {
                    self.visit_statement(statement, scope, loop_target, &mut work)?;
                }
            }
        }
        Ok(())
    }

    fn visit_statement(
        &mut self,
        id: saenvar_ast::StmtId,
        scope: ScopeId,
        loop_target: Option<saenvar_ast::StmtId>,
        work: &mut Vec<SemanticWork>,
    ) -> Result<(), SemanticFailure> {
        let statement = self.tree.statement(id).ok_or(SemanticFailure::InvalidAst)?;
        match &statement.kind {
            StatementKind::Binding {
                mutable,
                name,
                initializer,
                ..
            } => {
                self.resolve_expression(*initializer, scope, false)?;
                self.declare(
                    scope,
                    Namespace::Value,
                    if *mutable {
                        SymbolKind::MutableBinding
                    } else {
                        SymbolKind::ImmutableBinding
                    },
                    name.span,
                    statement.span,
                    DeclarationNode::LocalBinding { statement: id },
                )?;
            }
            StatementKind::Assignment { target, value } => {
                self.resolve_value(scope, ReferenceSite::AssignmentTarget(id), target.span)?;
                self.resolve_expression(*value, scope, false)?;
            }
            StatementKind::Call(expression) => {
                self.resolve_expression(*expression, scope, false)?;
            }
            StatementKind::Return(expression) => {
                if let Some(expression) = expression {
                    self.resolve_expression(*expression, scope, false)?;
                }
            }
            StatementKind::If {
                condition,
                then_block,
                else_block,
            } => {
                self.resolve_expression(*condition, scope, false)?;
                if let Some(else_block) = else_block {
                    self.push_semantic_work(
                        work,
                        SemanticWork::Block {
                            block: *else_block,
                            scope,
                            create_scope: true,
                            loop_target,
                        },
                    )?;
                }
                self.push_semantic_work(
                    work,
                    SemanticWork::Block {
                        block: *then_block,
                        scope,
                        create_scope: true,
                        loop_target,
                    },
                )?;
            }
            StatementKind::While { condition, body } => {
                self.resolve_expression(*condition, scope, false)?;
                self.push_semantic_work(
                    work,
                    SemanticWork::Block {
                        block: *body,
                        scope,
                        create_scope: true,
                        loop_target: Some(id),
                    },
                )?;
            }
            StatementKind::Break | StatementKind::Continue => {
                let kind = loop_target.map_or(LoopTargetKind::OutsideLoop, LoopTargetKind::While);
                if kind == LoopTargetKind::OutsideLoop {
                    let width = if matches!(&statement.kind, StatementKind::Break) {
                        "break".len()
                    } else {
                        "continue".len()
                    };
                    let end = statement
                        .span
                        .start()
                        .checked_add(width)
                        .filter(|end| *end <= statement.span.end())
                        .ok_or(SemanticFailure::InvalidAst)?;
                    let keyword = self
                        .source
                        .span(statement.span.start(), end)
                        .map_err(|_| SemanticFailure::InvalidAst)?;
                    self.push_diagnostic(diagnostics::transfer_outside_loop(keyword))?;
                }
                self.ensure_record_room()?;
                self.output
                    .loop_targets
                    .try_reserve(1)
                    .map_err(|_| SemanticFailure::Allocation)?;
                self.output
                    .loop_targets
                    .push(LoopTarget { transfer: id, kind });
            }
            StatementKind::Block(block) => {
                self.push_semantic_work(
                    work,
                    SemanticWork::Block {
                        block: *block,
                        scope,
                        create_scope: true,
                        loop_target,
                    },
                )?;
            }
            StatementKind::Error => return Err(SemanticFailure::InvalidAst),
        }
        Ok(())
    }

    fn push_semantic_work(
        &self,
        work: &mut Vec<SemanticWork>,
        item: SemanticWork,
    ) -> Result<(), SemanticFailure> {
        if work.len() >= MAX_SEMANTIC_WORKLIST {
            return Err(SemanticFailure::WorklistLimit);
        }
        work.try_reserve(1)
            .map_err(|_| SemanticFailure::Allocation)?;
        work.push(item);
        Ok(())
    }

    fn push_diagnostic(&mut self, diagnostic: Diagnostic) -> Result<(), SemanticFailure> {
        if self.output.diagnostics.len() >= MAX_SEMANTIC_DIAGNOSTICS {
            return Err(SemanticFailure::DiagnosticLimit);
        }
        self.output
            .diagnostics
            .try_reserve(1)
            .map_err(|_| SemanticFailure::Allocation)?;
        self.output.diagnostics.push(diagnostic);
        Ok(())
    }

    fn ensure_record_room(&self) -> Result<(), SemanticFailure> {
        let total = self
            .output
            .symbols
            .len()
            .checked_add(self.output.scopes.len())
            .and_then(|count| count.checked_add(self.output.references.len()))
            .and_then(|count| count.checked_add(self.output.loop_targets.len()))
            .ok_or(SemanticFailure::ReferenceLimit)?;
        if total >= MAX_SEMANTIC_RECORDS {
            Err(SemanticFailure::ReferenceLimit)
        } else {
            Ok(())
        }
    }
}
