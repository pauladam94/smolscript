use alloc::fmt::{Display, Formatter, Result};
use core::cmp::Ordering;
use logos::{Lexer, Logos, Skip};

#[derive(Default, Clone)]
pub struct LexerState {
    pos: Pos,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Pos {
    pub line: u32,
    pub column: u32,
}

impl Display for Pos {
    fn fmt(&self, f: &mut alloc::fmt::Formatter<'_>) -> alloc::fmt::Result {
        write!(f, "pos : ({}, {})", self.line, self.column)
    }
}

impl PartialOrd for Pos {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        match self.line.partial_cmp(&other.line) {
            Some(core::cmp::Ordering::Equal) => {}
            ord => return ord,
        }
        self.column.partial_cmp(&other.column)
    }
}

#[derive(Logos, Debug, PartialEq, Clone, Copy)]
#[logos(extras = LexerState)]
#[logos(skip(r"[ \t\f]+"))] // Ignore this regex pattern between tokens
#[logos(skip(r"//[^\n]*", allow_greedy = true))] // line comments
pub enum Token {
    #[token("\n", newline_callback)]
    NewLine,
    #[token("/*", skip_multiline_comments)]
    MultiLineComments,
    #[token("*/")]
    EndMultiLineComments,
    // KEYWORDS
    #[token("fn")]
    Fn,
    #[token("return")]
    Return,
    #[token("let")]
    Let,
    // TYPE
    #[token("u64")]
    U64,
    #[token("u32")]
    U32,
    #[token("u16")]
    U16,
    #[token("u8")]
    U8,
    #[token("int")]
    Int,
    #[token("float")]
    Float,
    #[token("char")]
    Char,
    #[token("bool")]
    Bool,
    #[token("true")]
    True,
    #[token("false")]
    False,
    #[token("if")]
    If,
    #[token("else")]
    Else,
    #[token("while")]
    While,

    // SYMBOLS
    #[token("<")]
    /// <
    LessThan,
    #[token(">")]
    /// >
    MoreThan,
    #[token(">=")]
    /// >=
    MoreThanEqual,
    #[token("<=")]
    /// <=
    LessThanEqual,
    #[token("!=")]
    /// !=
    Neq,
    #[token("==")]
    /// ==
    EqEq,
    #[token("=")]
    /// =
    Eq,
    #[token(":")]
    /// :
    Colon,
    #[token(";")]
    /// ;
    SemiColon,
    #[token(",")]
    /// ,
    Comma,
    #[token("(")]
    /// (
    ParenOpen,
    #[token(")")]
    /// )
    ParenClose,
    #[token("[")]
    /// [
    BracketOpen,
    #[token("]")]
    /// ]
    BracketClose,
    #[token("{")]
    /// {
    BraceOpen,
    #[token("}")]
    /// }
    BraceClose,
    #[token(".")]
    /// .
    Dot,
    #[token("^")]
    /// ^
    Carrot,
    #[token("->")]
    /// ->
    Arrow,
    #[token("?")]
    /// ?
    QuestionMark,

    // Operator
    #[token("+")]
    /// +
    Add,
    #[token("-")]
    /// -
    Sub,
    #[token("*")]
    /// *
    Mult,
    #[token("/")]
    /// /
    Div,

    #[regex(r"-?(?:0|[1-9]\d*)(?:\.\d+)?(?:[eE][+-]?\d+)?")]
    Number,
    #[regex("(_|[a-zA-Z])(_|[0-9]|[a-zA-Z])*")]
    Identifier,
    #[regex(r#""([^"\\\x00-\x1F]|\\(["\\bnfrt/]|u[a-fA-F0-9]{4}))*""#)]
    Text,
}

/// Update the line count and the char index.
fn newline_callback(lex: &mut Lexer<Token>) -> Skip {
    lex.extras.pos.line += 1;
    lex.extras.pos.column = lex.span().end as u32;
    Skip
}

impl Display for Token {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Token::NewLine => writeln!(f),
            Token::MultiLineComments => write!(f, "/*"),
            Token::EndMultiLineComments => write!(f, "*/"),
            Token::Fn => write!(f, "fn"),
            Token::Return => write!(f, "return"),
            Token::Let => write!(f, "let"),
            Token::U64 => write!(f, "u64"),
            Token::U32 => write!(f, "u32"),
            Token::U16 => write!(f, "u16"),
            Token::U8 => write!(f, "u8"),
            Token::Int => write!(f, "int"),
            Token::Float => write!(f, "float"),
            Token::Char => write!(f, "char"),
            Token::Bool => write!(f, "bool"),
            Token::True => write!(f, "true"),
            Token::False => write!(f, "false"),
            Token::If => write!(f, "if"),
            Token::Else => write!(f, "else"),
            Token::While => write!(f, "while"),
            Token::LessThan => write!(f, "<"),
            Token::MoreThan => write!(f, ">"),
            Token::MoreThanEqual => write!(f, ">="),
            Token::LessThanEqual => write!(f, "<="),
            Token::Neq => write!(f, "!="),
            Token::EqEq => write!(f, "=="),
            Token::Eq => write!(f, "="),
            Token::Colon => write!(f, ":"),
            Token::SemiColon => write!(f, ";"),
            Token::Comma => write!(f, ","),
            Token::ParenOpen => write!(f, "("),
            Token::ParenClose => write!(f, ")"),
            Token::BracketOpen => write!(f, "["),
            Token::BracketClose => write!(f, "]"),
            Token::BraceOpen => write!(f, "{{"),
            Token::BraceClose => write!(f, "}}"),
            Token::Dot => write!(f, "."),
            Token::Carrot => write!(f, "^"),
            Token::Arrow => write!(f, "->"),
            Token::QuestionMark => write!(f, "?"),
            Token::Add => write!(f, "+"),
            Token::Sub => write!(f, "-"),
            Token::Mult => write!(f, "*"),
            Token::Div => write!(f, "/"),
            Token::Number => write!(f, "number"),
            Token::Identifier => write!(f, "identifier"),
            Token::Text => write!(f, "string"),
        }
    }
}
fn skip_multiline_comments(lex: &mut Lexer<Token>) -> Skip {
    let rest = lex.remainder();
    let mut depth = 1; // the first "/*" is already consumed
    let mut offset = 0;

    let end = loop {
        let tail = &rest[offset..];
        let Some(close) = tail.find("*/") else {
            lex.bump(rest.len());
            return Skip // unterminated comment
        };

        // `close + 1` so that "/*/" is read as an opening "/*"
        if let Some(open) = tail[..close + 1].find("/*") {
            depth += 1;
            offset += open + 2;
        } else {
            depth -= 1;
            if depth == 0 {
                break offset + close; // start of the final "*/"
            }
            offset += close + 2;
        }
    };

    // keep the position right across lines
    let body = &rest[..end];
    lex.extras.pos.line += body.matches('\n').count() as u32;
    if let Some(nl) = body.rfind('\n') {
        lex.extras.pos.column = (lex.span().end + nl + 1) as u32;
    }

    lex.bump(end + 2);
    Skip
}