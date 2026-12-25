#[derive(Debug)]
pub struct Program(pub Vec<Instruction>);

#[derive(Debug)]
pub enum Instruction {
    Label(String),
    Let(String),
    Input(String),
    Add(String, i64),
    Print(String),
    Goto(String),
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
