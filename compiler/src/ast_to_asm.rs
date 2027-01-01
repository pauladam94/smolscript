use crate::{
    asm::ASM,
    ast::{AST, ExprId},
};
use alloc::{string::String, vec::Vec};

#[derive(Debug, Clone)]
pub struct ASTToASM<'a, 'src> {
    ast: &'a AST<'src>,
    program: ASM,
}

#[derive(Default, Debug, Clone)]
pub struct CProgram {
    proc: Vec<String>,
}

impl<'a, 'src> ASTToASM<'a, 'src> {
    pub fn new(ast: &'a AST<'src>) -> Self {
        Self {
            ast,
            program: ASM::new(),
        }
    }
}
impl ASTToASM<'_, '_> {
    pub fn to_asm(&mut self, id: ExprId) -> usize {
        use crate::ast::ExprNode::*;
        match self.ast.exprs[id] {
            Decl {
                name,
                args,
                return_type,
                expr,
            } => todo!(),
            Var => todo!(),
            Seq { fst, snd } => todo!(),
            Array { head, tail } => todo!(),
            Tuple { head, tail } => todo!(),
            FieldAccess { body, field } => todo!(),
            Index { body, index } => todo!(),
            MethodCall {
                index,
                method,
                args,
            } => todo!(),
            APICall { name, args } => todo!(),
            FunCall { name, args } => todo!(),
            Let { var, t, expr } => todo!(),
            Assign { index, expr } => todo!(),
            While { cond, body } => todo!(),
            If { cond, yes, no } => todo!(),
            Text => todo!(),
            Const(constant) => todo!(),
            BinaryOp { lhs, op, rhs } => todo!(),
            UnaryOp { lhs, op } => todo!(),
            TypeInfo { expr, t } => todo!(),
            EmptyTuple => todo!(),
            EmptyVec => todo!(),
            Unknown => todo!(),
        }
    }
}
