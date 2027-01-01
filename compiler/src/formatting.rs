use crate::api::SmolAPI;
use crate::ast::{AST, Binary, Constant, ExprId, ExprNode, ExprView, Method, Unary};
use crate::ast::{TypeId, TypeView};
use crate::ast_interpreter::interpreter::{ASTInterpreter, Frame};
use crate::ast_interpreter::memory::Memory;
use crate::ast_interpreter::value::Value;
use crate::utils::annotate::annotate;
use crate::utils::pad::Pad;
use core::fmt::{Debug, Display, Formatter, Result, Write};
use itertools::Itertools;

impl Display for AST<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "{}", self.show(self.root))
    }
}

impl Display for ExprView<'_, '_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        use ExprNode::*;
        match self.ast.exprs[self.id] {
            Decl {
                name,
                args,
                return_type,
                expr,
                ..
            } => {
                write!(
                    f,
                    "fn {}{} -> {} {{",
                    self.ast.show(name),
                    self.ast.show(args),
                    self.ast.show_type(return_type),
                )?;
                write!(Pad { f }, "\n{}", self.ast.show(expr))?;
                write!(f, "\n}}")
            }
            Var => write!(f, "{}", self.ast.get_slice(self.id)),
            Seq { .. } => {
                let mut id = self.id;
                while let Seq { fst, snd, .. } = self.ast.exprs[id] {
                    write!(f, "{};\n", self.ast.show(fst))?;
                    id = snd;
                }
                write!(f, "{}", self.ast.show(id))?;
                Ok(())
            }
            Array { .. } => {
                let mut id = self.id;
                write!(f, "[")?;
                while let Array { head, tail, .. } = self.ast.exprs[id] {
                    write!(f, "{}", self.ast.show(head))?;
                    if self.ast.exprs[tail] != EmptyVec {
                        write!(f, ", ")?;
                    }
                    id = tail;
                }
                write!(f, "]")
            }
            Tuple { .. } => {
                let mut id = self.id;
                write!(f, "(")?;
                while let Tuple { head, tail, .. } = self.ast.exprs[id] {
                    write!(f, "{}", self.ast.show(head))?;
                    if self.ast.exprs[tail] != EmptyTuple {
                        write!(f, ", ")?;
                    }
                    id = tail;
                }
                write!(f, ")")
            }
            FieldAccess { body, field } => {
                write!(f, "{}.{}", self.ast.show(body), self.ast.show(field))
            }
            Index { body, index, .. } => {
                write!(f, "{}[{}]", self.ast.show(body), self.ast.show(index))
            }
            MethodCall {
                index,
                method,
                args,
                ..
            } => {
                write!(
                    f,
                    "{}.{method}({})",
                    self.ast.show(index),
                    self.ast.show(args)
                )
            }
            APICall { name, args } | FunCall { name, args } => {
                write!(f, "{}{}", self.ast.show(name), self.ast.show(args))
            }
            Let { var, t, expr, .. } => {
                write!(
                    f,
                    "let {} : {} = {}",
                    self.ast.show(var),
                    self.ast.show_type(t),
                    self.ast.show(expr),
                )
            }
            Assign { index, expr, .. } => {
                write!(f, "{} = {}", self.ast.show(index), self.ast.show(expr))
            }
            While { cond, body, .. } => {
                write!(f, "while ({}) {{", self.ast.show(cond))?;
                write!(Pad { f }, "\n{}", self.ast.show(body))?;
                write!(f, "\n}}")
            }
            If { cond, yes, no, .. } => {
                write!(f, "if ({}) {{", self.ast.show(cond))?;
                write!(Pad { f }, "\n{}", self.ast.show(yes))?;
                write!(f, "\n}} else {{")?;
                write!(Pad { f }, "\n{}", self.ast.show(no))?;
                write!(f, "\n}}")
            }
            Text => write!(f, "\"{}\"", self.ast.get_slice(self.id)),
            Const(value) => write!(f, "{value}"),
            BinaryOp { lhs, op, rhs, .. } => {
                write!(f, "({} {op} {})", self.ast.show(lhs), self.ast.show(rhs))
            }
            UnaryOp { lhs, op, .. } => {
                write!(f, "{op} {}", self.ast.show(lhs))
            }
            TypeInfo { expr, t, .. } => {
                write!(f, "{} : {}", self.ast.show(expr), self.ast.show_type(t))
            }
            EmptyVec => write!(f, "[]"),
            Unknown => write!(f, "?"),
            EmptyTuple => write!(f, "()"),
        }
    }
}

impl Display for TypeView<'_, '_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        use crate::ast::TypeNode;
        match self.ast.types[self.id] {
            TypeNode::U64 => write!(f, "u64"),
            TypeNode::U32 => write!(f, "u32"),
            TypeNode::U16 => write!(f, "u16"),
            TypeNode::U8 => write!(f, "u8"),
            TypeNode::Bool => write!(f, "bool"),
            TypeNode::Unit => write!(f, "()"),
            TypeNode::Array(id) => {
                write!(f, "[{}]", self.ast.show_type(id))
            }
            TypeNode::Tuple { .. } => {
                let mut id = self.id;
                write!(f, "(")?;
                while let TypeNode::Tuple { head, tail } = self.ast.types[id] {
                    write!(f, "{}", self.ast.show_type(head))?;
                    id = tail;
                }
                write!(f, ")")
            }
            TypeNode::Fun { args, return_type } => {
                write!(
                    f,
                    "{} -> {}",
                    self.ast.show_type(args),
                    self.ast.show_type(return_type)
                )
            }
            TypeNode::Unknown => write!(f, "?"),
            TypeNode::String => write!(f, "text"),
        }
    }
}

impl Display for Unary {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Unary::Not => write!(f, "not"),
        }
    }
}
impl Display for Binary {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Binary::Add => write!(f, "+"),
            Binary::Sub => write!(f, "-"),
            Binary::Div => write!(f, "/"),
            Binary::Mult => write!(f, "*"),
            Binary::Equal => write!(f, "=="),
            Binary::NotEqual => write!(f, "!="),
            Binary::LessThan => write!(f, "<"),
            Binary::LessThanEqual => write!(f, "<="),
            Binary::MoreThan => write!(f, ">"),
            Binary::MoreThanEqual => write!(f, ">="),
        }
    }
}
impl Display for Method {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Method::Push => write!(f, "push"),
            Method::Pop => write!(f, "pop"),
            Method::Replace => write!(f, "replace"),
            Method::Len => write!(f, "len"),
        }
    }
}
impl Display for Constant {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Constant::Int(i) => write!(f, "{i}"),
            Constant::Bool(b) => write!(f, "{b}"),
            Constant::Float(v) => write!(f, "{v}"),
            Constant::Unit => write!(f, "()"),
        }
    }
}

impl Display for Frame {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "{:?}", self)
    }
}

impl<T: SmolAPI> Display for ASTInterpreter<'_, T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        writeln!(f, "{}{}{}", "---\n", ">> At Step ", self.step)?;
        writeln!(f, "PC : {}", self.pc().0)?;
        writeln!(
            f,
            "Stack Values : [{}]",
            self.state.values.iter().format(",")
        )?;
        writeln!(f, "FRAMES :\n{}", self.state.frames.iter().format("\n"))?;
        writeln!(
            f,
            "{}",
            annotate(
                self.ast.input,
                self.ast.get_span(self.pc()),
                "interpreter position"
            )
        )?;
        writeln!(f, "AST (exprs) :\n{:?}", self.ast.exprs)?;
        writeln!(f, "AST (types) :\n{:?}", self.ast.types)?;
        writeln!(f, "{}\n{}", ">> Memory :", self.state.memory)?;
        Ok(())
    }
}

impl<'src> Display for Memory<'src> {
    fn fmt(&self, f: &mut Formatter) -> Result {
        writeln!(
            f,
            "Stack :\n{}",
            self.stack
                .iter()
                .format_with("\n", |(x, v), f| f(&format_args!("{x} = {v}")))
        )?;
        writeln!(f, "Heap :")?;
        for (i, v) in self.heap.iter().enumerate() {
            write!(f, "{i} >> ")?;
            match v {
                Some(v) => writeln!(f, "[{}]", v.iter().format(","))?,
                None => writeln!(f, "x")?,
            }
        }
        Ok(())
    }
}

impl Debug for ExprId {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "[{}]", self.0)
    }
}
impl Debug for TypeId {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "[{}]", self.0)
    }
}

impl Display for Value {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Value::Constant(constant) => write!(f, "{constant}"),
            Value::Heap { block, offset } => write!(f, "heap @ {block} + {offset}"),
            Value::Stack(stackid) => write!(f, "stack @ {stackid}"),
        }
    }
}
