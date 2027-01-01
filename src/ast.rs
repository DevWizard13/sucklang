#[derive(Debug, Clone, PartialEq)]
pub struct Program(pub Vec<Instruction>);

#[derive(Debug, Clone, PartialEq)]
pub struct Block(pub Vec<Instruction>);

#[derive(Debug, Clone, PartialEq)]
pub struct Func {
    pub params: Vec<String>,
    pub body: Vec<Instruction>,
}

impl Func {
    pub fn from_vals(body: Vec<Instruction>, params: Vec<String>) -> Self {
        Self { params, body }
    }
    pub fn no_params(body: Block) -> Self {
        Self {
            body: body.0,
            params: vec![],
        }
    }
    pub fn from_inst(dec: Instruction) -> Result<Self, Instruction> {
        if let Instruction::Func {
            name: _,
            params,
            body,
        } = dec
        {
            Ok(Self {
                params,
                body: body.0,
            })
        } else {
            eprintln!(
                "Tried to creat a func from instruction {:?} and failed",
                dec
            );
            Err(dec)
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Call {
    pub name: String,
    pub params: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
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
    Call(Call),
    Return(Expr),
    While(Condition, Block),
    For(Expr, Block),
    Assign(String, Expr),
}

#[derive(Debug, Clone, PartialEq)]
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
    Lambda(Func),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Condition {
    pub lhs: String,
    pub op: Op,
    pub rhs: i64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Op {
    Gt,
    Lt,
    Eq,
    Ge,
    Le,
}
