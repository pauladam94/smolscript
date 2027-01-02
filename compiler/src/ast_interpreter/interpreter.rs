use crate::{
    api::SmolAPI,
    ast::{
        AST,
        Binary::{self, Dot},
        Constant, ExprId, ExprNode,
    },
    ast_interpreter::{memory::Memory, value::Value},
};
use alloc::vec::Vec;

#[derive(Debug, Copy, Clone)]
pub struct Frame {
    pub addr: ExprId,
    pub mode: Mode,
    pub stage: u8,
}

#[derive(Debug, Copy, Clone)]
pub enum Mode {
    CBV,
    CBR,
}

#[derive(Debug, Clone)]
pub struct State<'src> {
    /// Stack of frames
    pub frames: Vec<Frame>,
    /// Stack of values useful for computation
    pub values: Vec<Value>,
    pub functions: Vec<ExprId>,
    pub memory: Memory<'src>,
}

#[derive(Debug, Clone)]
pub struct ASTInterpreter<'src, T: SmolAPI> {
    api: T,

    keep_history: bool,
    history: Vec<State<'src>>,
    pub step: usize,

    pub ast: AST<'src>,

    pub state: State<'src>,
}

impl<'src, T: SmolAPI> ASTInterpreter<'src, T> {
    pub fn new(ast: AST<'src>, keep_history: bool, api: T) -> Self {
        let program_counter = ast.root;
        Self {
            api,
            keep_history,
            history: Vec::new(),

            ast,
            step: 0,
            state: State {
                frames: Vec::from([Frame {
                    addr: program_counter,
                    mode: Mode::CBV,
                    stage: 0,
                }]),
                values: Vec::new(),
                functions: Vec::new(),
                memory: Memory {
                    stack: Vec::new(),
                    heap: Vec::new(),
                },
            },
        }
    }
    pub fn get_value(&mut self) -> Option<Value> {
        if self.state.values.len() == 1 {
            Some(self.state.values.pop().unwrap())
        } else {
            None
        }
    }
    pub fn mode(&self) -> Mode {
        self.state.frames.last().unwrap().mode
    }
    pub fn pc(&self) -> ExprId {
        self.state.frames.last().unwrap().addr
    }
    pub fn stage(&self) -> u8 {
        self.state.frames.last().unwrap().stage
    }
    pub fn call(&mut self, addr: ExprId) {
        self.state.frames.push(Frame {
            addr,
            mode: self.mode(),
            stage: 0,
        });
    }
    pub fn call_by_val(&mut self, addr: ExprId) {
        self.state.frames.push(Frame {
            addr,
            mode: Mode::CBV,
            stage: 0,
        });
    }
    pub fn call_by_ref(&mut self, addr: ExprId) {
        self.state.frames.push(Frame {
            addr,
            mode: Mode::CBR,
            stage: 0,
        });
    }
    pub fn ret(&mut self) -> Option<()> {
        if self.state.frames.len() == 1 {
            return None;
        }
        self.state.frames.pop()?;
        self.state.frames.last_mut()?.stage += 1;
        Some(())
    }

    fn get_fun(&self, function_name: ExprId) -> ExprId {
        *self
            .state
            .functions
            .iter()
            .rev()
            .find(|fun_id| {
                let ExprNode::Decl { name, .. } = self.ast.exprs[**fun_id] else {
                    panic!("Should have been prevented by type checking.")
                };
                self.ast.get_slice(name) == self.ast.get_slice(function_name)
            })
            .unwrap()
    }

    fn get_var_from_index(&self, mut index: ExprId) -> &'src str {
        while let ExprNode::Index { body, .. } = self.ast.exprs[index] {
            index = body;
        }
        self.ast.get_slice(index)
    }
}

impl<T: SmolAPI> DoubleEndedIterator for ASTInterpreter<'_, T> {
    fn next_back(&mut self) -> Option<Self::Item> {
        if !self.keep_history {
            panic!("We choosed to not keep history here.");
        }
        self.state = self.history.pop()?;
        self.step -= 1;
        Some(())
    }
}

impl<T: SmolAPI> Iterator for ASTInterpreter<'_, T> {
    type Item = ();

    // todo break this function into multiple function
    fn next(&mut self) -> Option<()> {
        self.history.push(self.state.clone());
        self.step += 1;
        use crate::ast::ExprNode::*;
        match (self.ast.exprs[self.pc()], self.stage()) {
            (Decl { .. }, _) => {
                self.state.functions.push(self.pc());
                self.state.values.push(Value::Constant(Constant::Unit));
                self.ret()
            }
            (Var, _) => {
                let name = self.ast.get_slice(self.pc());
                match self.mode() {
                    Mode::CBV => self.state.values.push(self.state.memory.get_value(name)),
                    Mode::CBR => self
                        .state
                        .values
                        .push(self.state.memory.get_ref_value(name)),
                }
                self.ret()
            }
            (Seq { fst, .. }, 0) => Some(self.call(fst)),
            (Seq { snd, .. }, 1) => {
                self.state.values.pop().unwrap();
                Some(self.call(snd))
            }
            (Seq { fst, .. }, _) => {
                if let Let { .. } = self.ast.exprs[fst] {
                    self.state.memory.drop_var();
                } else if let Decl { .. } = self.ast.exprs[fst] {
                    self.state.functions.pop();
                }
                self.ret()
            }
            (Array { head, .. } | Tuple { head, .. }, 0) => Some(self.call(head)),
            (Array { tail, .. } | Tuple { tail, .. }, 1) => Some(self.call(tail)),
            (Array { .. } | Tuple { .. }, _) => {
                let tail_value = self.state.values.pop().unwrap();
                let head_value = self.state.values.pop().unwrap();

                self.state.memory.push_method(tail_value, head_value);
                self.state.values.push(tail_value);
                self.ret()
            }
            (FieldAccess { body, field }, _) => {
                assert_eq!(Var, self.ast.exprs[body]);
                assert_eq!(self.ast.get_slice(field), "text");
                let widget_name = self.ast.get_slice(body);
                let widget_handle = self.api.get_handle(widget_name);
                let Some(widget_text) = self.api.get_text(widget_handle) else {
                    panic!("This should be prevented by type checking.")
                };
                todo!();
                self.ret()
            }
            (Index { body, .. }, 0) => Some(self.call_by_ref(body)),
            (Index { index, .. }, 1) => Some(self.call_by_val(index)),
            (Index { .. }, _) => {
                let index_value = self.state.values.pop().unwrap();
                let Value::Constant(Constant::Int(index)) = index_value else {
                    panic!("We can only index with integers but got '{}'", index_value)
                };
                let body_values = self.state.values.pop().unwrap();
                let Value::Heap { block, offset } = self.state.memory.deref(body_values) else {
                    panic!("")
                };
                let ref_value = Value::Heap {
                    block,
                    offset: offset + index as usize,
                };
                match self.mode() {
                    Mode::CBV => self.state.values.push(self.state.memory.deref(ref_value)),
                    Mode::CBR => self.state.values.push(ref_value),
                }
                self.ret()
            }
            (APICall { args, .. }, 0) => Some(self.call(args)),
            (APICall { name, .. }, _) => {
                match self.ast.get_slice(name) {
                    "get_fun" => {}
                    _ => {
                        panic!("This should be prevented by type checking.")
                    }
                }
                self.ret()
            }
            (FunCall { args, .. }, 0) => Some(self.call(args)),
            (FunCall { name, .. }, 1) => {
                // Go back from arguments evaluation
                let Decl {
                    args: mut args_fn,
                    expr,
                    ..
                } = self.ast.exprs[self.get_fun(name)]
                else {
                    panic!("This should be prevented by type checking.")
                };
                let array = self.state.values.pop().unwrap();
                for offset in (0..self.state.memory.len_method(array)).rev() {
                    if let Tuple { head, tail, .. } = self.ast.exprs[args_fn]
                        && let TypeInfo { expr, t: _, .. } = self.ast.exprs[head]
                        && Var == self.ast.exprs[expr]
                    {
                        let var = self.ast.get_slice(expr);
                        self.state
                            .memory
                            .bind_var(var, self.state.memory.index_array(array, offset));
                        args_fn = tail;
                    } else {
                        panic!("This should be prevented by type checking.")
                    };
                }
                self.state.memory.free(array);
                Some(self.call(expr))
            }
            (FunCall { mut args, .. }, _) => {
                // Go back from the function call
                while let Tuple { tail, .. } = self.ast.exprs[args] {
                    self.state.memory.drop_var();
                    args = tail;
                }
                self.ret()
            }
            (Let { expr, .. }, 0) => Some(self.call_by_val(expr)),
            (Let { var, .. }, _) => {
                let expr_value = self.state.values.pop().unwrap();
                self.state
                    .memory
                    .bind_var(self.ast.get_slice(var), expr_value);
                self.state.values.push(Value::Constant(Constant::Unit));
                self.ret()
            }
            (Assign { index, .. }, 0) => Some(self.call_by_ref(index)),
            (Assign { expr, .. }, 1) => Some(self.call_by_val(expr)),
            (Assign { .. }, _) => {
                let expr_value = self.state.values.pop().unwrap();
                let index_values = self.state.values.pop().unwrap();
                let replace_value = self.state.memory.replace_method(index_values, expr_value);
                self.state.values.push(replace_value);
                self.ret()
            }
            (While { cond, .. }, 0) => Some(self.call(cond)),
            (While { cond, .. }, stage) if stage % 2 == 0 => {
                self.state.values.pop().unwrap();
                Some(self.call(cond))
            }
            (While { body, .. }, _) => match self.state.values.pop().unwrap() {
                Value::Constant(Constant::Bool(true)) => Some(self.call(body)),
                Value::Constant(Constant::Bool(false)) => {
                    self.state.values.push(Value::Constant(Constant::Unit));
                    self.ret()
                }
                _ => {
                    panic!(
                        "Expecting a boolean but got '{:?}'.",
                        self.state.values.pop()
                    )
                }
            },
            (If { cond, .. }, 0) => Some(self.call(cond)),
            (If { yes, no, .. }, 1) => {
                let cond_value = self.state.values.pop().unwrap();
                if let Value::Constant(Constant::Bool(true)) = cond_value {
                    self.call(yes);
                    Some(())
                } else if let Value::Constant(Constant::Bool(false)) = cond_value {
                    self.call(no);
                    Some(())
                } else {
                    panic!("Expecting a boolean but got '{}'.", cond_value)
                }
            }
            (If { .. }, _) => self.ret(),
            (Text, _) => {
                todo!()
                // let s = self.ast.get_slice(self.pc());
                // self.state.values.push(Value::Text(s.to_string()));
                // self.ret()
            }
            (Const(value), _) => {
                self.state.values.push(Value::Constant(value));
                self.ret()
            }
            (BinOp { lhs, op: Dot, .. }, 0) => Some(self.call_by_ref(lhs)),
            (BinOp { rhs, op: Dot, .. }, 1) => {
                let FunCall { args, .. } = self.ast.exprs[rhs] else {
                    panic!("Should have been prevented by type checking");
                };
                Some(self.call_by_val(args))
            }
            (
                BinOp {
                    op: Binary::Dot,
                    rhs,
                    ..
                },
                _,
            ) => {
                let rhs_val = self.state.values.pop().unwrap();
                let lhs_val = self.state.values.pop().unwrap();
                let FunCall { name, .. } = self.ast.exprs[rhs] else {
                    panic!("Should have been prevented by type checking");
                };
                let method = self.ast.get_slice(name);

                match method {
                    "push" => {
                        self.state.memory.push_method(
                            self.state.memory.deref(lhs_val),
                            self.state.memory.index_array(rhs_val, 0),
                        );
                        self.state.values.push(Value::Constant(Constant::Unit));
                    }
                    "pop" => {
                        let pop_value = self.state.memory.pop_method(lhs_val);
                        self.state.values.push(pop_value);
                    }
                    "replace" => {
                        let first_arg = self.state.memory.index_array(rhs_val, 0);
                        let value = self.state.memory.replace_method(lhs_val, first_arg);
                        self.state.values.push(value);
                    }
                    "len" => {
                        let len_value = self
                            .state
                            .memory
                            .len_method(self.state.memory.deref(lhs_val));
                        self.state
                            .values
                            .push(Value::Constant(Constant::Int(len_value as u32)));
                    }
                    _ => {
                        panic!("Method '{}' not supported", method);
                    }
                };
                self.state.memory.free(rhs_val);
                self.ret()
            }
            (BinOp { lhs, .. }, 0) => Some(self.call(lhs)),
            (BinOp { rhs, .. }, 1) => Some(self.call(rhs)),
            (BinOp { op, .. }, _) => {
                let rhs_value = self.state.values.pop().unwrap();
                let lhs_value = self.state.values.pop().unwrap();
                self.state
                    .values
                    .push(lhs_value.compute_binary(op, rhs_value));
                self.ret()
            }
            (UnaryOp { lhs, .. }, 0) => Some(self.call(lhs)),
            (UnaryOp { op, .. }, _) => {
                let lhs_value = self.state.values.pop().unwrap();
                self.state.values.push(lhs_value.compute_unary(op));
                self.ret()
            }
            (TypeInfo { expr, .. }, 0) => Some(self.call(expr)),
            (TypeInfo { .. }, _) => self.ret(),
            (EmptyTuple, _) | (EmptyVec, _) => {
                self.state.values.push(self.state.memory.alloc());
                self.ret()
            }
            (Unknown, _) => {
                panic!("This should be prevented by type checking.")
            }
        }
    }
}
