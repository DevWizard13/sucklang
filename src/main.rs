use parsall::*;

mod ast;
mod parser;
mod rt;

fn main() {
    //let ln = "fn hi {let x; print x;};";
    let ln = "let x;fn print_five {print x; };input x;label l;add x 1;print x;if (x < 10) {goto l; };call print_five;";
    //let ln = "fn ret_five { return -5; }; print ret_five();";
    //let ln = "let x; add x 50; if (x > 1) { print 55; };";
    //let ln = "print 1;";
    //let ln = "
    //let y;fn test {
    //	print y;
    //	let x;
    // 	input x;
    //  	print x;
    //};
    //input y;
    //print y;
    //call test;
    //print x;
    //";
    let ast = parser::Sucklang.try_match_full(ln);
    match ast {
        Ok(a) => rt::run(a),
        Err(e) => println!("\n{}", pretty::pretty(e, &ln)),
    }
}
