use crate::{api::SmolAPI, asm::ASM};
use alloc::vec::Vec;

#[derive(Debug, Clone)]
pub struct ASMState {
    registers: [u32; 32],
    pc: u32,
}

#[derive(Debug, Clone)]
pub struct ASMInterpreter<T: SmolAPI> {
    api: T,

    keep_history: bool,
    history: Vec<ASMState>,
    pub step: usize,

    pub asm: ASM,

    pub state: ASMState,
}

impl<T: SmolAPI> Iterator for ASMInterpreter<T> {
    type Item = ();

    fn next(&mut self) -> Option<Self::Item> {
        todo!()
    }
}
