// Errors that know where they happened, and how to show them to the user.

// A place in the source code. Both numbers start at 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pos {
    pub line: usize,
    pub column: usize,
}

// Any error: from the lexer, the parser, or a running program.
#[derive(Debug, PartialEq)]
pub struct Error {
    pub message: String,
    pub pos: Pos,
}

// Shorthand for returning an error at a position.
pub fn fail<T>(pos: Pos, message: String) -> Result<T, Error> {
    Err(Error { message, pos })
}

// Give a position to the error of a helper that does not know one.
pub fn at<T>(pos: Pos, result: Result<T, String>) -> Result<T, Error> {
    result.map_err(|message| Error { message, pos })
}

impl Error {
    // Draw the error with its source line and a caret under the exact spot:
    //
    //   error: division by zero
    //    --> demo.ryx:3:9
    //     |
    //   3 | print a / 0
    //     |         ^
    pub fn render(&self, file: &str, source: &str) -> String {
        let line = source.lines().nth(self.pos.line - 1).unwrap_or("");

        // Keep tabs as tabs, so the caret lines up however wide they are shown.
        let before: String = line
            .chars()
            .take(self.pos.column - 1)
            .map(|c| if c == '\t' { '\t' } else { ' ' })
            .collect();

        let number = self.pos.line.to_string();
        let gap = " ".repeat(number.len());
        format!(
            "error: {}\n{}--> {}:{}:{}\n{} |\n{} | {}\n{} | {}^",
            self.message, gap, file, number, self.pos.column, gap, number, line, gap, before
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render(line: usize, column: usize, source: &str) -> String {
        let error = Error {
            message: "oops".to_string(),
            pos: Pos { line, column },
        };
        error.render("a.ryx", source)
    }

    #[test]
    fn caret_points_at_the_column() {
        let expected = "error: oops\n --> a.ryx:2:5\n  |\n2 | b / 0\n  |     ^";
        assert_eq!(render(2, 5, "a\nb / 0\nc"), expected);
    }

    #[test]
    fn long_line_numbers_stay_aligned() {
        let source = format!("{}x", "\n".repeat(99));
        let expected = "error: oops\n   --> a.ryx:100:1\n    |\n100 | x\n    | ^";
        assert_eq!(render(100, 1, &source), expected);
    }

    #[test]
    fn tabs_before_the_caret_are_kept() {
        assert!(render(1, 3, "\t\tx").ends_with("| \t\t^"));
    }

    #[test]
    fn windows_line_endings_are_not_shown() {
        assert!(!render(1, 1, "x\r\ny\r\n").contains('\r'));
    }
}
