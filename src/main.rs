use parsall::Parser;

mod ast;
mod parser;
mod rt;

fn main() {
    let ast = parser::Sucklang
        .try_match_full("let x;input x;label l;add x 1;print x;if (x < 10) goto l;");
    //.try_match_full("let x;input x");
    match ast {
        Ok(a) => rt::run(a),
        Err(e) => println!("{:?}", e),
    }
}
