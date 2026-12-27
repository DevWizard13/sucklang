use crate::ast;
use parsall::{
    format::{Format, Whitespace},
    *,
};

impl Format for Sucklang {
    type Input = str;
    type Context = ();
}

impl Whitespace for Sucklang {
    type Whitespace = Silent<Sep>;
}

parsers! {
    #![format(Sucklang)]

    pub Sucklang -> ast::Program { Sep, @i=Instruction.delim_by(Newln).collect().dbg(), ";".pad()
        => ast::Program(i)}
    pub Instruction -> ast::Instruction {
        "let".pad(), @v=Var.slice() => ast::Instruction::Let(v.to_string());
        "input".pad(), @v=Var.slice() => ast::Instruction::Input(v.to_string());
        "add".pad(), @lhs=Var.slice(), Sep, @rhs=Digits.slice()
            => ast::Instruction::Add(lhs.parse().unwrap(), rhs.parse().unwrap());
        "print".pad(), @v=Var.slice() => ast::Instruction::Print(v.to_string());
        "if".pad(), @cnd=Condition.wrapped("(", ")").pad(), @inst=Instruction
            => ast::Instruction::If(cnd, Box::new(inst));
        "goto".pad(), @ln=Var.slice() => ast::Instruction::Goto(ln.to_string());
        "label".pad(), @name=Var.slice().pad()
            => ast::Instruction::Label(name.to_string());
        "fn", Sep, @name=Var.slice(), Sep, @body=Block
            => ast::Instruction::Func { name: name.to_string(), body };
        "call".pad(), @name=Var.slice() => ast::Instruction::Call(name.to_string())
    }

    Condition -> ast::Condition {@lhs=Var.slice(), Sep, @op=BoolOp, Sep, @rhs=Digits.slice()
        => ast::Condition{ lhs: lhs.parse().unwrap(), op, rhs: rhs.parse().unwrap() }}

    Digits { ('0'..='9').rep() }
    Var { char_filter("", |c| !char::is_ascii_whitespace(&c) && c != ';').rep() }

    Block -> ast::Block { @i=(Instruction.delim_by(Newln).collect(), "'".pad()).pad().wrapped("{", "}")
        => ast::Block(i) }
    BoolOp -> ast::Op {
        ">" => ast::Op::Gt;
        "<" => ast::Op::Lt;
        "==" => ast::Op::Eq;
        ">=" => ast::Op::Ge;
        "<=" => ast::Op::Le;
    }
    Newln {";".pad()}
}

/*
let x;
input x;
x += 1;
print x;
goto 2 if x < 10;
*/

/*
let x;
input x;
add x 1;
print x;
if (x > 10) goto 2;
*/
