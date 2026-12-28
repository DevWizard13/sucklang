use crate::ast;
use std::collections::HashMap;
use std::io;

pub fn run(code: ast::Program) {
    let mut vars: HashMap<String, ast::Value> = HashMap::new();
    let mut labels: HashMap<String, i64> = HashMap::new();
    let mut funcs: HashMap<String, ast::Block> = HashMap::new();

    let mut i = 0;
    let mut ret_val = ast::Value::Nil;
    loop {
        match code.0.get(i) {
            None => return,
            Some(ln) => {
                eval_instruction(ln, &mut i, &mut vars, &mut labels, &mut funcs, &mut ret_val);
                if ret_val != ast::Value::Nil {
                    println!("{:?}", ret_val);
                    return;
                }
            }
        }
        i += 1;
    }
}

fn eval_instruction(
    ln: &ast::Instruction,
    i: &mut usize,
    vars: &mut HashMap<String, ast::Value>,
    labels: &mut HashMap<String, i64>,
    funcs: &mut HashMap<String, ast::Block>,
    ret: &mut ast::Value,
) {
    match ln {
        ast::Instruction::Label(name) => {
            labels.insert(name.to_owned(), i.to_owned() as i64);
        }
        ast::Instruction::Let(nv) => {
            vars.insert(nv.to_owned(), ast::Value::Int(0));
        }
        ast::Instruction::Sub(var, val) => {
            if let ast::Value::Int(i_val) = *vars.get_mut(&var.to_owned()).expect("var not found") {
                *vars.get_mut(&var.to_owned()).expect("var not found") =
                    ast::Value::Int(i_val - val);
            } else {
                panic!(
                    "Attempted to add to variable {}, which is not an int but type {:?}",
                    var,
                    *vars.get_mut(&var.to_owned()).expect("var not found")
                )
            }
        }
        ast::Instruction::Add(var, val) => {
            if let ast::Value::Int(i_val) = *vars.get_mut(&var.to_owned()).expect("var not found") {
                *vars.get_mut(&var.to_owned()).expect("var not found") =
                    ast::Value::Int(i_val + val);
            } else {
                panic!(
                    "Attempted to add to variable {}, which is not an int but type {:?}",
                    var,
                    *vars.get_mut(&var.to_owned()).expect("var not found")
                )
            }
        }
        ast::Instruction::Goto(line) => {
            *i = labels[line.as_str()] as usize;
        }
        ast::Instruction::Input(var) => {
            let mut newval = String::new();
            println!("Input value for {}", var);
            io::stdin()
                .read_line(&mut newval)
                .expect("can't read stdin");
            let newnum: i64 = newval.trim().parse().expect("not a number");
            *vars.get_mut(var).expect("var not found") = ast::Value::Int(newnum);
        }
        ast::Instruction::If(cond, inst) => {
            if condition_eval(cond, &vars) {
                exec_block(inst.clone(), vars, i, labels, funcs);
            }
        }
        ast::Instruction::Print(var) => {
            let to_print = match var {
                ast::Expr::Func(name) => exec_block(funcs[name].clone(), vars, i, labels, funcs),
                ast::Expr::Variable(name) => vars[name.as_str()].clone(),
                ast::Expr::Literal(lit) => lit.clone(),
            };
            println!("{:?}", to_print);
        }
        ast::Instruction::Func { name, body } => {
            funcs.insert(name.to_owned(), body.clone());
        }
        ast::Instruction::Call(name) => {
            exec_block(funcs[name].clone(), vars, i, labels, funcs);
        }
        ast::Instruction::Return(expr) => {
            let res = eval(expr.clone(), vars, i, funcs, labels);
            *ret = res.clone();
        }
    };
}

fn exec_block(
    code: ast::Block,
    vars: &mut HashMap<String, ast::Value>,
    i: &mut usize,
    labels: &mut HashMap<String, i64>,
    funcs: &mut HashMap<String, ast::Block>,
) -> ast::Value {
    let mut j = 0;
    let mut ret_val = ast::Value::Nil;
    loop {
        match code.0.get(j) {
            None => return ast::Value::Nil,
            Some(ln) => {
                eval_instruction(ln, i, vars, labels, funcs, &mut ret_val);
                if ret_val != ast::Value::Nil {
                    return ret_val;
                }
            }
        }
        j += 1;
    }
}

fn condition_eval(cond: &ast::Condition, vars: &HashMap<String, ast::Value>) -> bool {
    let lhs = if let ast::Value::Int(v) = vars[cond.lhs.as_str()] {
        v
    } else {
        panic!(
            "Attempted to use a non-integer value for condition: {:?}",
            vars[cond.lhs.as_str()]
        )
    };

    match cond.op {
        ast::Op::Eq => lhs == cond.rhs,
        ast::Op::Gt => lhs > cond.rhs,
        ast::Op::Lt => lhs < cond.rhs,
        ast::Op::Ge => lhs >= cond.rhs,
        ast::Op::Le => lhs <= cond.rhs,
    }
}

fn eval(
    ex: ast::Expr,
    vars: &mut HashMap<String, ast::Value>,
    i: &mut usize,
    funcs: &mut HashMap<String, ast::Block>,
    labels: &mut HashMap<String, i64>,
) -> ast::Value {
    match ex {
        ast::Expr::Literal(v) => v.clone(),
        ast::Expr::Variable(name) => match vars.get(&name) {
            Some(v) => v.clone(),
            None => panic!(
                "ERROR: attempted to acces variable '{}', which doesn't exist",
                name
            ),
        },
        ast::Expr::Func(f) => {
            let fn_body = funcs[f.as_str()].clone();
            exec_block(fn_body, vars, i, labels, funcs)
        }
    }
}
