mod interpreter;
mod lexer;
mod parser;

use interpreter::eval::run;
use lexer::lexer::Lexer;
use parser::parser::Parser;

fn main() {
    let source = "\
fn fact(n) {
    if n <= 1 {
        return 1
    }
    return n * fact(n - 1)
}

let i = 1
while i <= 6 {
    print fact(i)
    i = i + 1
}";

    println!("Rynix v0.1.0 — running program:\n{}\n", source);

    let mut lex = Lexer::new(source);
    let tokens = match lex.tokenize() {
        Ok(tokens) => tokens,
        Err(message) => {
            println!("Lex error: {}", message);
            return;
        }
    };

    let mut parser = Parser::new(tokens);
    let program = match parser.parse() {
        Ok(program) => program,
        Err(message) => {
            println!("Parse error: {}", message);
            return;
        }
    };

    match run(&program) {
        Ok(out) => {
            for line in &out.printed {
                println!("{}", line);
            }
            if let Some(value) = out.value {
                println!("Result: {}", value);
            }
        }
        Err(message) => println!("Runtime error: {}", message),
    }
}
