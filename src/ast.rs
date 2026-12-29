#[derive(Debug, Clone)]
pub struct Program(pub Vec<Instruction>);

#[derive(Debug, Clone)]
pub struct Block(pub Vec<Instruction>);

#[derive(Debug, Clone)]
pub enum Instruction {
    Label(String),
    Func {
        name: String,
        params: Vec<String>,
        body: Block,
    },
    Let(String),
    Input(String),
    Add(String, i64),
    Sub(String, i64),
    Print(Expr),
    Goto(String),
    If(Condition, Block),
    Call(String),
    Return(Expr),
}

#[derive(Debug, Clone)]
pub enum Expr {
    Literal(Value),
    Variable(String),
    Func(String),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Nil,
    Int(i64),
    Str(String),
    Float(f64),
    Bool(bool),
}

#[derive(Debug, Clone)]
pub struct Condition {
    pub lhs: String,
    pub op: Op,
    pub rhs: i64,
}

#[derive(Debug, Clone)]
pub enum Op {
    Gt,
    Lt,
    Eq,
    Ge,
    Le,
}
