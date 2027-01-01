use crate::ast_interpreter::value::Value;
use alloc::vec::Vec;
use itertools::Itertools;

#[derive(Debug, Clone)]
pub struct Memory<'src> {
    pub stack: Vec<(&'src str, Value)>,
    pub heap: Vec<Option<Vec<Value>>>,
}

impl<'src> Memory<'src> {
    /// Binds a new variable to a given value
    pub fn bind_var(&mut self, var: &'src str, value: Value) {
        self.stack.push((var, value));
    }

    /// Pops a variable from the stack of variable
    pub fn drop_var(&mut self) {
        let (_, value) = self.stack.pop().unwrap();
        self.drop_value(value);
    }

    pub fn deref(&self, value: Value) -> Value {
        match value {
            Value::Constant(_) => panic!("Cannot dereference a constant."),
            Value::Stack(stackid) => self.stack[stackid].1,
            Value::Heap { offset, .. } => self.index_array(value, offset),
        }
    }

    ///
    pub fn get_value(&self, var: &'src str) -> Value {
        self.stack
            .iter()
            .rev()
            .find(|(x, _)| *x == var)
            .map_or_else(
                || unreachable!("Variable '{var}' should be in the stack but is not find."),
                |(_, v)| v.clone(),
            )
    }

    pub fn get_ref_value(&self, var: &'src str) -> Value {
        Value::Stack(
            self.stack.len()
                - 1
                - self
                    .stack
                    .iter()
                    .rev()
                    .find_position(|(x, _)| *x == var)
                    .unwrap_or_else(|| {
                        panic!("Variable '{var}' should be in the stack but is not find.")
                    })
                    .0,
        )
    }

    pub fn get_mut_value(&mut self, value: Value) -> &mut Value {
        match value {
            Value::Constant(_) => panic!("cannot get mut value from value"),
            Value::Stack(addr) => &mut self.stack[addr].1,
            Value::Heap { block, offset } => &mut self.heap[block].as_mut().unwrap()[offset],
        }
    }

    // Push operation of this form : [index].push([arg])
    pub fn push_method(&mut self, array: Value, value: Value) {
        let Value::Heap { block, .. } = array else {
            panic!(
                "This should have been preventing by type checking. We got {}.",
                array
            )
        };
        self.heap[block].as_mut().unwrap().push(value)
    }

    // Replace operation of this form : var[index].replace(arg)
    pub fn replace_method(&mut self, dst: Value, src: Value) -> Value {
        core::mem::replace(self.get_mut_value(dst), src)
    }

    // Pop operation of this form : var[index].pop()
    pub fn pop_method(&mut self, array: Value) -> Value {
        let Value::Heap { block, .. } = array else {
            panic!("This should have been preventing by type checking")
        };
        self.heap[block].as_mut().unwrap().pop().unwrap()
    }

    pub(crate) fn len_method(&self, array: Value) -> usize {
        let Value::Heap { block, .. } = array else {
            panic!("This should have been preventing by type checking")
        };
        self.heap[block].as_ref().unwrap().len()
    }

    pub(crate) fn alloc(&mut self) -> usize {
        for i in 0..self.heap.len() {
            if self.heap[i] == None {
                self.heap[i] = Some(Vec::new());
                return i;
            }
        }
        self.heap.push(Some(Vec::new()));
        self.heap.len() - 1
    }

    pub(crate) fn index_array(&self, array: Value, arg: usize) -> Value {
        let Value::Heap { block, .. } = array else {
            panic!("This should be prevented by type checking.")
        };
        self.heap[block].as_ref().unwrap()[arg]
    }

    pub(crate) fn free(&mut self, array: Value) {
        let Value::Heap { block, .. } = array else {
            panic!("This should be prevented by type checking.")
        };
        self.heap[block] = None;
    }

    fn drop_value(&mut self, value: Value) {
        match value {
            Value::Constant(_) => {}
            Value::Stack(_) => {}
            Value::Heap { block, .. } => {
                let block_values = self.heap[block].clone().unwrap();
                for v in block_values.into_iter() {
                    self.drop_value(v)
                }
                self.free(value);
            }
        }
    }
}
