use crate::ast;
use std::collections::HashMap;
use std::io;

pub fn run(code: ast::Program) {
    let mut vars: HashMap<String, i64> = HashMap::new();
    let mut labels: HashMap<String, i64> = HashMap::new();
    let mut funcs: HashMap<String, ast::Block> = HashMap::new();

    let mut i = 0;
    loop {
        match code.0.get(i) {
            None => return,
            Some(ln) => eval_instruction(ln, &mut i, &mut vars, &mut labels, &mut funcs),
        }
        i += 1;
    }
}

fn eval_instruction(
    ln: &ast::Instruction,
    i: &mut usize,
    vars: &mut HashMap<String, i64>,
    labels: &mut HashMap<String, i64>,
    funcs: &mut HashMap<String, ast::Block>,
) {
    match ln {
        ast::Instruction::Label(name) => {
            labels.insert(name.to_owned(), i.to_owned() as i64);
        }
        ast::Instruction::Let(nv) => {
            vars.insert(nv.to_owned(), 0);
        }
        ast::Instruction::Add(var, val) => {
            *vars.get_mut(&var.to_owned()).expect("var not found") += val;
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
            *vars.get_mut(var).expect("var not found") = newnum;
        }
        ast::Instruction::If(cond, inst) => {
            if condition_eval(cond, &vars) {
                eval_instruction(inst, i, vars, labels, funcs);
            }
        }
        ast::Instruction::Print(var) => {
            println!("{}", vars[var.as_str()]);
        }
        ast::Instruction::Func { name, body } => {
            funcs.insert(name.to_owned(), body.clone());
        }
        ast::Instruction::Call(name) => {
            exec_block(funcs[name].clone(), vars, labels, funcs);
        }
    };
}

fn exec_block(
    code: ast::Block,
    vars: &mut HashMap<String, i64>,
    labels: &mut HashMap<String, i64>,
    funcs: &mut HashMap<String, ast::Block>,
) {
    let mut i = 0;
    loop {
        match code.0.get(i) {
            None => return,
            Some(ln) => eval_instruction(ln, &mut i, vars, labels, funcs),
        }
        i += 1;
    }
}

fn condition_eval(cond: &ast::Condition, vars: &HashMap<String, i64>) -> bool {
    match cond.op {
        ast::Op::Eq => vars[cond.lhs.as_str()] == cond.rhs,
        ast::Op::Gt => vars[cond.lhs.as_str()] > cond.rhs,
        ast::Op::Lt => vars[cond.lhs.as_str()] < cond.rhs,
        ast::Op::Ge => vars[cond.lhs.as_str()] >= cond.rhs,
        ast::Op::Le => vars[cond.lhs.as_str()] <= cond.rhs,
    }
}
