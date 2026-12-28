mod interpreter;
mod lexer;
mod parser;

use interpreter::eval::{run, Output, Session, STACK_SIZE};
use lexer::lexer::Lexer;
use parser::parser::Parser;
use std::env;
use std::fs;
use std::io::{self, Write};
use std::process;
use std::thread;

// Recursion in Rynix uses Rust's own stack, and the default one (1 MB on
// Windows) runs out after a few dozen calls. So do the work on a bigger one.
fn main() {
    let worker = thread::Builder::new()
        .stack_size(STACK_SIZE)
        .spawn(start)
        .expect("could not start the interpreter thread");
    if worker.join().is_err() {
        process::exit(1); // an internal crash; Rust has already printed it
    }
}

fn start() {
    // No file argument -> interactive REPL. One file argument -> run that file.
    let args: Vec<String> = env::args().collect();
    match args.len() {
        1 => repl(),
        2 => run_file(&args[1]),
        _ => {
            eprintln!("usage: rynix [file.ryx]");
            process::exit(1);
        }
    }
}

// Run a .ryx file: a script communicates through `print` (no echo of the last
// value), and any error ends the program with a non-zero exit code.
fn run_file(path: &str) {
    let source = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(err) => {
            eprintln!("rynix: could not read '{}': {}", path, err);
            process::exit(1);
        }
    };
    if let Err(message) = run_source(&source) {
        eprintln!("rynix: {}", message);
        process::exit(1);
    }
}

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

// The interactive Read-Eval-Print Loop. ONE Session (one Env) is kept alive
// across lines, so variables and functions defined earlier stay available. A
// line that errors prints the error and the loop keeps going -- a typo should
// not end the session. A bare expression's value is echoed.
fn repl() {
    println!("Rynix REPL -- type `exit` (or Ctrl+Z then Enter) to quit.");
    let mut session = Session::new();
    let stdin = io::stdin();

    loop {
        print!("rynix> ");
        io::stdout().flush().ok(); // show the prompt before we block on input

        let mut line = String::new();
        match stdin.read_line(&mut line) {
            Ok(0) => break, // end of input (Ctrl+Z / Ctrl+D)
            Ok(_) => {}
            Err(err) => {
                eprintln!("rynix: input error: {}", err);
                break;
            }
        }

        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed == "exit" || trimmed == "quit" {
            break;
        }

        match eval_line(&mut session, trimmed) {
            Ok(output) => print_result(&output),
            Err(message) => eprintln!("rynix: {}", message),
        }
    }
}

// Lex, parse, and evaluate one REPL line into the persistent session.
fn eval_line(session: &mut Session, source: &str) -> Result<Output, String> {
    let mut lexer = Lexer::new(source);
    let tokens = lexer.tokenize()?;
    let mut parser = Parser::new(tokens);
    let program = parser.parse()?;
    session.run(&program)
}

// Show a line's output: everything it printed, then its last expression value
// (if any) echoed -- so typing `2 + 3` shows `5` without needing `print`.
fn print_result(output: &Output) {
    for line in &output.printed {
        println!("{}", line);
    }
    if let Some(value) = &output.value {
        println!("{}", value);
    }
}
