use parsall::Parser;

mod ast;
mod parser;
mod rt;

fn main() {
    let ast = parser::Sucklang
        // .try_match_full(
        //    "let x;fn print_five {print x;};input x;label l;add x 1;print x;if (x < 10) goto l;call print_five;",
        //);
        .try_match_full("fn hi {let x; print x;}");
    match ast {
        Ok(a) => rt::run(a),
        Err(e) => println!("{:?}", e),
    }
}
