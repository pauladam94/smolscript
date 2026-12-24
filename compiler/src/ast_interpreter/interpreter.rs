use crate::{
    api::SmolAPI,
    ast::{AST, Constant, ExprId, ExprNode, Method},
    ast_interpreter::{memory::Memory, value::Value},
};
use alloc::{collections::VecDeque, string::ToString, vec::Vec};

#[derive(Debug, Copy, Clone)]
pub struct Frame {
    pub addr: ExprId,
    pub mode: Mode,
    pub stage: u8,
}

#[derive(Debug, Copy, Clone)]
pub enum Mode {
    CBV,
    CBN,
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
pub struct Interpreter<'src, T: SmolAPI> {
    api: T,

    keep_history: bool,
    history: Vec<State<'src>>,
    pub step: usize,

    pub ast: AST<'src>,

    pub state: State<'src>,
}

impl<'src, T: SmolAPI> Interpreter<'src, T> {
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
                memory: Memory { stack: Vec::new() },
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
    pub fn prev_pc(&self) -> ExprId {
        todo!()
    }
    pub fn call(&mut self, addr: ExprId) {
        self.state.frames.push(Frame {
            addr,
            mode: self.mode(),
            stage: 0,
        });
    }
    pub fn ret(&mut self) -> Option<()> {
        if self.state.frames.len() == 1 {
            None
        } else {
            self.state.frames.pop()?;
            self.state.frames.last_mut()?.stage += 1;
            Some(())
        }
    }

    fn get_fun(&self, function_name: ExprId) -> ExprId {
        let function_name = self.ast.get_slice(function_name);
        let function_id = self
            .state
            .functions
            .iter()
            .rev()
            .find(|fun_id| {
                let ExprNode::Decl { name, .. } = self.ast.exprs[**fun_id] else {
                    panic!("Should have been prevented by type checking.")
                };
                let name = self.ast.get_slice(name);
                name == function_name
            })
            .unwrap();
        *function_id
    }

    fn get_var_from_index(&self, mut index: ExprId) -> &'src str {
        while let ExprNode::Index { body, .. } = self.ast.exprs[index] {
            index = body;
        }
        self.ast.get_slice(index)
    }
}

impl<T: SmolAPI> DoubleEndedIterator for Interpreter<'_, T> {
    fn next_back(&mut self) -> Option<Self::Item> {
        if !self.keep_history {
            panic!("We choosed to not keep history here.");
        }
        self.state = self.history.pop()?;
        self.step -= 1;
        Some(())
    }
}

impl<T: SmolAPI> Iterator for Interpreter<'_, T> {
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
                self.state.values.push(self.state.memory.get_value(name));
                self.ret()
            }
            (Seq { fst, .. }, 0) => Some(self.call(fst)),
            (Seq { snd, .. }, 1) => {
                self.state.values.pop().unwrap();
                Some(self.call(snd))
            }
            (Seq { fst, .. }, _) => {
                if let Let { .. } = self.ast.exprs[fst] {
                    self.state.memory.pop_var();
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

                let Value::Array(mut arr) = tail_value else {
                    panic!("This should be prevented by type checking.")
                };
                arr.push_front(head_value);
                self.state.values.push(Value::Array(arr));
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
                self.state.values.push(Value::Text(widget_text.to_string()));
                self.ret()
            }

            (Index { body, index }, 0) => Some(self.call(body)),
            (Index { body, index }, 1) => Some(self.call(index)),
            (Index { body, index }, _) => {
                // if Var == self.ast.exprs[body] {
                //     if self.state.prev_pc == index {
                //         let index_value = self.state.values.pop().unwrap();
                //         self.state
                //             .values
                //             .push(Value::Array(VecDeque::from([index_value])));
                //         self.ret()
                //     } else {
                //         self.call(index);
                //         Some(())
                //     }
                // } else {
                let index_value = self.state.values.pop().unwrap();
                let body_values = self.state.values.pop().unwrap();
                let Value::Array(mut body_values) = body_values else {
                    panic!("This should be prevented by type checking.")
                };
                body_values.push_back(index_value);
                self.state.values.push(Value::Array(body_values));
                self.ret()
            }
            (MethodCall { index, .. }, 0) => {
                if Var == self.ast.exprs[index] {
                    self.call(index);
                    self.state.values.push(Value::Array(VecDeque::new()));
                    self.ret()
                } else {
                    Some(self.call(index))
                }
            }
            (MethodCall { args, .. }, 1) => Some(self.call(args)),
            (MethodCall { index, method, .. }, _) => {
                let var = self.get_var_from_index(index);
                let arg_values = self.state.values.pop().unwrap();
                let Value::Array(mut arg_values) = arg_values else {
                    panic!("This should be prevented by type checking.")
                };

                let index_values = self.state.values.pop().unwrap();
                let Value::Array(index_values) = index_values else {
                    panic!("This should be prevented by type checking.")
                };

                match method {
                    Method::Push => {
                        let arg_value = arg_values.pop_front().unwrap();
                        self.state.memory.push_method(var, index_values, arg_value);
                        self.state.values.push(Value::Constant(Constant::Unit));
                    }
                    Method::Pop => {
                        let pop_value = self.state.memory.pop_method(var, index_values);
                        self.state.values.push(pop_value);
                    }
                    Method::Replace => {
                        todo!()
                        // self.memory.replace_method(index, var, todo!());
                    }
                    Method::Len => {
                        let len_value = self.state.memory.len_method(index);
                        self.state
                            .values
                            .push(Value::Constant(Constant::Int(len_value as u32)));
                    }
                };
                self.ret()
            }
            (APICall { name, args }, 0) => Some(self.call(args)),
            (APICall { name, args }, _) => {
                match self.ast.get_slice(name) {
                    "get_fun" => {}
                    _ => {
                        panic!("")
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
                let Value::Array(args_value) = self.state.values.pop().unwrap() else {
                    panic!("This should be prevented by type checking.")
                };
                for value in args_value.into_iter() {
                    if let Tuple { head, tail, .. } = self.ast.exprs[args_fn]
                        && let TypeInfo { expr, t: _, .. } = self.ast.exprs[head]
                        && Var == self.ast.exprs[expr]
                    {
                        let var = self.ast.get_slice(expr);
                        self.state.memory.bind_var(var, value);
                        args_fn = tail;
                    } else {
                        panic!("This should be prevented by type checking.")
                    };
                }
                Some(self.call(expr))
            }
            (FunCall { name, mut args }, _) => {
                // Go back from the function call
                while let Tuple { head: _, tail, .. } = self.ast.exprs[args] {
                    self.state.memory.pop_var();
                    args = tail;
                }
                self.ret()
            }
            (Let { var, t, expr }, 0) => Some(self.call(expr)),
            (Let { var, t, expr }, _) => {
                let expr_value = self.state.values.pop().unwrap();
                let var = self.ast.get_slice(var);
                self.state.memory.bind_var(var, expr_value);
                self.state.values.push(Value::Constant(Constant::Unit));
                self.ret()
            }
            (Assign { index, .. }, 0) => {
                self.call(index);
                self.state.values.push(Value::Array(VecDeque::new()));
                if Var == self.ast.exprs[index] {
                    self.ret();
                }
                Some(())
            }
            (Assign { expr, .. }, 1) => {
                self.call(expr);
                Some(())
            }
            (Assign { index, expr }, _) => {
                let expr_value = self.state.values.pop().unwrap();
                let index_values = self.state.values.pop().unwrap();
                let Value::Array(index_values) = index_values else {
                    panic!("This should be prevented by type checking.")
                };
                let var = self.get_var_from_index(index);
                self.state.values.push(self.state.memory.replace_method(
                    var,
                    index_values,
                    expr_value,
                ));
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
            (If { cond, yes, no }, 0) => {
                self.call(cond);
                Some(())
            }
            (If { cond, yes, no }, 1) => {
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
            (If { cond, yes, no }, _) => self.ret(),
            (Text, _) => {
                let s = self.ast.get_slice(self.pc());
                self.state.values.push(Value::Text(s.to_string()));
                self.ret()
            }
            (Const(value), _) => {
                self.state.values.push(Value::Constant(value));
                self.ret()
            }
            (BinaryOp { lhs, op, rhs }, 0) => {
                self.call(lhs);
                Some(())
            }
            (BinaryOp { lhs, op, rhs }, 1) => {
                self.call(rhs);
                Some(())
            }
            (BinaryOp { lhs, op, rhs }, _) => {
                let rhs_value = self.state.values.pop().unwrap();
                let lhs_value = self.state.values.pop().unwrap();
                self.state
                    .values
                    .push(lhs_value.compute_binary(op, rhs_value));
                self.ret()
            }
            (UnaryOp { lhs, op }, 0) => Some(self.call(lhs)),
            (UnaryOp { lhs, op }, _) => {
                let lhs_value = self.state.values.pop().unwrap();
                self.state.values.push(lhs_value.compute_unary(op));
                self.ret()
            }
            (TypeInfo { expr, .. }, 0) => Some(self.call(expr)),
            (TypeInfo { expr, .. }, _) => self.ret(),
            (EmptyTuple, _) => {
                self.state.values.push(Value::Array(VecDeque::new()));
                self.ret()
            }
            (EmptyVec, _) => {
                self.state.values.push(Value::Array(VecDeque::new()));
                self.ret()
            }
            (Unknown, _) => {
                panic!("This should be prevented by type checking.")
            }
        }
    }
}
