mod error;
mod interpreter;
mod lexer;
mod parser;

use error::Error;
use interpreter::eval::{Session, Value, STACK_SIZE};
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
    // Some Windows editors put an invisible marker (a BOM) at the start.
    let source = source.trim_start_matches('\u{feff}');

    if let Err(error) = run_source(&mut Session::new(), source, 1) {
        eprintln!("{}", error.render(path, source));
        process::exit(1);
    }
}

// Lex, parse and run some source. Both files and REPL lines come through here.
// Returns the value of the last expression, which only the REPL shows.
fn run_source(session: &mut Session, source: &str, line: usize) -> Result<Option<Value>, Error> {
    let tokens = Lexer::starting_at(source, line).tokenize()?;
    let program = Parser::new(tokens).parse()?;
    session.run(&program)
}

// The interactive Read-Eval-Print Loop. ONE Session (one Env) is kept alive
// across lines, so variables and functions defined earlier stay available. A
// line that errors prints the error and the loop keeps going -- a typo should
// not end the session. A bare expression's value is echoed.
fn repl() {
    println!("Rynix REPL -- type `exit` (or Ctrl+Z then Enter) to quit.");
    let mut session = Session::new();
    let stdin = io::stdin();

    // Everything typed so far, one input per line. An error can come from a
    // function defined many inputs ago, so we need to be able to show that line.
    let mut history = String::new();
    let mut count = 0;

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

        history.push_str(trimmed);
        history.push('\n');
        count += 1;

        match run_source(&mut session, trimmed, count) {
            Ok(Some(value)) => println!("{}", value),
            Ok(None) => {}
            Err(error) => eprintln!("{}", error.render("repl", &history)),
        }
    }
}
