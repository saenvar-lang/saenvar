//! Links semantic symbols to their originating AST declaration.

use saenvar_ast::StmtId;

/// AST origin retained by a symbol record.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DeclarationNode {
    Constant {
        item_index: usize,
    },
    Function {
        item_index: usize,
    },
    Parameter {
        function_item_index: usize,
        parameter_index: usize,
    },
    LocalBinding {
        statement: StmtId,
    },
}
