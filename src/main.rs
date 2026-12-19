mod interpreter;
mod lexer;
mod parser;

use interpreter::eval::run;
use lexer::lexer::Lexer;
use parser::parser::Parser;
use std::env;
use std::fs;
use std::process;

fn main() {
    // Expect exactly one argument: the path to a .ryx source file.
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("usage: rynix <file.ryx>");
        process::exit(1);
    }
    let path = &args[1];

    let source = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(err) => {
            eprintln!("rynix: could not read '{}': {}", path, err);
            process::exit(1);
        }
    };

    if let Err(message) = run_source(&source) {
        // Any lex / parse / runtime error ends the program with a message
        // and a non-zero exit code, the usual convention for a failed run.
        eprintln!("rynix: {}", message);
        process::exit(1);
    }
}

// Lex, parse, and run the source, printing whatever the program prints.
// A script communicates through `print`; there is no automatic echo of the
// last value.
fn run_source(source: &str) -> Result<(), String> {
    let mut lexer = Lexer::new(source);
    let tokens = lexer.tokenize()?;

    let mut parser = Parser::new(tokens);
    let program = parser.parse()?;

    let output = run(&program)?;
    for line in &output.printed {
        println!("{}", line);
    }
    Ok(())
}
