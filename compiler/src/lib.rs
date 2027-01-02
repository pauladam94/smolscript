// To target devices without OS, we indicate here that we cannot in this crate
// use the standard library.
#![no_std]

// However we still want to allocate things, so we add the [alloc] crate
// which is also available for embedded targets.
extern crate alloc;

use crate::{
    api::SmolAPI,
    ast::TypeId,
    ast::{AST, ExprId},
    ast_interpreter::interpreter::ASTInterpreter,
    checker::Checker,
    lexer::Token,
    parser::Parser,
    utils::{annotate::annotate, error::CompilerError},
};
use alloc::{format, string::String, vec::Vec};

use itertools::Itertools;
use logos::Logos;

/// Differents utilitaries module that are useful throughout the project.
pub mod utils;

/// This module centralized all the implementation of the [Display] and
/// [Debug] trait that are used for (pretty) printing.
pub mod formatting;

/// All the lexer code that is based on [logos].
pub mod lexer;

/// All the parser code that builds an [AST] from the lexer.
pub mod parser;

/// Definition of the AST data structure and useful function to use it.
pub mod ast;

/// Complete interpreter of the AST.
/// This goes through step by step inside the AST evaluating things.
pub mod ast_interpreter;

/// This module contains the type checking code of the AST.
pub mod checker;

// Description and utilities function to manipulate an RISC-V assembly program
pub mod asm;

// Interpreter of a RISC-V Program
pub mod asm_interpreter;

// Direct compiler from the AST to RISC-V Assembly
pub mod ast_to_asm;

/// This module contains the trait [SmolAPI] which is the API to implement
/// for any program that want to use the SmolScript language.
///
/// The first class citizen that implements this API is the OS of the SmolPhone.
/// However we could imagine implementing it on different platform.
pub mod api;

pub fn asm_from_text<'src, T: SmolAPI>(input: &'src str, mut api: T) {
    // Converter::default().convert_ast(ast)
}

pub fn interpreter_from_str<'src, T: SmolAPI>(
    input: &'src str,
    mut api: T,
) -> Option<ASTInterpreter<'src, T>> {
    let mut lexer = Token::lexer(input);
    let mut parser = Parser::new(&mut lexer);

    let Some(expr) = parser.parse_block(Token::BraceClose) else {
        for error in parser.errors {
            api.error(format!("{}", error), error.span);
        }
        return None;
    };
    parser.ast.root = expr;

    let mut ast = parser.ast;
    let res_type_checking = type_check(&mut ast);

    Some(ASTInterpreter::new(ast, false, api))
}

/// This function parse from an `&str` the abstract syntax tree : [AST].
/// This operation can fail and returns us with as much error as possible.
pub fn parser<'src>(input: &'src str) -> Result<AST<'src>, String> {
    let mut lexer = Token::lexer(input);
    let mut parser = Parser::new(&mut lexer);

    let Some(expr) = parser.parse_block(Token::BraceClose) else {
        let errors_title = format!("{}", parser.errors.iter().format(", "));
        return Err(format!(
            "{}\n - - -\n{}\n - - -\n{:#?}",
            annotate(
                input,
                parser.span(),
                &format!("Parser Error : {}.", errors_title)
            ),
            parser.ast.show(ExprId((parser.ast.exprs.len() - 1) as u16)),
            parser.ast,
        ));
    };
    parser.ast.root = expr;
    match parser.bump() {
        Some(token) => Err(format!(
            "Result of parsing is :\n{}\nDebug result: \n{:#?}\n{}.",
            parser.ast,
            parser.ast,
            annotate(
                input,
                parser.span(),
                &format!("Token '{}' left here.", token)
            ),
        )),
        None => Ok(parser.ast),
    }
}

/// This function type checks the [AST]. It modifies the type information of
/// the [AST] that are unknown with complete type information.
pub fn type_check(ast: &mut AST) -> Result<TypeId, Vec<CompilerError>> {
    let expr = ast.root;
    let mut checker = Checker::new(ast);
    let checker_result = checker.check_expr(expr);
    if checker.ast.has_unknown_type() || !checker.errors.is_empty() || checker_result == None {
        Err(checker.errors)
    } else {
        let typeid = checker_result.unwrap();
        Ok(typeid)
    }
}
