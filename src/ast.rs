#[derive(Debug)]
pub struct Program(pub Vec<Instruction>);

#[derive(Debug)]
pub enum Instruction {
    Let(String),
    Input(String),
    Add(String, i64),
    Print(String),
    Goto(i64),
    If(Condition, Box<Instruction>),
}

#[derive(Debug)]
pub struct Condition {
    pub lhs: String,
    pub op: Op,
    pub rhs: i64,
}

#[derive(Debug)]
pub enum Op {
    Gt,
    Lt,
    Eq,
    Ge,
    Le,
}
