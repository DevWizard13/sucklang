use crate::ast::{self, Func};
use std::collections::HashMap;
use std::io;

struct Variables(Vec<HashMap<String, ast::Value>>);

impl Variables {
    fn new() -> Self {
        Variables(vec![HashMap::new()])
    }
    fn enter_scope(&mut self) {
        self.0.push(HashMap::new());
    }
    fn exit_scope(&mut self) {
        self.0.pop();
    }
    fn create(&mut self, name: String, val: ast::Value) {
        self.0.last_mut().unwrap().insert(name, val);
    }
    fn assign(&mut self, name: String, val: ast::Value) {
        for i in self.0.iter_mut().rev() {
            if let Some(v) = i.get_mut(&name) {
                *v = val;
                return;
            }
        }
    }
    fn get_mut(&mut self, name: String) -> Result<&mut ast::Value, ()> {
        for i in self.0.iter_mut().rev() {
            if let Some(v) = i.get_mut(&name) {
                return Ok(v);
            }
        }
        return Err(());
    }
    fn get(&self, name: String) -> Result<ast::Value, ()> {
        for i in self.0.iter().rev() {
            if let Some(v) = i.get(&name) {
                return Ok(v.clone());
            }
        }
        eprintln!("Failed to get var {}", name);
        return Err(());
    }
}

struct Functions {
    funcs: Vec<ast::Func>,
    idx: HashMap<String, usize>,
}

impl Functions {
    fn new() -> Self {
        Self {
            funcs: vec![],
            idx: HashMap::new(),
        }
    }
    fn create(&mut self, name: String, body: ast::Func) {
        self.funcs.push(body);
        self.idx.insert(name, self.funcs.len() - 1);
    }
    fn lambda(&mut self, body: ast::Func) -> usize {
        self.funcs.push(body);
        return self.funcs.len() - 1;
    }
    fn run(
        &mut self,
        index: usize,
        vars: &mut Variables,
        params: Vec<ast::Value>,
        labels: &mut HashMap<String, i64>,
        i: &mut usize,
    ) -> ast::Value {
        exec_block(self.funcs[index].clone(), vars, params, i, labels, self)
    }
    fn run_name(
        &mut self,
        name: &str,
        vars: &mut Variables,
        params: Vec<ast::Value>,
        labels: &mut HashMap<String, i64>,
        i: &mut usize,
    ) -> ast::Value {
        self.run(self.idx[name], vars, params, labels, i)
    }
    fn get(&self, idx: &usize) -> ast::Func {
        self.funcs[*idx].clone()
    }
    fn try_get_name(&self, name: &str) -> Option<ast::Func> {
        match self.idx.get(name) {
            Some(i) => Some(self.get(i)),
            None => None,
        }
    }
    fn get_name(&self, name: &str) -> ast::Func {
        let i = self.idx[name];
        self.get(&i)
    }
    fn try_get_idx(&self, name: &str) -> Option<&usize> {
        self.idx.get(name)
    }
}

pub fn run(code: ast::Program) {
    let mut vars = Variables::new();
    let mut labels: HashMap<String, i64> = HashMap::new();
    let mut funcs = Functions::new();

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
    vars: &mut Variables,
    labels: &mut HashMap<String, i64>,
    funcs: &mut Functions,
    ret: &mut ast::Value,
) {
    match ln {
        ast::Instruction::Label(name) => {
            labels.insert(name.to_owned(), i.to_owned() as i64);
        }
        ast::Instruction::Let(nv) => {
            vars.create(nv.to_owned(), ast::Value::Int(0));
        }
        ast::Instruction::Sub(var, val) => {
            if let ast::Value::Int(i_val) = *vars.get_mut(var.to_owned()).expect("var not found") {
                let next_val = ast::Value::Int(i_val - val);
                vars.assign(var.to_owned(), next_val);
            } else {
                panic!(
                    "Attempted to add to variable {}, which is not an int but type {:?}",
                    var,
                    *vars.get_mut(var.to_owned()).expect("var not found")
                )
            }
        }
        ast::Instruction::Add(var, val) => {
            if let ast::Value::Int(i_val) = *vars.get_mut(var.to_owned()).expect("var not found") {
                *vars.get_mut(var.to_owned()).expect("var not found") =
                    ast::Value::Int(i_val + val);
            } else {
                panic!(
                    "Attempted to add to variable {}, which is not an int but type {:?}",
                    var,
                    *vars.get_mut(var.to_owned()).expect("var not found")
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
            *vars.get_mut(var.clone()).expect("var not found") = ast::Value::Int(newnum);
        }
        ast::Instruction::If(cond, inst) => {
            if condition_eval(cond, vars) {
                exec_block(
                    ast::Func::no_params(inst.clone()),
                    vars,
                    vec![],
                    i,
                    labels,
                    funcs,
                );
            }
        }
        ast::Instruction::Print(var) => {
            let to_print = match var {
                ast::Expr::Func(name) => funcs.run_name(name, vars, vec![], labels, i),
                ast::Expr::Variable(name) => vars.get(name.to_string()).unwrap().clone(),
                ast::Expr::Literal(lit) => lit.clone(),
            };
            println!("{:?}", to_print);
        }
        ast::Instruction::Func { name, params, body } => {
            funcs.create(
                name.clone(),
                ast::Func::from_vals(body.0.clone(), params.to_owned()),
            );
        }
        ast::Instruction::Call(call) => {
            exec_block(
                get_func(&call.name, vars, funcs),
                vars,
                call.params
                    .iter()
                    .map(|s| vars.get(s.clone()).expect("Couldn't find variable"))
                    .collect(),
                i,
                labels,
                funcs,
            );
        }
        ast::Instruction::Return(expr) => {
            let res = eval(expr.clone(), vars, i, funcs, labels);
            *ret = res.clone();
        }
        ast::Instruction::For(itr, blk) => {
            if let ast::Value::Int(n) = eval(itr.clone(), vars, i, funcs, labels) {
                for _ in 0..n {
                    exec_block(Func::no_params(blk.clone()), vars, vec![], i, labels, funcs);
                }
            } else {
                panic!("Tried to iterate by non-integer {:?} in a for loop", itr)
            }
        }
        ast::Instruction::While(cnd, blk) => {
            while condition_eval(cnd, vars) {
                exec_block(Func::no_params(blk.clone()), vars, vec![], i, labels, funcs);
            }
        }
        ast::Instruction::Assign(name, val) => {
            let newval = eval(val.to_owned(), vars, i, funcs, labels);
            vars.assign(name.to_string(), newval);
        }
    };
}

fn exec_block(
    code: ast::Func,
    vars: &mut Variables,
    params: Vec<ast::Value>,
    i: &mut usize,
    labels: &mut HashMap<String, i64>,
    funcs: &mut Functions,
) -> ast::Value {
    vars.enter_scope();
    for (i, e) in params.iter().enumerate() {
        vars.create(code.params[i].clone(), e.clone());
    }
    let mut j = 0;
    let mut ret_val = ast::Value::Nil;
    loop {
        match code.body.get(j) {
            None => {
                vars.exit_scope();
                return ast::Value::Nil;
            }
            Some(ln) => {
                eval_instruction(ln, i, vars, labels, funcs, &mut ret_val);
                if ret_val != ast::Value::Nil {
                    vars.exit_scope();
                    return ret_val;
                }
            }
        }
        j += 1;
    }
}

fn condition_eval(cond: &ast::Condition, vars: &mut Variables) -> bool {
    let lhs = if let ast::Value::Int(v) = vars.get(cond.lhs.clone()).unwrap() {
        v
    } else {
        panic!(
            "Attempted to use a non-integer value for condition: {:?}",
            vars.get(cond.lhs.clone())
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
    vars: &mut Variables,
    i: &mut usize,
    funcs: &mut Functions,
    labels: &mut HashMap<String, i64>,
) -> ast::Value {
    match ex {
        ast::Expr::Literal(v) => v.clone(),
        ast::Expr::Variable(name) => match vars.get(name.clone()) {
            Ok(v) => v.clone(),
            Err(_) => panic!(
                "ERROR: attempted to acces variable '{}', which doesn't exist",
                name.clone()
            ),
        },
        ast::Expr::Func(ref f) => match funcs.try_get_name(f.as_str()) {
            Some(func) => {
                let fn_body = func.clone();
                exec_block(fn_body, vars, vec![], i, labels, funcs)
            }
            None => {
                if let ast::Value::Lambda(l) = vars.get(f.to_string()).unwrap() {
                    exec_block(l, vars, vec![], i, labels, funcs)
                } else {
                    panic!("Attempted to call non-function {:?} as a function", ex)
                }
            }
        },
    }
}

pub fn eval_lambda(
    lambda: ast::Func,
    fns: &mut Functions,
    vars: &mut Variables,
    params: Vec<ast::Value>,
    labels: &mut HashMap<String, i64>,
    i: &mut usize,
    funcs: &mut Functions,
) -> ast::Value {
    let idx = fns.lambda(lambda);
    fns.run(idx, vars, params, labels, i)
}

fn find_func(name: &str, vars: &mut Variables, funcs: &mut Functions) -> usize {
    match funcs.try_get_idx(name) {
        Some(f) => f.to_owned(),
        None => {
            if let ast::Value::Lambda(f) = vars.get(name.to_string()).expect("can't get lambda var")
            {
                funcs.lambda(f)
            } else {
                panic!("No such function or lambda: {}", name)
            }
        }
    }
}

fn get_func(name: &str, vars: &mut Variables, funcs: &mut Functions) -> ast::Func {
    let i = find_func(name, vars, funcs);
    funcs.get(&i)
}
