use crate::{
    counter_alloc::{CounterAlloc, PPBytes},
    test_api::TestAPI,
};
use colored::Colorize;
use compiler::{ast_interpreter::interpreter::ASTInterpreter, parser, type_check};
use std::{error::Error, sync::atomic::Ordering};

mod counter_alloc;
mod test_api;

#[global_allocator]
static ALLOCATER: CounterAlloc = CounterAlloc::new();

pub fn print_allocation(s: &str) {
    println!(">>\t{s}");
    println!(
        "{} = {}",
        "[ALLOCATED]".purple(),
        PPBytes(ALLOCATER.allocated.load(Ordering::Relaxed))
    );
    println!(
        "{} = {}\n",
        "[MAX ALLOCATED]".purple(),
        PPBytes(ALLOCATER.max_allocated.load(Ordering::Relaxed))
    );
}

#[test]
pub fn run_one_file() -> Result<(), Box<dyn Error>> {
    // let file = include_str!("../../examples/comments_simple.smol");
    // let file = include_str!("../../examples/fibo_rec.smol");
    let file = include_str!("../../examples/fibo_imp.smol");
    // let file = include_str!("../../examples/simple_let.smol");
    print_allocation("BEGINS");

    let mut ast = parser(file)?;
    print_allocation("After Parsing");

    let type_checking_info = type_check(&mut ast);
    print_allocation("After Type checking");

    let mut interpreter = ASTInterpreter::new(ast, false, TestAPI {});
    print_allocation("Interpreter creation");
    // println!("| sizeof Interpreter struct : {}", size_of::<Interpreter<TestAPI>>());

    for _ in &mut interpreter {}
    print_allocation("After Interpreting ast_type_checked");

    println!(
        "call stack len : {}, sizeof : {}",
        interpreter.state.frames.len(),
        size_of::<compiler::ast::ExprId>()
    );
    println!(
        "values stack len : {}, sizeof : {}",
        interpreter.state.values.len(),
        size_of::<compiler::ast::ExprId>()
    );
    // println!("call stack len : {}, sizeof : {}", interpreter.state.memory.stack.len(), size_of::<compiler::ast::ExprId>());

    let value = interpreter.get_value().unwrap();

    println!("value = {value}");

    print_allocation("END");

    Ok(())
}
