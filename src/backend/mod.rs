use crate::frontend::Program;
use crate::frontend::ast::Stmt::URCL;
use crate::frontend::ast::{Stmt::*, *};

use data_encoding::BASE32_NOPAD;
use rand::RngExt;
use std::collections::{HashMap, VecDeque};

#[derive(Debug)]
struct CompilerState {
    locals: VecDeque<HashMap<String, (usize, String)>>, // stack offset, type
}

impl CompilerState {
    fn new() -> CompilerState {
        CompilerState {
            locals: VecDeque::new(),
        }
    }

    fn inc_all(&mut self) {
        for ctx in &mut self.locals {
            for (var, (idx, ty)) in ctx.clone() {
                ctx.insert(var.to_string(), (idx + 1usize, ty.to_string()));
            }
        }
    }

    fn sub_all(&mut self, amount: usize) {
        for ctx in &mut self.locals {
            for (var, (idx, ty)) in ctx.clone() {
                ctx.insert(
                    var.to_string(),
                    (idx.saturating_sub(amount), ty.to_string()),
                );
            }
        }
    }

    fn add_local_state(&mut self) {
        self.locals.push_front(HashMap::new());
    }

    fn remove_local_state(&mut self) -> usize {
        let Some(hm) = self.locals.pop_front() else {
            return 0;
        };

        self.sub_all(hm.len());

        return hm.len();
    }

    fn add_variable(&mut self, name: String, ty: String) {
        if self.locals.is_empty() {
            return;
        }

        self.inc_all();

        if let Some(f) = self.locals.front_mut() {
            f.insert(name, (0, ty));
        }
    }

    fn get_variable(&self, name: String) -> Option<(usize, String)> {
        if self.locals.is_empty() {
            return None;
        }

        for ctx in &self.locals {
            if let Some(v) = ctx.get(&name) {
                return Some(v.clone());
            }
        }

        return None;
    }
}

pub fn compile_program(program: Program) -> Result<String, String> {
    let mut compiled = String::new();

    let mut functions = program.functions.clone();

    let main = functions
        .remove("main")
        .ok_or("Program is missing main()")?;

    let code = function_codegen(main)?;

    compiled.push_str(".main\n");
    compiled.push_str(&code);
    compiled.push_str("\n");

    for (name, fun) in functions {
        let code = function_codegen(fun)?;
        compiled.push_str(&format!(".{}\n", name));
        compiled.push_str(&code);
        compiled.push_str("\n");
    }

    Ok(compiled)
}

fn function_codegen(fun: Fn) -> Result<String, String> {
    let mut code = String::new();
    let mut state = CompilerState::new();

    state.add_local_state();

    code.push_str("MOV R3 SP\n"); // copy SP

    for (i, (var, ty)) in fun.params.iter().enumerate() {
        code.push_str(&format!("LLOD R1 R3 {}\n", i + 1));
        code.push_str("PSH R1\n");
        state.add_variable(var.0.clone(), ty.0.clone());
    }

    code.push_str(&block_codegen(fun.block, &mut state)?);

    for _ in 0..state.remove_local_state() {
        code.push_str("POP R0\n");
    }

    if fun.name.as_str() != "main" {
        code.push_str("RET");
    } else {
        code.push_str("HLT");
    }

    Ok(code)
}

fn block_codegen(block: Block, state: &mut CompilerState) -> Result<String, String> {
    let mut code = String::new();

    for statement in block.stmts {
        match statement {
            URCL { code: c } => {
                code.push_str(&c);
                code.push_str("\n");
            }
            Declare {
                name,
                ty,
                mutable: _,
            } => {
                code.push_str("PSH R0\n");
                state.add_variable(name.0, ty.0);
            }
            DeclareAndAssign {
                ty,
                name,
                expr,
                mutable: _,
            } => {
                code.push_str(&expr_codegen(expr, state)?);
                code.push_str("PSH R1\n");
                state.add_variable(name.0, ty.0);
            }
            SideEffect { expr } => {
                code.push_str(&expr_codegen(expr, state)?);
            }
            Return { expr } => {
                code.push_str(&expr_codegen(expr, state)?);

                for _ in 0..state.remove_local_state() {
                    code.push_str("POP R0\n");
                }

                code.push_str("RET\n");
            }
            _ => {}
        }
    }

    for _ in 0..state.remove_local_state() {
        code.push_str("POP R0\n");
    }

    Ok(code)
}

fn expr_codegen(expr: Expr, state: &mut CompilerState) -> Result<String, String> {
    let mut code = String::new();

    match expr {
        Expr::LitNum(n) => {
            code.push_str(&format!("IMM R1 {}\n", n));
        }
        Expr::Call(name, params) => {
            let mut times = 0;
            state.inc_all();
            state.inc_all();
            code.push_str("PSH R2\nPSH R3\n"); // save
            for ex in params {
                code.push_str(&expr_codegen(ex, state)?);
                code.push_str("PSH R1\n");
                state.inc_all();
                times += 1;
            }
            code.push_str(&format!("CAL .{}\n", name.0)); // result in R1
            code.push_str("POP R3\nPOP R2\n"); // reload
            state.sub_all(2 + times);
        }
        Expr::Variable(name) => {
            let Some((idx, _)) = state.get_variable(name.0.clone()) else {
                return Err(format!("no variable named {}", name.0.clone()));
            };

            code.push_str(&format!("LLOD R1 SP {}\n", idx));
        }
        Expr::Add(lhs, rhs) => {
            code.push_str(&expr_codegen(*lhs, state)?);
            state.inc_all();

            code.push_str("PSH R1\n");
            code.push_str(&expr_codegen(*rhs, state)?);
            code.push_str("MOV R2 R1\n");

            state.sub_all(1);
            code.push_str("POP R1\n");
            code.push_str("ADD R1 R1 R2\n");
        }
        Expr::Sub(lhs, rhs) => {
            code.push_str(&expr_codegen(*lhs, state)?);
            state.inc_all();

            code.push_str("PSH R1\n");
            code.push_str(&expr_codegen(*rhs, state)?);
            code.push_str("MOV R2 R1\n");

            state.sub_all(1);
            code.push_str("POP R1\n");
            code.push_str("SUB R1 R1 R2\n");
        }
        _ => Err(format!("unknown expr: {expr:#?}"))?,
    }

    Ok(code)
}

fn generate_base32() -> String {
    let mut bytes = [0u8; 16]; // 128 bits
    rand::rng().fill(&mut bytes);

    BASE32_NOPAD.encode(&bytes)
}
