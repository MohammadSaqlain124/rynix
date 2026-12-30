// Runs the real rynix program on real files, the way a user would.

use std::fs;
use std::io::Write;
use std::process::{Command, Output, Stdio};

fn run(path: &str, input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_rynix"))
        .arg(path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // A program that reads no input may already have ended, so ignore a failure.
    let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
    child.wait_with_output().unwrap()
}

// Run a program from examples/ that should succeed, and return what it printed.
fn example(name: &str, input: &str) -> String {
    let output = run(&format!("examples/{}", name), input);
    assert!(output.status.success(), "{} failed", name);
    String::from_utf8(output.stdout).unwrap()
}

// Write a program to a temporary file and run it.
fn run_text(name: &str, source: &str) -> Output {
    let path = std::env::temp_dir().join(name);
    fs::write(&path, source).unwrap();
    let output = run(path.to_str().unwrap(), "");
    fs::remove_file(&path).unwrap();
    output
}

#[test]
fn factorial() {
    assert_eq!(example("factorial.ryx", ""), "3628800\n");
}

#[test]
fn fibonacci() {
    assert_eq!(example("fib.ryx", ""), "0\n1\n1\n2\n3\n5\n8\n13\n21\n34\n55\n");
}

#[test]
fn sum() {
    assert_eq!(example("sum.ryx", ""), "5050\n");
}

#[test]
fn bubble_sort() {
    let expected = "Before: [5, 2, 8, 1, 9, 3]\nAfter:  [1, 2, 3, 5, 8, 9]\n";
    assert_eq!(example("bubble_sort.ryx", ""), expected);
}

#[test]
fn primes() {
    assert_eq!(example("primes.ryx", ""), "[2, 3, 5, 7, 11, 13, 17, 19, 23, 29]\n");
}

#[test]
fn numbers_reads_input() {
    let printed = example("numbers.ryx", "3\n10\n25\n7\n");
    assert!(printed.ends_with("Total: 42\nLargest: 25\n"));
}

#[test]
fn a_failing_program_keeps_its_output_and_reports_the_error() {
    let output = run_text("rynix_test_failing.ryx", "print 1\nprint 1 / 0\n");
    let error = String::from_utf8(output.stderr).unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(output.stdout, b"1\n");
    assert!(error.starts_with("error: division by zero\n"));
    assert!(error.contains("rynix_test_failing.ryx:2:9"));
}

#[test]
fn a_file_with_a_windows_marker_runs() {
    let output = run_text("rynix_test_bom.ryx", "\u{feff}print 1\n");
    assert_eq!(output.stdout, b"1\n");
}

#[test]
fn a_missing_file_is_reported() {
    let output = run("no_such_file.ryx", "");
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8(output.stderr).unwrap().contains("could not read"));
}
