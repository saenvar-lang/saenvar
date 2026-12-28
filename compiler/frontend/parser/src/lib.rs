#![forbid(unsafe_code)]

//! Bounded recursive-descent parser for approved Saenvar Core 0.1 syntax.

use saenvar_ast::{
    AstBuildError, AstBuilder, BinaryOperator, Block, BlockId, ConstantDecl, ExprId, Expression,
    ExpressionKind, FunctionDecl, Identifier, Item, ItemKind, Parameter, Statement, StatementKind,
    SyntaxTree, TypeRef, UnaryOperator,
};
use saenvar_lexer::{Diagnostic, DiagnosticCode, Keyword, Source, Span, Token, TokenKind};

/// Maximum token count accepted, including the required EOF token.
pub const MAX_PARSE_TOKENS: usize = 1_000_000;
/// Maximum item, block, statement, and expression arena nodes in one parse.
pub const MAX_AST_NODES: usize = 1_000_000;
/// Maximum recursively nested expression or block production depth.
pub const MAX_PARSE_DEPTH: usize = 64;
/// Maximum syntax diagnostics returned for one source unit.
pub const MAX_PARSE_DIAGNOSTICS: usize = 10_000;

/// Fatal condition that prevents a complete syntax tree from being returned.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ParseFailure {
    /// The source has invalid UTF-8 and must be rejected by the lexer first.
    InvalidSource,
    /// Tokens are missing, out of order, tied to another source, or have an invalid EOF.
    InvalidTokenStream,
    /// The token slice exceeded the configured input limit.
    TokenLimit,
    /// The syntax tree exceeded the configured arena-node limit.
    NodeLimit,
    /// Nested syntax exceeded the configured recursion limit.
    NestingLimit,
    /// Recoverable syntax diagnostics exceeded their configured limit.
    DiagnosticLimit,
    /// A parser-owned vector could not reserve memory.
    Allocation,
    /// The AST builder detected an internal source-identity violation.
    AstInvariant,
}

/// Parse result. Recoverable syntax errors retain a tree containing error nodes.
#[derive(Debug)]
pub struct ParseOutput {
    /// Syntax tree when parsing completed within resource limits.
    pub tree: Option<SyntaxTree>,
    /// Structured syntax diagnostics using existing stable parser identifiers.
    pub diagnostics: Vec<Diagnostic>,
    /// Fatal input or resource failure, if any.
    pub failure: Option<ParseFailure>,
}

impl ParseOutput {
    /// Whether any syntax error or fatal parser failure occurred.
    #[must_use]
    pub fn has_errors(&self) -> bool {
        self.failure.is_some() || !self.diagnostics.is_empty()
    }
}

/// Parses one source unit from its official lexer token slice.
///
/// The lexer must provide one final zero-width EOF token. Lexical diagnostics remain owned by the
/// lexer output and are not copied into the parser result.
#[must_use]
pub fn parse(source: &Source, tokens: &[Token]) -> ParseOutput {
    if source.text().is_err() {
        return failed(ParseFailure::InvalidSource);
    }
    if tokens.len() > MAX_PARSE_TOKENS {
        return failed(ParseFailure::TokenLimit);
    }
    if !valid_token_stream(source, tokens) {
        return failed(ParseFailure::InvalidTokenStream);
    }
    Parser::new(source, tokens).run()
}

fn failed(failure: ParseFailure) -> ParseOutput {
    ParseOutput {
        tree: None,
        diagnostics: Vec::new(),
        failure: Some(failure),
    }
}

fn valid_token_stream(source: &Source, tokens: &[Token]) -> bool {
    let Some(last) = tokens.last() else {
        return false;
    };
    if last.kind != TokenKind::Eof
        || last.span.source_id() != source.id()
        || last.span.start() != source.len()
        || last.span.end() != source.len()
    {
        return false;
    }
    let mut previous_end = 0;
    for (index, token) in tokens.iter().enumerate() {
        if token.span.source_id() != source.id()
            || token.span.start() < previous_end
            || token.span.end() > source.len()
            || (token.kind == TokenKind::Eof && index + 1 != tokens.len())
            || (token.kind != TokenKind::Eof && token.span.is_empty())
            || source.slice(token.span).is_err()
        {
            return false;
        }
        previous_end = token.span.end();
    }
    true
}

struct Parser<'a> {
    source: &'a Source,
    tokens: &'a [Token],
    cursor: usize,
    builder: AstBuilder,
    nodes: usize,
    depth: usize,
    diagnostics: Vec<Diagnostic>,
    failure: Option<ParseFailure>,
}

impl<'a> Parser<'a> {
    fn new(source: &'a Source, tokens: &'a [Token]) -> Self {
        Self {
            source,
            tokens,
            cursor: 0,
            builder: AstBuilder::new(source.id()),
            nodes: 0,
            depth: 0,
            diagnostics: Vec::new(),
            failure: None,
        }
    }

    fn run(mut self) -> ParseOutput {
        let mut saw_function = false;
        while !self.at(TokenKind::Eof) && self.failure.is_none() {
            let before = self.cursor;
            match self.current().kind {
                TokenKind::Keyword(Keyword::Const) if !saw_function => {
                    if let Some(item) = self.parse_constant() {
                        self.push_item(item);
                    }
                }
                TokenKind::Keyword(Keyword::Const) => {
                    let start = self.current().span;
                    self.unexpected(start, "SR-SYN-001");
                    self.bump();
                    self.synchronize_top();
                    let span = self.span(start.start(), self.previous_end());
                    if let Some(span) = span {
                        self.push_item(Item {
                            kind: ItemKind::Error,
                            span,
                        });
                    }
                }
                TokenKind::Keyword(Keyword::Fn) => {
                    saw_function = true;
                    if let Some(item) = self.parse_function() {
                        self.push_item(item);
                    }
                }
                _ => {
                    let start = self.current().span;
                    self.unexpected(start, "SR-SYN-001");
                    self.synchronize_top();
                    let end = self.previous_end().max(start.end());
                    if let Some(span) = self.span(start.start(), end) {
                        self.push_item(Item {
                            kind: ItemKind::Error,
                            span,
                        });
                    }
                }
            }
            if self.cursor == before && !self.at(TokenKind::Eof) {
                self.bump();
            }
        }

        if let Some(failure) = self.failure {
            return ParseOutput {
                tree: None,
                diagnostics: self.diagnostics,
                failure: Some(failure),
            };
        }
        let Some(program_span) = self.span(0, self.source.len()) else {
            return ParseOutput {
                tree: None,
                diagnostics: self.diagnostics,
                failure: Some(ParseFailure::AstInvariant),
            };
        };
        let tree = match self.builder.finish(program_span) {
            Ok(tree) => tree,
            Err(_) => {
                return ParseOutput {
                    tree: None,
                    diagnostics: self.diagnostics,
                    failure: Some(ParseFailure::AstInvariant),
                };
            }
        };
        ParseOutput {
            tree: Some(tree),
            diagnostics: self.diagnostics,
            failure: None,
        }
    }

    fn parse_constant(&mut self) -> Option<Item> {
        let keyword = self.bump();
        let start = keyword.span.start();
        let before_diagnostics = self.diagnostics.len();
        let name = self.parse_identifier("SR-SYN-001")?;
        self.expect(TokenKind::Colon, "SR-SYN-001");
        let ty = self.parse_type("SR-SYN-001")?;
        self.expect(TokenKind::Assign, "SR-SYN-001");
        let initializer = self.parse_expression();
        let semicolon = self.expect_semicolon("SR-SYN-003");
        if semicolon.is_none() && !self.at_keyword(Keyword::Fn) && !self.at_keyword(Keyword::Const)
        {
            self.synchronize_top();
        }
        if self.failure.is_some() {
            return None;
        }
        let end = semicolon.map_or_else(|| self.previous_end(), |token| token.span.end());
        let span = self.span(start, end.max(keyword.span.end()))?;
        let Some(initializer) = initializer else {
            return Some(Item {
                kind: ItemKind::Error,
                span,
            });
        };
        let declaration = ConstantDecl {
            name,
            ty,
            initializer,
            span,
        };
        let kind = if self.diagnostics.len() == before_diagnostics {
            ItemKind::Constant(declaration)
        } else {
            ItemKind::Error
        };
        Some(Item { kind, span })
    }

    fn parse_function(&mut self) -> Option<Item> {
        let keyword = self.bump();
        let start = keyword.span.start();
        let before_diagnostics = self.diagnostics.len();
        let name = self.parse_identifier("SR-SYN-002");
        self.expect(TokenKind::LParen, "SR-SYN-002");
        let parameters = self.parse_parameters();
        self.expect(TokenKind::RParen, "SR-SYN-002");
        self.expect(TokenKind::Arrow, "SR-SYN-002");
        let result = self.parse_type("SR-SYN-002");
        let invalid_header = self.diagnostics.len() != before_diagnostics;
        let body = self.parse_block("SR-SYN-004");
        if self.failure.is_some() {
            return None;
        }
        let end = body
            .and_then(|id| self.builder.block_span(id))
            .map_or_else(|| self.previous_end(), Span::end);
        let span = self.span(start, end.max(keyword.span.end()))?;
        let (Some(name), Some(parameters), Some(result), Some(body)) =
            (name, parameters, result, body)
        else {
            self.synchronize_top();
            return Some(Item {
                kind: ItemKind::Error,
                span: self
                    .span(start, self.previous_end().max(span.end()))
                    .unwrap_or(span),
            });
        };
        if invalid_header {
            return Some(Item {
                kind: ItemKind::Error,
                span,
            });
        }
        Some(Item {
            kind: ItemKind::Function(FunctionDecl {
                name,
                parameters,
                result,
                body,
                span,
            }),
            span,
        })
    }

    fn parse_parameters(&mut self) -> Option<Vec<Parameter>> {
        let mut parameters = Vec::new();
        if self.at(TokenKind::RParen) {
            return Some(parameters);
        }
        loop {
            if self.at(TokenKind::Eof) || self.failure.is_some() {
                return Some(parameters);
            }
            let before = self.cursor;
            let parameter_start = self.current().span.start();
            let before_diagnostics = self.diagnostics.len();
            let name = self.parse_identifier("SR-SYN-002");
            self.expect(TokenKind::Colon, "SR-SYN-002");
            let ty = self.parse_type("SR-SYN-002");
            let end = self.previous_end().max(parameter_start);
            if let (Some(name), Some(ty)) = (name, ty)
                && let Some(span) = self.span(parameter_start, end)
            {
                if parameters.try_reserve(1).is_err() {
                    self.failure = Some(ParseFailure::Allocation);
                    return None;
                }
                parameters.push(Parameter { name, ty, span });
            }
            if self.failure.is_some() {
                return None;
            }
            if self.diagnostics.len() != before_diagnostics {
                self.synchronize_parameter();
            }
            if self.at(TokenKind::RParen) || self.at(TokenKind::Eof) {
                return Some(parameters);
            }
            if self.at(TokenKind::Comma) {
                self.bump();
                if self.at(TokenKind::RParen) {
                    self.expected("SR-SYN-002");
                    return Some(parameters);
                }
            } else {
                self.expected("SR-SYN-002");
                self.synchronize_parameter();
                if self.at(TokenKind::Comma) {
                    self.bump();
                } else if self.at(TokenKind::RParen) || self.at(TokenKind::Eof) {
                    return Some(parameters);
                }
            }
            if self.cursor == before && !self.at(TokenKind::Eof) {
                self.bump();
            }
        }
    }

    fn parse_type(&mut self, rule: &'static str) -> Option<TypeRef> {
        let token = self.current();
        if let TokenKind::Type(primitive) = token.kind {
            self.bump();
            return Some(TypeRef {
                primitive,
                span: token.span,
            });
        }
        if token.kind == TokenKind::Eof {
            self.expected(rule);
        } else {
            self.unexpected(token.span, rule);
        }
        None
    }

    fn parse_identifier(&mut self, rule: &'static str) -> Option<Identifier> {
        let token = self.current();
        if token.kind == TokenKind::Identifier {
            self.bump();
            return Some(Identifier { span: token.span });
        }
        if token.kind == TokenKind::Eof {
            self.expected(rule);
        } else {
            self.unexpected(token.span, rule);
        }
        None
    }

    fn parse_block(&mut self, rule: &'static str) -> Option<BlockId> {
        if !self.enter_depth() {
            return None;
        }
        let result = self.parse_block_inner(rule);
        self.depth = self.depth.saturating_sub(1);
        result
    }

    fn parse_block_inner(&mut self, rule: &'static str) -> Option<BlockId> {
        if !self.at(TokenKind::LBrace) {
            self.unexpected(self.current().span, rule);
            return None;
        }
        let open = self.bump();
        let mut statements = Vec::new();
        while !self.at(TokenKind::RBrace) && !self.at(TokenKind::Eof) && self.failure.is_none() {
            let before = self.cursor;
            if let Some(statement) = self.parse_statement() {
                if statements.try_reserve(1).is_err() {
                    self.failure = Some(ParseFailure::Allocation);
                    return None;
                }
                statements.push(statement);
            }
            if self.cursor == before && !self.at(TokenKind::RBrace) && !self.at(TokenKind::Eof) {
                self.bump();
            }
        }
        if self.failure.is_some() {
            return None;
        }
        let end = if self.at(TokenKind::RBrace) {
            self.bump().span.end()
        } else {
            self.expected(rule);
            self.source.len()
        };
        let span = self.span(open.span.start(), end)?;
        self.add_block(Block { statements, span })
    }

    fn parse_statement(&mut self) -> Option<saenvar_ast::StmtId> {
        let token = self.current();
        match token.kind {
            TokenKind::Keyword(Keyword::Let) => self.parse_binding(false),
            TokenKind::Keyword(Keyword::Var) => self.parse_binding(true),
            TokenKind::Keyword(Keyword::Return) => self.parse_return(),
            TokenKind::Keyword(Keyword::If) => self.parse_if(),
            TokenKind::Keyword(Keyword::While) => self.parse_while(),
            TokenKind::Keyword(Keyword::Break) => self.parse_loop_transfer(true),
            TokenKind::Keyword(Keyword::Continue) => self.parse_loop_transfer(false),
            TokenKind::Identifier => match self.peek_kind(1) {
                Some(TokenKind::Assign) => self.parse_assignment(),
                Some(TokenKind::LParen) => self.parse_call_statement(),
                _ => self.parse_invalid_statement("SR-SYN-003"),
            },
            TokenKind::LBrace => self.parse_nested_block(),
            _ => self.parse_invalid_statement("SR-SYN-003"),
        }
    }

    fn parse_binding(&mut self, mutable: bool) -> Option<saenvar_ast::StmtId> {
        let keyword = self.bump();
        let start = keyword.span.start();
        let before_diagnostics = self.diagnostics.len();
        let name = self.parse_identifier("SR-SYN-005");
        let annotation = if self.at(TokenKind::Colon) {
            self.bump();
            self.parse_type("SR-SYN-005")
        } else {
            None
        };
        let assignment = self.expect(TokenKind::Assign, "SR-SYN-005");
        let initializer = if self.at_any(&[TokenKind::Semicolon, TokenKind::RBrace, TokenKind::Eof])
        {
            if assignment.is_some() {
                self.expected("SR-SYN-005");
            }
            None
        } else {
            self.parse_expression()
        };
        let semicolon = self.expect_semicolon("SR-SYN-003");
        if semicolon.is_none() {
            self.synchronize_statement();
        }
        let end = semicolon.map_or_else(|| self.previous_end(), |token| token.span.end());
        let span = self.span(start, end.max(keyword.span.end()))?;
        if self.failure.is_some() {
            return None;
        }
        if self.diagnostics.len() != before_diagnostics {
            return self.add_statement(Statement {
                kind: StatementKind::Error,
                span,
            });
        }
        let (Some(name), Some(initializer)) = (name, initializer) else {
            return self.add_statement(Statement {
                kind: StatementKind::Error,
                span,
            });
        };
        self.add_statement(Statement {
            kind: StatementKind::Binding {
                mutable,
                name,
                annotation,
                initializer,
            },
            span,
        })
    }

    fn parse_assignment(&mut self) -> Option<saenvar_ast::StmtId> {
        let name = self.bump();
        let start = name.span.start();
        let target = Identifier { span: name.span };
        self.bump(); // `=` was selected by statement lookahead.
        let before_diagnostics = self.diagnostics.len();
        let value = if self.at_any(&[TokenKind::Semicolon, TokenKind::RBrace, TokenKind::Eof]) {
            self.expected("SR-SYN-003");
            None
        } else {
            self.parse_expression()
        };
        let semicolon = self.expect_semicolon("SR-SYN-003");
        if semicolon.is_none() {
            self.synchronize_statement();
        }
        let end = semicolon.map_or_else(|| self.previous_end(), |token| token.span.end());
        let span = self.span(start, end.max(name.span.end()))?;
        if self.failure.is_some() {
            return None;
        }
        if self.diagnostics.len() != before_diagnostics {
            return self.add_statement(Statement {
                kind: StatementKind::Error,
                span,
            });
        }
        let Some(value) = value else {
            return self.add_statement(Statement {
                kind: StatementKind::Error,
                span,
            });
        };
        self.add_statement(Statement {
            kind: StatementKind::Assignment { target, value },
            span,
        })
    }

    fn parse_call_statement(&mut self) -> Option<saenvar_ast::StmtId> {
        let before_diagnostics = self.diagnostics.len();
        let call = self.parse_call_expression();
        let start = call
            .and_then(|id| self.builder.expression_span(id))
            .map_or_else(|| self.current().span.start(), Span::start);
        let semicolon = self.expect_semicolon("SR-SYN-003");
        if semicolon.is_none() {
            self.synchronize_statement();
        }
        let end = semicolon.map_or_else(|| self.previous_end(), |token| token.span.end());
        let span = self.span(start, end.max(start))?;
        if self.failure.is_some() || self.diagnostics.len() != before_diagnostics {
            return self.add_statement(Statement {
                kind: StatementKind::Error,
                span,
            });
        }
        let Some(call) = call else {
            return self.add_statement(Statement {
                kind: StatementKind::Error,
                span,
            });
        };
        self.add_statement(Statement {
            kind: StatementKind::Call(call),
            span,
        })
    }

    fn parse_return(&mut self) -> Option<saenvar_ast::StmtId> {
        let keyword = self.bump();
        let start = keyword.span.start();
        let before_diagnostics = self.diagnostics.len();
        let value = if self.at_any(&[TokenKind::Semicolon, TokenKind::RBrace, TokenKind::Eof]) {
            None
        } else {
            self.parse_expression()
        };
        let semicolon = self.expect_semicolon("SR-SYN-003");
        if semicolon.is_none() {
            self.synchronize_statement();
        }
        let end = semicolon.map_or_else(|| self.previous_end(), |token| token.span.end());
        let span = self.span(start, end.max(keyword.span.end()))?;
        if self.failure.is_some() {
            return None;
        }
        if self.diagnostics.len() != before_diagnostics {
            return self.add_statement(Statement {
                kind: StatementKind::Error,
                span,
            });
        }
        self.add_statement(Statement {
            kind: StatementKind::Return(value),
            span,
        })
    }

    fn parse_if(&mut self) -> Option<saenvar_ast::StmtId> {
        let keyword = self.bump();
        let start = keyword.span.start();
        let condition = self.parse_expression();
        let then_block = self.parse_block("SR-SYN-006");
        let had_else = self.at_keyword(Keyword::Else);
        let else_block = if had_else {
            self.bump();
            self.parse_block("SR-SYN-006")
        } else {
            None
        };
        let end = else_block
            .or(then_block)
            .and_then(|id| self.builder.block_span(id))
            .map_or_else(|| self.previous_end(), Span::end);
        let span = self.span(start, end.max(keyword.span.end()))?;
        if self.failure.is_some() {
            return None;
        }
        let (Some(condition), Some(then_block)) = (condition, then_block) else {
            return self.add_statement(Statement {
                kind: StatementKind::Error,
                span,
            });
        };
        if had_else && else_block.is_none() {
            return self.add_statement(Statement {
                kind: StatementKind::Error,
                span,
            });
        }
        self.add_statement(Statement {
            kind: StatementKind::If {
                condition,
                then_block,
                else_block,
            },
            span,
        })
    }

    fn parse_while(&mut self) -> Option<saenvar_ast::StmtId> {
        let keyword = self.bump();
        let start = keyword.span.start();
        let condition = self.parse_expression();
        let body = self.parse_block("SR-SYN-006");
        let end = body
            .and_then(|id| self.builder.block_span(id))
            .map_or_else(|| self.previous_end(), Span::end);
        let span = self.span(start, end.max(keyword.span.end()))?;
        if self.failure.is_some() {
            return None;
        }
        let (Some(condition), Some(body)) = (condition, body) else {
            return self.add_statement(Statement {
                kind: StatementKind::Error,
                span,
            });
        };
        self.add_statement(Statement {
            kind: StatementKind::While { condition, body },
            span,
        })
    }

    fn parse_loop_transfer(&mut self, is_break: bool) -> Option<saenvar_ast::StmtId> {
        let keyword = self.bump();
        let before_diagnostics = self.diagnostics.len();
        let semicolon = self.expect_semicolon("SR-SYN-007");
        if semicolon.is_none() {
            self.synchronize_statement();
        }
        let end = semicolon.map_or_else(|| self.previous_end(), |token| token.span.end());
        let span = self.span(keyword.span.start(), end.max(keyword.span.end()))?;
        if self.failure.is_some() || self.diagnostics.len() != before_diagnostics {
            return self.add_statement(Statement {
                kind: StatementKind::Error,
                span,
            });
        }
        self.add_statement(Statement {
            kind: if is_break {
                StatementKind::Break
            } else {
                StatementKind::Continue
            },
            span,
        })
    }

    fn parse_nested_block(&mut self) -> Option<saenvar_ast::StmtId> {
        let block = self.parse_block("SR-SYN-004")?;
        let span = self.builder.block_span(block)?;
        self.add_statement(Statement {
            kind: StatementKind::Block(block),
            span,
        })
    }

    fn parse_invalid_statement(&mut self, rule: &'static str) -> Option<saenvar_ast::StmtId> {
        let start = self.current().span.start();
        self.unexpected(self.current().span, rule);
        self.synchronize_statement();
        let end = self.previous_end().max(start);
        let span = self.span(start, end)?;
        self.add_statement(Statement {
            kind: StatementKind::Error,
            span,
        })
    }

    fn parse_expression(&mut self) -> Option<ExprId> {
        if !self.enter_depth() {
            return None;
        }
        let expression = self.parse_logical_or();
        self.depth = self.depth.saturating_sub(1);
        expression
    }

    fn parse_logical_or(&mut self) -> Option<ExprId> {
        self.parse_binary_chain(Self::parse_logical_and, map_or, "SR-SYN-008")
    }

    fn parse_logical_and(&mut self) -> Option<ExprId> {
        self.parse_binary_chain(Self::parse_equality, map_and, "SR-SYN-008")
    }

    fn parse_equality(&mut self) -> Option<ExprId> {
        self.parse_single_binary(Self::parse_comparison, map_equality, "SR-SYN-008")
    }

    fn parse_comparison(&mut self) -> Option<ExprId> {
        self.parse_single_binary(Self::parse_additive, map_comparison, "SR-SYN-008")
    }

    fn parse_additive(&mut self) -> Option<ExprId> {
        self.parse_binary_chain(Self::parse_multiplicative, map_additive, "SR-SYN-008")
    }

    fn parse_multiplicative(&mut self) -> Option<ExprId> {
        self.parse_binary_chain(Self::parse_unary, map_multiplicative, "SR-SYN-008")
    }

    fn parse_binary_chain(
        &mut self,
        operand: fn(&mut Self) -> Option<ExprId>,
        map: fn(TokenKind) -> Option<BinaryOperator>,
        rule: &'static str,
    ) -> Option<ExprId> {
        let mut left = operand(self)?;
        while let Some(operator) = map(self.current().kind) {
            let operator_token = self.bump();
            let right = operand(self);
            if self.failure.is_some() {
                return None;
            }
            let Some(right) = right else {
                let left_span = self.expr_span(left)?;
                let span = self.span(left_span.start(), operator_token.span.end())?;
                left = self.add_expression(Expression {
                    kind: ExpressionKind::Error,
                    span,
                })?;
                break;
            };
            let left_span = self.expr_span(left)?;
            let right_span = self.expr_span(right)?;
            let span = self.span(left_span.start(), right_span.end())?;
            left = self.add_expression(Expression {
                kind: ExpressionKind::Binary {
                    operator,
                    left,
                    right,
                },
                span,
            })?;
        }
        let _ = rule;
        Some(left)
    }

    fn parse_single_binary(
        &mut self,
        operand: fn(&mut Self) -> Option<ExprId>,
        map: fn(TokenKind) -> Option<BinaryOperator>,
        rule: &'static str,
    ) -> Option<ExprId> {
        let mut left = operand(self)?;
        let Some(operator) = map(self.current().kind) else {
            return Some(left);
        };
        let operator_token = self.bump();
        let right = operand(self);
        if self.failure.is_some() {
            return None;
        }
        let Some(right) = right else {
            let left_span = self.expr_span(left)?;
            let span = self.span(left_span.start(), operator_token.span.end())?;
            return self.add_expression(Expression {
                kind: ExpressionKind::Error,
                span,
            });
        };
        let left_span = self.expr_span(left)?;
        let right_span = self.expr_span(right)?;
        let mut end = right_span.end();
        let binary_span = self.span(left_span.start(), end)?;
        left = self.add_expression(Expression {
            kind: ExpressionKind::Binary {
                operator,
                left,
                right,
            },
            span: binary_span,
        })?;
        if map(self.current().kind).is_some() {
            self.unexpected(self.current().span, rule);
            while map(self.current().kind).is_some() && self.failure.is_none() {
                self.bump();
                if let Some(extra) = operand(self) {
                    end = self.expr_span(extra)?.end();
                } else if self.at_any(&[
                    TokenKind::Semicolon,
                    TokenKind::RParen,
                    TokenKind::RBrace,
                    TokenKind::Comma,
                    TokenKind::Eof,
                ]) {
                    break;
                }
            }
            if self.failure.is_some() {
                return None;
            }
            let first_span = self.expr_span(left)?;
            let span = self.span(first_span.start(), end.max(first_span.end()))?;
            left = self.add_expression(Expression {
                kind: ExpressionKind::Error,
                span,
            })?;
        }
        Some(left)
    }

    fn parse_unary(&mut self) -> Option<ExprId> {
        let mut prefixes = Vec::new();
        while matches!(self.current().kind, TokenKind::Bang | TokenKind::Minus) {
            if prefixes.len() >= MAX_PARSE_DEPTH {
                self.failure = Some(ParseFailure::NestingLimit);
                return None;
            }
            if prefixes.try_reserve(1).is_err() {
                self.failure = Some(ParseFailure::Allocation);
                return None;
            }
            let token = self.bump();
            let operator = if token.kind == TokenKind::Bang {
                UnaryOperator::Not
            } else {
                UnaryOperator::Negate
            };
            prefixes.push((operator, token.span));
        }
        let mut expression = self.parse_primary()?;
        for (operator, token_span) in prefixes.into_iter().rev() {
            let inner = self.expr_span(expression)?;
            let span = self.span(token_span.start(), inner.end())?;
            expression = self.add_expression(Expression {
                kind: ExpressionKind::Unary {
                    operator,
                    operand: expression,
                },
                span,
            })?;
        }
        Some(expression)
    }

    fn parse_primary(&mut self) -> Option<ExprId> {
        let token = self.current();
        match token.kind {
            TokenKind::IntegerLiteral => {
                self.bump();
                self.add_expression(Expression {
                    kind: ExpressionKind::IntegerLiteral,
                    span: token.span,
                })
            }
            TokenKind::BooleanLiteral(value) => {
                self.bump();
                self.add_expression(Expression {
                    kind: ExpressionKind::BooleanLiteral(value),
                    span: token.span,
                })
            }
            TokenKind::Identifier => {
                if self.peek_kind(1) == Some(TokenKind::LParen) {
                    self.parse_call_expression()
                } else {
                    self.bump();
                    self.add_expression(Expression {
                        kind: ExpressionKind::Name(Identifier { span: token.span }),
                        span: token.span,
                    })
                }
            }
            TokenKind::LParen => self.parse_parenthesized(),
            TokenKind::Eof
            | TokenKind::RParen
            | TokenKind::RBrace
            | TokenKind::Semicolon
            | TokenKind::Comma
            | TokenKind::Assign
            | TokenKind::LBrace => {
                self.expected("SR-SYN-008");
                None
            }
            _ => {
                self.unexpected(token.span, "SR-SYN-008");
                self.bump();
                self.add_expression(Expression {
                    kind: ExpressionKind::Error,
                    span: token.span,
                })
            }
        }
    }

    fn parse_parenthesized(&mut self) -> Option<ExprId> {
        let open = self.bump();
        if self.at(TokenKind::RParen) {
            let close = self.bump();
            let span = self.span(open.span.start(), close.span.end())?;
            return self.add_expression(Expression {
                kind: ExpressionKind::UnitLiteral,
                span,
            });
        }
        let inner = self.parse_expression();
        if self.failure.is_some() {
            return None;
        }
        let close = self.expect(TokenKind::RParen, "SR-SYN-008");
        let end = close.map_or_else(|| self.previous_end(), |token| token.span.end());
        let inner = inner?;
        let span = self.span(open.span.start(), end.max(open.span.end()))?;
        self.add_expression(Expression {
            kind: ExpressionKind::Group(inner),
            span,
        })
    }

    fn parse_call_expression(&mut self) -> Option<ExprId> {
        let name = self.current();
        if name.kind != TokenKind::Identifier {
            self.unexpected(name.span, "SR-SYN-008");
            return None;
        }
        self.bump();
        if !self.at(TokenKind::LParen) {
            self.expected("SR-SYN-008");
            return None;
        }
        let open = self.bump();
        let arguments = self.parse_arguments();
        if self.failure.is_some() {
            return None;
        }
        let close = self.expect(TokenKind::RParen, "SR-SYN-008");
        let end = close.map_or_else(|| self.previous_end(), |token| token.span.end());
        let span = self.span(name.span.start(), end.max(open.span.end()))?;
        let arguments = arguments.unwrap_or_default();
        self.add_expression(Expression {
            kind: ExpressionKind::Call {
                callee: Identifier { span: name.span },
                arguments,
            },
            span,
        })
    }

    fn parse_arguments(&mut self) -> Option<Vec<ExprId>> {
        let mut arguments = Vec::new();
        if self.at(TokenKind::RParen) {
            return Some(arguments);
        }
        loop {
            if self.failure.is_some() || self.at(TokenKind::Eof) {
                return Some(arguments);
            }
            let before = self.cursor;
            let argument = self.parse_expression();
            if let Some(argument) = argument {
                if arguments.try_reserve(1).is_err() {
                    self.failure = Some(ParseFailure::Allocation);
                    return None;
                }
                arguments.push(argument);
            }
            if self.failure.is_some() {
                return None;
            }
            if self.at(TokenKind::RParen) || self.at(TokenKind::Eof) {
                return Some(arguments);
            }
            if self.at(TokenKind::Comma) {
                self.bump();
                if self.at(TokenKind::RParen) {
                    self.expected("SR-SYN-008");
                    return Some(arguments);
                }
            } else {
                self.expected("SR-SYN-008");
                self.synchronize_argument();
                if self.at(TokenKind::Comma) {
                    self.bump();
                } else if self.at(TokenKind::RParen) || self.at(TokenKind::Eof) {
                    return Some(arguments);
                }
            }
            if self.cursor == before && !self.at(TokenKind::Eof) {
                self.bump();
            }
        }
    }

    fn expect_semicolon(&mut self, rule: &'static str) -> Option<Token> {
        if self.at(TokenKind::Semicolon) {
            return Some(self.bump());
        }
        self.expected(rule);
        None
    }

    fn expect(&mut self, kind: TokenKind, rule: &'static str) -> Option<Token> {
        if self.at(kind) {
            Some(self.bump())
        } else {
            self.expected(rule);
            None
        }
    }

    fn synchronize_statement(&mut self) {
        while !self.at_any(&[TokenKind::Semicolon, TokenKind::RBrace, TokenKind::Eof]) {
            self.bump();
        }
        if self.at(TokenKind::Semicolon) {
            self.bump();
        }
    }

    fn synchronize_parameter(&mut self) {
        while !self.at_any(&[TokenKind::Comma, TokenKind::RParen, TokenKind::Eof]) {
            self.bump();
        }
    }

    fn synchronize_argument(&mut self) {
        while !self.at_any(&[TokenKind::Comma, TokenKind::RParen, TokenKind::Eof]) {
            self.bump();
        }
    }

    fn synchronize_top(&mut self) {
        if self.at_keyword(Keyword::Fn) || self.at_keyword(Keyword::Const) {
            return;
        }
        let mut consumed = false;
        let mut brace_depth = 0_usize;
        while !self.at(TokenKind::Eof) {
            if consumed
                && brace_depth == 0
                && (self.at_keyword(Keyword::Fn) || self.at_keyword(Keyword::Const))
            {
                break;
            }
            let token = self.bump();
            consumed = true;
            match token.kind {
                TokenKind::LBrace => brace_depth = brace_depth.saturating_add(1),
                TokenKind::RBrace if brace_depth > 0 => {
                    brace_depth -= 1;
                    if brace_depth == 0 {
                        break;
                    }
                }
                TokenKind::Semicolon if brace_depth == 0 => break,
                _ => {}
            }
        }
    }

    fn expected(&mut self, rule: &'static str) {
        let point = self.current().span.start();
        if let Some(span) = self.span(point, point) {
            self.emit(
                DiagnosticCode::ExpectedParserConstruct,
                "expected token or syntax construct",
                span,
                rule,
            );
        }
    }

    fn unexpected(&mut self, span: Span, rule: &'static str) {
        self.emit(
            DiagnosticCode::UnexpectedParserSequence,
            "token sequence does not match the approved syntax grammar",
            span,
            rule,
        );
    }

    fn emit(
        &mut self,
        code: DiagnosticCode,
        message: &'static str,
        span: Span,
        rule: &'static str,
    ) {
        if self.diagnostics.len() >= MAX_PARSE_DIAGNOSTICS {
            self.failure = Some(ParseFailure::DiagnosticLimit);
            return;
        }
        if self.diagnostics.try_reserve(1).is_err() {
            self.failure = Some(ParseFailure::Allocation);
            return;
        }
        self.diagnostics
            .push(Diagnostic::error(code, message, span, rule));
    }

    fn enter_depth(&mut self) -> bool {
        if self.depth >= MAX_PARSE_DEPTH {
            self.failure = Some(ParseFailure::NestingLimit);
            false
        } else {
            self.depth += 1;
            true
        }
    }

    fn add_item(&mut self, item: Item) {
        if !self.reserve_node() {
            return;
        }
        if self.builder.push_item(item).is_err() {
            self.failure = Some(ParseFailure::Allocation);
        }
    }

    fn push_item(&mut self, item: Item) {
        self.add_item(item);
    }

    fn add_block(&mut self, block: Block) -> Option<BlockId> {
        if !self.reserve_node() {
            return None;
        }
        match self.builder.push_block(block) {
            Ok(id) => Some(id),
            Err(AstBuildError::Allocation) => {
                self.failure = Some(ParseFailure::Allocation);
                None
            }
            Err(AstBuildError::WrongSource { .. }) => {
                self.failure = Some(ParseFailure::AstInvariant);
                None
            }
        }
    }

    fn add_statement(&mut self, statement: Statement) -> Option<saenvar_ast::StmtId> {
        if !self.reserve_node() {
            return None;
        }
        match self.builder.push_statement(statement) {
            Ok(id) => Some(id),
            Err(AstBuildError::Allocation) => {
                self.failure = Some(ParseFailure::Allocation);
                None
            }
            Err(AstBuildError::WrongSource { .. }) => {
                self.failure = Some(ParseFailure::AstInvariant);
                None
            }
        }
    }

    fn add_expression(&mut self, expression: Expression) -> Option<ExprId> {
        if !self.reserve_node() {
            return None;
        }
        match self.builder.push_expression(expression) {
            Ok(id) => Some(id),
            Err(AstBuildError::Allocation) => {
                self.failure = Some(ParseFailure::Allocation);
                None
            }
            Err(AstBuildError::WrongSource { .. }) => {
                self.failure = Some(ParseFailure::AstInvariant);
                None
            }
        }
    }

    fn reserve_node(&mut self) -> bool {
        if self.nodes >= MAX_AST_NODES {
            self.failure = Some(ParseFailure::NodeLimit);
            false
        } else {
            self.nodes += 1;
            true
        }
    }

    fn expr_span(&mut self, id: ExprId) -> Option<Span> {
        let span = self.builder.expression_span(id);
        if span.is_none() {
            self.failure = Some(ParseFailure::AstInvariant);
        }
        span
    }

    fn span(&mut self, start: usize, end: usize) -> Option<Span> {
        match self.source.span(start, end) {
            Ok(span) => Some(span),
            Err(_) => {
                self.failure = Some(ParseFailure::AstInvariant);
                None
            }
        }
    }

    fn previous_end(&self) -> usize {
        self.cursor
            .checked_sub(1)
            .and_then(|index| self.tokens.get(index))
            .map_or(self.current().span.start(), |token| token.span.end())
    }

    fn current(&self) -> Token {
        self.tokens
            .get(self.cursor)
            .copied()
            .or_else(|| self.tokens.last().copied())
            .unwrap_or_else(|| Token::new(TokenKind::Eof, self.source.eof_span()))
    }

    fn peek_kind(&self, distance: usize) -> Option<TokenKind> {
        self.cursor
            .checked_add(distance)
            .and_then(|index| self.tokens.get(index))
            .map(|token| token.kind)
    }

    fn at(&self, kind: TokenKind) -> bool {
        self.current().kind == kind
    }

    fn at_any(&self, kinds: &[TokenKind]) -> bool {
        kinds.contains(&self.current().kind)
    }

    fn at_keyword(&self, keyword: Keyword) -> bool {
        self.current().kind == TokenKind::Keyword(keyword)
    }

    fn bump(&mut self) -> Token {
        let token = self.current();
        if token.kind != TokenKind::Eof && self.cursor + 1 < self.tokens.len() {
            self.cursor += 1;
        }
        token
    }
}

fn map_or(kind: TokenKind) -> Option<BinaryOperator> {
    (kind == TokenKind::OrOr).then_some(BinaryOperator::Or)
}

fn map_and(kind: TokenKind) -> Option<BinaryOperator> {
    (kind == TokenKind::AndAnd).then_some(BinaryOperator::And)
}

fn map_equality(kind: TokenKind) -> Option<BinaryOperator> {
    match kind {
        TokenKind::EqualEqual => Some(BinaryOperator::Equal),
        TokenKind::BangEqual => Some(BinaryOperator::NotEqual),
        _ => None,
    }
}

fn map_comparison(kind: TokenKind) -> Option<BinaryOperator> {
    match kind {
        TokenKind::Less => Some(BinaryOperator::Less),
        TokenKind::LessEqual => Some(BinaryOperator::LessEqual),
        TokenKind::Greater => Some(BinaryOperator::Greater),
        TokenKind::GreaterEqual => Some(BinaryOperator::GreaterEqual),
        _ => None,
    }
}

fn map_additive(kind: TokenKind) -> Option<BinaryOperator> {
    match kind {
        TokenKind::Plus => Some(BinaryOperator::Add),
        TokenKind::Minus => Some(BinaryOperator::Subtract),
        _ => None,
    }
}

fn map_multiplicative(kind: TokenKind) -> Option<BinaryOperator> {
    match kind {
        TokenKind::Star => Some(BinaryOperator::Multiply),
        TokenKind::Slash => Some(BinaryOperator::Divide),
        TokenKind::Percent => Some(BinaryOperator::Remainder),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{ParseFailure, parse};
    use saenvar_lexer::{Source, Token, TokenKind, tokenize};

    fn parse_text(text: &str) -> super::ParseOutput {
        let source = Source::from_bytes("test", text.as_bytes().to_vec()).expect("source");
        let lexed = tokenize(&source);
        parse(&source, &lexed.tokens)
    }

    #[test]
    fn empty_source_has_empty_program() {
        let output = parse_text("");
        assert!(output.failure.is_none());
        assert!(output.diagnostics.is_empty());
        assert!(
            output
                .tree
                .as_ref()
                .is_some_and(|tree| tree.items().is_empty())
        );
    }

    #[test]
    fn parser_rejects_token_stream_from_another_source() {
        let first = Source::from_bytes("first", b"".to_vec()).expect("source");
        let second = Source::from_bytes("second", b"".to_vec()).expect("source");
        let lexed = tokenize(&first);
        let output = parse(&second, &lexed.tokens);
        assert_eq!(output.failure, Some(ParseFailure::InvalidTokenStream));
    }

    #[test]
    fn parser_rejects_missing_eof_without_panicking() {
        let source = Source::from_bytes("test", b"".to_vec()).expect("source");
        let output = parse(&source, &[]);
        assert_eq!(output.failure, Some(ParseFailure::InvalidTokenStream));
    }

    #[test]
    fn parser_rejects_token_span_inside_a_multibyte_scalar() {
        let source = Source::from_bytes("test", "é".as_bytes().to_vec()).expect("source");
        let split = source.span(1, 2).expect("bounded span");
        let tokens = [
            Token::new(TokenKind::Identifier, split),
            Token::new(TokenKind::Eof, source.eof_span()),
        ];
        let output = parse(&source, &tokens);
        assert_eq!(output.failure, Some(ParseFailure::InvalidTokenStream));
    }

    #[test]
    fn source_error_is_distinct_from_syntax_diagnostics() {
        let source = Source::from_bytes("bad", vec![0xff]).expect("source");
        let token = Token::new(TokenKind::Eof, source.eof_span());
        let output = parse(&source, &[token]);
        assert_eq!(output.failure, Some(ParseFailure::InvalidSource));
        assert!(output.diagnostics.is_empty());
    }

    #[test]
    fn token_limit_is_distinct_from_syntax_errors() {
        let source = Source::from_bytes("test", Vec::new()).expect("source");
        let eof = Token::new(TokenKind::Eof, source.eof_span());
        let tokens = vec![eof; super::MAX_PARSE_TOKENS + 1];
        let output = parse(&source, &tokens);
        assert_eq!(output.failure, Some(ParseFailure::TokenLimit));
        assert!(output.diagnostics.is_empty());
    }
}
