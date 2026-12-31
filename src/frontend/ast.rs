#[derive(Debug, Clone)]
#[allow(unused)]
pub enum Stmt {
    Declare {
        ty: Ident,
        name: Ident,
        mutable: bool,
    },
    DeclareAndAssign {
        ty: Ident,
        name: Ident,
        expr: Expr,
        mutable: bool,
    },
    Assign {
        name: Ident,
        expr: Expr,
    },
    Return {
        expr: Expr,
    },
    SideEffect {
        expr: Expr,
    },
    If {
        cond: Cond,
        block: Block,
    },
    While {
        cond: Cond,
        block: Block,
    },
    URCL {
        code: String,
    },
}

#[derive(Debug, Clone)]
#[allow(unused)]
pub struct Fn {
    pub name: Ident,
    pub ty: Ident,
    pub params: Vec<(Ident, Ident)>,
    pub block: Block,
}

#[derive(Debug, Clone)]
#[allow(unused)]
pub enum Expr {
    Add(Box<Expr>, Box<Expr>),
    Sub(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Div(Box<Expr>, Box<Expr>),
    Call(Ident, Vec<Expr>),
    LitNum(i128),
    Variable(Ident),
    String(String),
}

#[derive(Debug, Clone)]
#[allow(unused)]
pub enum Cond {
    And(Box<Cond>, Box<Cond>),
    Or(Box<Cond>, Box<Cond>),
    Not(Box<Cond>),
    Eq(Box<Expr>, Box<Expr>),
    Neq(Box<Expr>, Box<Expr>),
    Lt(Box<Expr>, Box<Expr>),
    Gt(Box<Expr>, Box<Expr>),
    Lte(Box<Expr>, Box<Expr>),
    Gte(Box<Expr>, Box<Expr>),
}

#[derive(Debug, Clone)]
#[repr(transparent)]
pub struct Block {
    pub stmts: Vec<Stmt>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Ident(pub String);

#[allow(unused)]
impl Ident {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}
