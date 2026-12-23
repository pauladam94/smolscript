use crate::{
    api::SmolAPI,
    ast::{AST, Constant, ExprId, ExprNode, Method},
    ast_interpreter::{memory::Memory, value::Value},
};
use alloc::{collections::VecDeque, string::ToString, vec::Vec};

#[derive(Debug, Clone)]
pub enum Mode {
    CBV,
    CBN,
}

#[derive(Debug, Clone)]
pub struct State<'src> {
    pub prev_program_counter: ExprId,
    pub program_counter: ExprId,
    pub call_stack: Vec<ExprId>,
    pub modes: Vec<Mode>,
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
                prev_program_counter: program_counter,
                program_counter,
                call_stack: Vec::new(),
                values: Vec::new(),
                modes: Vec::new(),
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
    pub fn jump(&mut self, pc: ExprId) {
        self.state.prev_program_counter = self.state.program_counter;
        self.state.program_counter = pc;
    }
    pub fn call(&mut self, pc: ExprId) {
        self.state.call_stack.push(self.state.program_counter);
        self.jump(pc);
    }
    pub fn ret(&mut self) -> Option<()> {
        if self.state.call_stack.is_empty() {
            None
        } else {
            self.state.prev_program_counter = self.state.program_counter;
            self.state.program_counter = self.state.call_stack.pop().unwrap();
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
        match self.ast.exprs[self.state.program_counter] {
            Decl { .. } => {
                self.state.functions.push(self.state.program_counter);
                self.state.values.push(Value::Constant(Constant::Unit));
                self.ret()
            }
            Var => {
                let name = self.ast.get_slice(self.state.program_counter);
                self.state.values.push(self.state.memory.get_value(name));
                self.ret()
            }
            Seq { fst, snd } => {
                if self.state.prev_program_counter == fst {
                    let _ = self.state.values.pop().unwrap();
                    self.call(snd);
                    Some(())
                } else if self.state.prev_program_counter == snd {
                    let snd_value = self.state.values.pop().unwrap();

                    self.state.values.push(snd_value);
                    if let Let { .. } = self.ast.exprs[fst] {
                        self.state.memory.pop_var();
                    } else if let Decl { .. } = self.ast.exprs[fst] {
                        self.state.functions.pop();
                    }
                    self.ret()
                } else {
                    self.call(fst);
                    Some(())
                }
            }
            Array { head, tail } => {
                if self.state.prev_program_counter == head {
                    self.call(tail);
                    Some(())
                } else if self.state.prev_program_counter == tail {
                    let tail_value = self.state.values.pop().unwrap();
                    let head_value = self.state.values.pop().unwrap();

                    if let Value::Array(mut arr) = tail_value {
                        arr.push_front(head_value);
                        self.state.values.push(Value::Array(arr));
                    } else {
                        self.state
                            .values
                            .push(Value::Array(VecDeque::from([head_value, tail_value])));
                    }
                    self.ret()
                } else {
                    self.call(head);
                    Some(())
                }
            }
            Tuple { head, tail } => {
                if self.state.prev_program_counter == head {
                    self.call(tail);
                    Some(())
                } else if self.state.prev_program_counter == tail {
                    let tail_value = self.state.values.pop().unwrap();
                    let head_value = self.state.values.pop().unwrap();

                    if let Value::Array(mut arr) = tail_value {
                        arr.push_front(head_value);
                        self.state.values.push(Value::Array(arr));
                    } else {
                        self.state
                            .values
                            .push(Value::Array(VecDeque::from([head_value, tail_value])));
                    }
                    self.ret()
                } else {
                    self.call(head);
                    Some(())
                }
            }
            FieldAccess { body, field } => {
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
            Index { body, index } => {
                if Var == self.ast.exprs[body] {
                    if self.state.prev_program_counter == index {
                        let index_value = self.state.values.pop().unwrap();
                        self.state
                            .values
                            .push(Value::Array(VecDeque::from([index_value])));
                        self.ret()
                    } else {
                        self.call(index);
                        Some(())
                    }
                } else {
                    if self.state.prev_program_counter == body {
                        self.call(index);
                        Some(())
                    } else if self.state.prev_program_counter == index {
                        let index_value = self.state.values.pop().unwrap();
                        let body_values = self.state.values.pop().unwrap();
                        let Value::Array(mut body_values) = body_values else {
                            panic!("This should be prevented by type checking.")
                        };
                        body_values.push_back(index_value);
                        self.state.values.push(Value::Array(body_values));
                        self.ret()
                    } else {
                        self.call(body);
                        Some(())
                    }
                }
            }
            MethodCall {
                index,
                method,
                args,
            } => {
                if self.state.prev_program_counter == index {
                    self.call(args);
                    Some(())
                } else if self.state.prev_program_counter == args {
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
                } else {
                    if Var == self.ast.exprs[index] {
                        self.call(index);
                        self.state.values.push(Value::Array(VecDeque::new()));
                        self.ret()
                    } else {
                        self.call(index);
                        Some(())
                    }
                }
            }
            APICall { name, args } => {
                if self.state.prev_program_counter == args {
                    let name = self.ast.get_slice(name);
                    match name {
                        "get_fun" => {}
                        _ => {
                            panic!("")
                        }
                    }
                    self.ret()
                } else {
                    self.call(args);
                    Some(())
                }
            }
            FunCall { name, mut args } => {
                let fun_id = self.get_fun(name);
                let Decl {
                    args: mut args_fn,
                    expr,
                    ..
                } = self.ast.exprs[fun_id]
                else {
                    panic!("This should be prevented by type checking.")
                };
                // Go back from the function call
                if self.state.prev_program_counter == expr {
                    while let Tuple { head: _, tail, .. } = self.ast.exprs[args] {
                        self.state.memory.pop_var();
                        args = tail;
                    }
                    self.ret()
                // Go back from arguments evaluation
                } else if self.state.prev_program_counter == args {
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
                    self.call(expr);
                    Some(())
                } else {
                    self.call(args);
                    Some(())
                }
            }
            Let { var, t, expr } => {
                if self.state.prev_program_counter == expr {
                    let expr_value = self.state.values.pop().unwrap();
                    let var = self.ast.get_slice(var);
                    self.state.memory.bind_var(var, expr_value);
                    self.state.values.push(Value::Constant(Constant::Unit));
                    self.ret()
                } else {
                    self.call(expr);
                    Some(())
                }
            }
            Assign { index, expr } => {
                if self.state.prev_program_counter == index {
                    self.call(expr);
                    Some(())
                } else if self.state.prev_program_counter == expr {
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
                } else {

                    self.call(index);
                    self.state.values.push(Value::Array(VecDeque::new()));
                    if Var == self.ast.exprs[index] {
                        self.ret();
                    }
                    Some(())
                }
            }
            While { cond, body } => {
                if self.state.prev_program_counter == cond {
                    let cond_value = self.state.values.pop().unwrap();
                    if let Value::Constant(Constant::Bool(true)) = cond_value {
                        self.call(body);
                        Some(())
                    } else if let Value::Constant(Constant::Bool(false)) = cond_value {
                        self.state.values.push(Value::Constant(Constant::Unit));
                        self.ret()
                    } else {
                        panic!("Expecting a boolean but got '{}'.", cond_value)
                    }
                } else if self.state.prev_program_counter == body {
                    let _ = self.state.values.pop().unwrap();
                    self.call(cond);
                    Some(())
                } else {
                    self.call(cond);
                    Some(())
                }
            }
            If { cond, yes, no } => {
                if self.state.prev_program_counter == cond {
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
                } else if self.state.prev_program_counter == yes
                    || self.state.prev_program_counter == no
                {
                    self.ret()
                } else {
                    self.call(cond);
                    Some(())
                }
            }
            Text => {
                let s = self.ast.get_slice(self.state.program_counter);
                self.state.values.push(Value::Text(s.to_string()));
                self.ret()
            }
            Const(value) => {
                self.state.values.push(Value::Constant(value));
                self.ret()
            }
            BinaryOp { lhs, op, rhs } => {
                if self.state.prev_program_counter == lhs {
                    self.call(rhs);
                    Some(())
                } else if self.state.prev_program_counter == rhs {
                    let rhs_value = self.state.values.pop().unwrap();
                    let lhs_value = self.state.values.pop().unwrap();
                    self.state
                        .values
                        .push(lhs_value.compute_binary(op, rhs_value));
                    self.ret()
                } else {
                    self.call(lhs);
                    Some(())
                }
            }
            UnaryOp { lhs, op } => {
                if self.state.prev_program_counter == lhs {
                    let lhs_value = self.state.values.pop().unwrap();
                    self.state.values.push(lhs_value.compute_unary(op));
                    self.ret()
                } else {
                    self.call(lhs);
                    Some(())
                }
            }
            TypeInfo { expr, .. } => {
                if self.state.prev_program_counter == expr {
                    self.ret()
                } else {
                    self.call(expr);
                    Some(())
                }
            }
            EmptyTuple => {
                self.state.values.push(Value::Array(VecDeque::new()));
                self.ret()
            }
            EmptyVec => {
                self.state.values.push(Value::Array(VecDeque::new()));
                self.ret()
            }
            Unknown => {
                panic!("This should be prevented by type checking.")
            }
        }
    }
}
