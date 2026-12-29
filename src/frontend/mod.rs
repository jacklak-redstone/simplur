pub mod ast;

use std::collections::HashMap;

lalrpop_util::lalrpop_mod!(
    pub grammar,
    "/frontend/grammar.rs"
);

#[derive(Debug)]
pub struct Program {
    pub functions: HashMap<String, ast::Fn>,
}

pub fn parse_program(source: &str) -> Result<Program, String> {
    let functions = grammar::ProgramParser::new()
        .parse(source)
        .map_err(|e| e.to_string())?;

    let mut function_map = HashMap::new();

    for function in functions {
        let name = function.name.as_str().to_string();

        if function_map.insert(name.clone(), function).is_some() {
            return Err(format!("Duplicate function: {}", name));
        }
    }

    Ok(Program {
        functions: function_map,
    })
}

#[allow(unused)]
pub fn parse_statement(
    input: &str,
) -> Result<ast::Stmt, lalrpop_util::ParseError<usize, lalrpop_util::lexer::Token<'_>, &'static str>>
{
    grammar::StatementParser::new().parse(input)
}

#[allow(unused)]
pub fn parse_block(
    input: &str,
) -> Result<ast::Block, lalrpop_util::ParseError<usize, lalrpop_util::lexer::Token<'_>, &'static str>>
{
    grammar::BlockParser::new().parse(input)
}

#[allow(unused)]
pub fn parse_condition(
    input: &str,
) -> Result<ast::Cond, lalrpop_util::ParseError<usize, lalrpop_util::lexer::Token<'_>, &'static str>>
{
    grammar::CondParser::new().parse(input)
}

#[allow(unused)]
pub fn parse_function(
    input: &str,
) -> Result<ast::Fn, lalrpop_util::ParseError<usize, lalrpop_util::lexer::Token<'_>, &'static str>>
{
    grammar::FunctionParser::new().parse(input)
}
