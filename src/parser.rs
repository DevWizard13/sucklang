use crate::ast;
use parsall::*;

parsers! {
    pub Sucklang -> ast::Program { Sep, @i=Instructions => ast::Program(i)}
    pub Instructions -> Vec<ast::Instruction>
        { (Instruction.delim_by(Newln).collect(), Newln.drop()).opt_default()}
    pub Instruction -> ast::Instruction {
        @v=Var.slice(), "=".pad(), @e=Expr => ast::Instruction::Assign(v.to_string(), e);
        "let".pad(), @v=Var.slice() => ast::Instruction::Let(v.to_string());
        "input".pad(), @v=Var.slice() => ast::Instruction::Input(v.to_string());
        "add".pad(), @lhs=Var.slice(), Sep, @rhs=Digits.slice()
            => ast::Instruction::Add(lhs.parse().unwrap(), rhs.parse().unwrap());
        "sub".pad(), @lhs=Var.slice(), Sep, @rhs=Digits.slice()
            => ast::Instruction::Sub(lhs.parse().unwrap(), rhs.parse().unwrap());
        "print".pad(), @v=Expr => ast::Instruction::Print(v);
        "if".pad(), @cnd=Condition.wrap("(", ")").pad(), @inst=Block
            => ast::Instruction::If(cnd, inst);
        "goto".pad(), @ln=Var.slice() => ast::Instruction::Goto(ln.to_string());
        "label".pad(), @name=Var.slice().pad()
            => ast::Instruction::Label(name.to_string());
        "fn", Sep, @name=Var.slice(), @params=Params, Sep, @body=Block
            => ast::Instruction::Func {
                name: name.to_string(),
                body,
                params: params
            };
        "call".pad(), @c=Call => ast::Instruction::Call(c);
        "return".pad(), @v=Expr => ast::Instruction::Return(v);
        "for".pad(), @i=Expr, Sep, @b=Block => ast::Instruction::For(i, b);
        "while".pad(), @cnd=Condition.wrap("(", ")").pad(), @inst=Block
            => ast::Instruction::While(cnd, inst);
    }

    Call -> ast::Call { @name=Var.slice(), @params=Params => ast::Call{ name: name.to_string(), params }}
    Params -> Vec<String> { VarSlice.delim_by(Comma).opt().collect::<Vec<String>>().wrap("(", ")") }
    Expr -> ast::Expr {
        @v=Value => ast::Expr::Literal(v);
        @v=Var.slice(), "()" => ast::Expr::Func(v.to_string());
        @v=Var.slice() => ast::Expr::Variable(v.to_string());
    }
    Value -> ast::Value {
        @params=Params, Sep, @body=Block => ast::Value::Lambda(ast::Func{params, body: body.0});
        '"', @s=char_filter(|c: char| !&c.is_ascii_whitespace()).rep().slice(), '"'
            => ast::Value::Str(str::to_string(s));
        @d=(Digits, ".", Digits.opt()).slice()
            => ast::Value::Float(d.parse().expect("failed to parse float"));
        @d=Digits.slice() => ast::Value::Int(d.parse().expect("failed to parse int"));
        "true" => ast::Value::Bool(true);
        "false" => ast::Value::Bool(false);
    }
    Condition -> ast::Condition {@lhs=Var.slice(), Sep, @op=BoolOp, Sep, @rhs=Digits.slice()
        => ast::Condition{ lhs: lhs.parse().unwrap(), op, rhs: rhs.parse().unwrap() }}

    Digits { ('-'.opt(), '0'..='9').rep() }
    Var { char_filter(|c| matches!(c, 'a'..='z' | 'A'..='Z' | '_')).rep() }
    VarSlice -> String { Var.slice().map(|s| s.to_string()) }

    Block -> ast::Block { @i=Instructions.pad().wrap("{", "}")
        => ast::Block(i) }
    BoolOp -> ast::Op {
        ">" => ast::Op::Gt;
        "<" => ast::Op::Lt;
        "==" => ast::Op::Eq;
        ">=" => ast::Op::Ge;
        "<=" => ast::Op::Le;
    }
    Newln {";".then(Sep.opt()).or(";".pad().silent()) }
    Comma {",".then(Sep.opt()).or(",".pad().silent()) }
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
