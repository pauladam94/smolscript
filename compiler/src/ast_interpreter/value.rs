use crate::ast::{Binary, Constant, Unary};

type BlockId = usize;
type StackId = usize;
type Offset = usize;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Value {
    Constant(Constant),
    Stack(StackId),
    Heap { block: BlockId, offset: Offset },
}

impl Constant {
    pub fn compute_binary(self, op: Binary, rhs: Constant) -> Constant {
        use Binary::*;
        use Constant::*;
        match (op, self, rhs) {
            (Dot, _, _) => {
                panic!("Nothing to compute on a MethodCall")
            }
            (_, Unit, _)
            | (_, _, Unit)
            | (_, Int(_), Bool(_))
            | (_, Int(_), Float(_))
            | (_, Float(_), Int(_))
            | (_, Float(_), Bool(_))
            | (_, Bool(_), Float(_))
            | (_, Bool(_), Int(_))
            | (Add, Bool(_), _)
            | (Div, Bool(_), _)
            | (Mult, Bool(_), _)
            | (Sub, Bool(_), _)
            | (LessThan | LessThanEqual | MoreThan | MoreThanEqual, Bool(_), Bool(_)) => {
                // dbg!(op, self, rhs);
                unreachable!("Type checking should prevent this operation.")
            }
            (Equal, l, r) => Bool(l == r),
            (NotEqual, l, r) => Bool(l != r),
            (Add, Int(l), Int(r)) => Int(l + r),
            (Add, Float(l), Float(r)) => Float(l + r),
            (Sub, Int(l), Int(r)) => Int(l - r),
            (Sub, Float(l), Float(r)) => Float(l - r),
            (Mult, Int(l), Int(r)) => Int(l * r),
            (Div, Int(l), Int(r)) => Int(l / r),
            (LessThan, Int(l), Int(r)) => Bool(l < r),
            (LessThanEqual, Int(l), Int(r)) => Bool(l <= r),
            (MoreThan, Int(l), Int(r)) => Bool(l > r),
            (MoreThanEqual, Int(l), Int(r)) => Bool(l >= r),
            (Div, Float(l), Float(r)) => Float(l / r),
            (Mult, Float(l), Float(r)) => Float(l * r),
            (LessThan, Float(l), Float(r)) => Bool(l < r),
            (LessThanEqual, Float(l), Float(r)) => Bool(l <= r),
            (MoreThan, Float(l), Float(r)) => Bool(l > r),
            (MoreThanEqual, Float(l), Float(r)) => Bool(l >= r),
        }
    }
}

impl Value {
    pub(crate) fn compute_binary(self, op: Binary, rhs: Value) -> Value {
        use Value::*;
        match (op, self, rhs) {
            (op, Constant(lhs), Constant(rhs)) => Value::Constant(lhs.compute_binary(op, rhs)),
            (_, _, _) => {
                unreachable!("Type checking should prevent this operation.")
            }
        }
    }
    pub fn compute_unary(self, op: Unary) -> Value {
        match (op, self) {
            (Unary::Not, Value::Constant(Constant::Bool(b))) => Value::Constant(Constant::Bool(!b)),
            _ => todo!(),
        }
    }
}
