#[derive(Debug, Clone)]
pub struct Program(pub Vec<Instruction>);

#[derive(Debug, Clone)]
pub struct Block(pub Vec<Instruction>);

#[derive(Debug, Clone)]
pub enum Instruction {
    Label(String),
    Func { name: String, body: Block },
    Let(String),
    Input(String),
    Add(String, i64),
    Print(String),
    Goto(String),
    If(Condition, Box<Instruction>),
    Call(String),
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
