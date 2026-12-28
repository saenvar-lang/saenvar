#![forbid(unsafe_code)]

//! Source-backed, syntax-only Core 0.1 abstract syntax tree.

use saenvar_lexer::{PrimitiveType, SourceId, Span};

/// Stable index into a [`SyntaxTree`] expression arena.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct ExprId(usize);

impl ExprId {
    /// Zero-based arena index.
    #[must_use]
    pub const fn index(self) -> usize {
        self.0
    }
}

/// Stable index into a [`SyntaxTree`] statement arena.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct StmtId(usize);

impl StmtId {
    /// Zero-based arena index.
    #[must_use]
    pub const fn index(self) -> usize {
        self.0
    }
}

/// Stable index into a [`SyntaxTree`] block arena.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct BlockId(usize);

impl BlockId {
    /// Zero-based arena index.
    #[must_use]
    pub const fn index(self) -> usize {
        self.0
    }
}

/// Name represented by its source span; spelling remains in the source buffer.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Identifier {
    /// Exact identifier token span.
    pub span: Span,
}

/// Explicit primitive type syntax.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TypeRef {
    /// Lexical primitive type classification.
    pub primitive: PrimitiveType,
    /// Exact type token span.
    pub span: Span,
}

/// One source unit after syntactic parsing, including recoverable error nodes.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SyntaxTree {
    source_id: SourceId,
    span: Span,
    items: Vec<Item>,
    blocks: Vec<Block>,
    statements: Vec<Statement>,
    expressions: Vec<Expression>,
}

impl SyntaxTree {
    /// Source identity shared by every node in the tree.
    #[must_use]
    pub const fn source_id(&self) -> SourceId {
        self.source_id
    }

    /// Full source-unit span; empty input has a zero-width EOF span.
    #[must_use]
    pub const fn span(&self) -> Span {
        self.span
    }

    /// Ordered top-level items.
    #[must_use]
    pub fn items(&self) -> &[Item] {
        &self.items
    }

    /// Iterates over every block arena entry together with its tree-local ID.
    pub fn blocks(&self) -> impl ExactSizeIterator<Item = (BlockId, &Block)> {
        self.blocks
            .iter()
            .enumerate()
            .map(|(index, block)| (BlockId(index), block))
    }

    /// Iterates over every statement arena entry together with its tree-local ID.
    pub fn statements(&self) -> impl ExactSizeIterator<Item = (StmtId, &Statement)> {
        self.statements
            .iter()
            .enumerate()
            .map(|(index, statement)| (StmtId(index), statement))
    }

    /// Iterates over every expression arena entry together with its tree-local ID.
    pub fn expressions(&self) -> impl ExactSizeIterator<Item = (ExprId, &Expression)> {
        self.expressions
            .iter()
            .enumerate()
            .map(|(index, expression)| (ExprId(index), expression))
    }

    /// Returns a block if the ID belongs to this tree.
    #[must_use]
    pub fn block(&self, id: BlockId) -> Option<&Block> {
        self.blocks.get(id.0)
    }

    /// Returns a statement if the ID belongs to this tree.
    #[must_use]
    pub fn statement(&self, id: StmtId) -> Option<&Statement> {
        self.statements.get(id.0)
    }

    /// Returns an expression if the ID belongs to this tree.
    #[must_use]
    pub fn expression(&self, id: ExprId) -> Option<&Expression> {
        self.expressions.get(id.0)
    }

    /// Number of blocks in the flat arena.
    #[must_use]
    pub fn block_count(&self) -> usize {
        self.blocks.len()
    }

    /// Number of statements in the flat arena.
    #[must_use]
    pub fn statement_count(&self) -> usize {
        self.statements.len()
    }

    /// Number of expressions in the flat arena.
    #[must_use]
    pub fn expression_count(&self) -> usize {
        self.expressions.len()
    }
}

/// Failure while constructing a syntax tree.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AstBuildError {
    /// A node span belongs to a different source unit.
    WrongSource {
        expected: SourceId,
        actual: SourceId,
    },
    /// The allocator could not reserve room for another node.
    Allocation,
}

/// Fallible builder used by the parser to populate flat syntax arenas.
#[derive(Debug)]
pub struct AstBuilder {
    source_id: SourceId,
    items: Vec<Item>,
    blocks: Vec<Block>,
    statements: Vec<Statement>,
    expressions: Vec<Expression>,
}

impl AstBuilder {
    /// Creates an empty builder tied to one source identity.
    #[must_use]
    pub fn new(source_id: SourceId) -> Self {
        Self {
            source_id,
            items: Vec::new(),
            blocks: Vec::new(),
            statements: Vec::new(),
            expressions: Vec::new(),
        }
    }

    /// Adds an ordered top-level item.
    pub fn push_item(&mut self, item: Item) -> Result<(), AstBuildError> {
        self.check_span(item.span)?;
        self.items
            .try_reserve(1)
            .map_err(|_| AstBuildError::Allocation)?;
        self.items.push(item);
        Ok(())
    }

    /// Adds a block and returns its arena ID.
    pub fn push_block(&mut self, block: Block) -> Result<BlockId, AstBuildError> {
        self.check_span(block.span)?;
        self.blocks
            .try_reserve(1)
            .map_err(|_| AstBuildError::Allocation)?;
        let id = BlockId(self.blocks.len());
        self.blocks.push(block);
        Ok(id)
    }

    /// Adds a statement and returns its arena ID.
    pub fn push_statement(&mut self, statement: Statement) -> Result<StmtId, AstBuildError> {
        self.check_span(statement.span)?;
        self.statements
            .try_reserve(1)
            .map_err(|_| AstBuildError::Allocation)?;
        let id = StmtId(self.statements.len());
        self.statements.push(statement);
        Ok(id)
    }

    /// Adds an expression and returns its arena ID.
    pub fn push_expression(&mut self, expression: Expression) -> Result<ExprId, AstBuildError> {
        self.check_span(expression.span)?;
        self.expressions
            .try_reserve(1)
            .map_err(|_| AstBuildError::Allocation)?;
        let id = ExprId(self.expressions.len());
        self.expressions.push(expression);
        Ok(id)
    }

    /// Returns a node span while the builder is still being populated.
    #[must_use]
    pub fn expression_span(&self, id: ExprId) -> Option<Span> {
        self.expressions.get(id.0).map(|expression| expression.span)
    }

    /// Returns a block span while the builder is still being populated.
    #[must_use]
    pub fn block_span(&self, id: BlockId) -> Option<Span> {
        self.blocks.get(id.0).map(|block| block.span)
    }

    /// Finishes a tree using the given full source-unit span.
    pub fn finish(self, span: Span) -> Result<SyntaxTree, AstBuildError> {
        self.check_span(span)?;
        Ok(SyntaxTree {
            source_id: self.source_id,
            span,
            items: self.items,
            blocks: self.blocks,
            statements: self.statements,
            expressions: self.expressions,
        })
    }

    fn check_span(&self, span: Span) -> Result<(), AstBuildError> {
        if span.source_id() == self.source_id {
            Ok(())
        } else {
            Err(AstBuildError::WrongSource {
                expected: self.source_id,
                actual: span.source_id(),
            })
        }
    }
}

/// Top-level source item.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Item {
    /// Parsed declaration or a recovery placeholder.
    pub kind: ItemKind,
    /// Full declaration span.
    pub span: Span,
}

/// Top-level syntax forms.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ItemKind {
    /// Typed constant declaration.
    Constant(ConstantDecl),
    /// Function definition.
    Function(FunctionDecl),
    /// Malformed top-level input retained after recovery.
    Error,
}

/// Top-level constant declaration.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConstantDecl {
    /// Declared name.
    pub name: Identifier,
    /// Explicit type annotation.
    pub ty: TypeRef,
    /// Initializer expression.
    pub initializer: ExprId,
    /// Declaration span.
    pub span: Span,
}

/// Function definition.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FunctionDecl {
    /// Function name.
    pub name: Identifier,
    /// Typed parameters in source order.
    pub parameters: Vec<Parameter>,
    /// Explicit result type.
    pub result: TypeRef,
    /// Function body block.
    pub body: BlockId,
    /// Full function span.
    pub span: Span,
}

/// One typed function parameter.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Parameter {
    /// Parameter name.
    pub name: Identifier,
    /// Required type annotation.
    pub ty: TypeRef,
    /// Full parameter span.
    pub span: Span,
}

/// Brace-delimited block with statements in source order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Block {
    /// Statement IDs in this block.
    pub statements: Vec<StmtId>,
    /// Includes both braces when present.
    pub span: Span,
}

/// One block statement.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Statement {
    /// Statement form.
    pub kind: StatementKind,
    /// Full statement span, including its terminator when present.
    pub span: Span,
}

/// Syntax-only statement forms.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StatementKind {
    /// Initialized immutable or mutable local binding.
    Binding {
        /// `true` for `var`, `false` for `let`.
        mutable: bool,
        /// Declared local name.
        name: Identifier,
        /// Optional explicit type annotation.
        annotation: Option<TypeRef>,
        /// Required initializer.
        initializer: ExprId,
    },
    /// Assignment statement.
    Assignment { target: Identifier, value: ExprId },
    /// Direct function call used as a statement.
    Call(ExprId),
    /// Return with optional expression.
    Return(Option<ExprId>),
    /// Conditional statement.
    If {
        condition: ExprId,
        then_block: BlockId,
        else_block: Option<BlockId>,
    },
    /// While loop statement.
    While { condition: ExprId, body: BlockId },
    /// Loop transfer; loop-context validation is semantic and not performed here.
    Break,
    /// Loop transfer; loop-context validation is semantic and not performed here.
    Continue,
    /// Explicit nested block statement.
    Block(BlockId),
    /// Malformed statement retained after recovery.
    Error,
}

/// One expression arena node.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Expression {
    /// Expression form.
    pub kind: ExpressionKind,
    /// Full expression extent, including parentheses for a group node.
    pub span: Span,
}

/// Core 0.1 expression forms. Operators remain syntax and acquire no type/runtime meaning here.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ExpressionKind {
    /// Decimal integer spelling retained in source bytes.
    IntegerLiteral,
    /// Boolean literal value.
    BooleanLiteral(bool),
    /// Unit literal `()`.
    UnitLiteral,
    /// Name reference; name resolution is not performed.
    Name(Identifier),
    /// Direct named function call.
    Call {
        callee: Identifier,
        arguments: Vec<ExprId>,
    },
    /// Prefix operation.
    Unary {
        operator: UnaryOperator,
        operand: ExprId,
    },
    /// Binary operation.
    Binary {
        operator: BinaryOperator,
        left: ExprId,
        right: ExprId,
    },
    /// Parenthesized expression preserving written grouping.
    Group(ExprId),
    /// Malformed expression retained after recovery.
    Error,
}

/// Prefix operators in the approved grammar.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UnaryOperator {
    /// Boolean negation `!`.
    Not,
    /// Integer negation `-`.
    Negate,
}

/// Binary operators in the approved grammar.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BinaryOperator {
    /// Multiplication `*`.
    Multiply,
    /// Division `/`.
    Divide,
    /// Remainder `%`.
    Remainder,
    /// Addition `+`.
    Add,
    /// Subtraction `-`.
    Subtract,
    /// Less-than `<`.
    Less,
    /// Less-than-or-equal `<=`.
    LessEqual,
    /// Greater-than `>`.
    Greater,
    /// Greater-than-or-equal `>=`.
    GreaterEqual,
    /// Equality `==`.
    Equal,
    /// Inequality `!=`.
    NotEqual,
    /// Short-circuit conjunction `&&` (syntax only at this phase).
    And,
    /// Short-circuit disjunction `||` (syntax only at this phase).
    Or,
}
