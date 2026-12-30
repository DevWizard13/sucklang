use parsall::*;

mod ast;
mod parser;
mod rt;

fn main() {
    let ln = include_str!("../programs/loop_test.suck");
    let ast = parser::Sucklang.try_match_full(ln);
    match ast {
        Ok(a) => rt::run(a),
        Err(e) => println!("\n{}", pretty::pretty(e, &ln)),
    }
}
