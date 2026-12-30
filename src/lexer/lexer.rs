use super::token::{Token, TokenKind};
use crate::error::{fail, Error, Pos};

pub struct Lexer {
    chars: Vec<char>,
    pos: usize,
    line: usize,
    column: usize,
}

impl Lexer {
    #[cfg(test)]
    pub fn new(source: &str) -> Lexer {
        Lexer::starting_at(source, 1)
    }

    // The REPL numbers its inputs like the lines of one file, so each input
    // has to start counting where the last one stopped.
    pub fn starting_at(source: &str, line: usize) -> Lexer {
        Lexer {
            chars: source.chars().collect(),
            pos: 0,
            line,
            column: 1,
        }
    }

    // Where the next character is.
    fn here(&self) -> Pos {
        Pos { line: self.line, column: self.column }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn advance(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.pos += 1;
        if c == '\n' {
            self.line += 1;
            self.column = 1;
        } else {
            self.column += 1;
        }
        Some(c)
    }

    // If the current character is `expected`, consume it and return true.
    // This is how we read two-character operators like == and <=.
    fn match_char(&mut self, expected: char) -> bool {
        if self.peek() == Some(expected) {
            self.advance();
            true
        } else {
            false
        }
    }

    pub fn tokenize(&mut self) -> Result<Vec<Token>, Error> {
        let mut tokens = Vec::new();
        // Just after the last token. Eof goes there, so "found the end of the
        // input" points at real code and not at blank lines below it.
        let mut end = self.here();

        while let Some(c) = self.peek() {
            let count = tokens.len();
            if c.is_whitespace() {
                self.advance();
            } else if c == '~' {
                self.skip_comment()?;
            } else if c == '"' {
                tokens.push(self.read_string()?);
            } else if c.is_ascii_digit() {
                tokens.push(self.read_number());
            } else if is_identifier_start(c) {
                tokens.push(self.read_identifier_or_keyword());
            } else if matches!(c, '=' | '!' | '<' | '>' | '.') {
                // Operators that may be one or two characters wide.
                tokens.push(self.read_operator()?);
            } else if let Some(kind) = single_char_token(c) {
                let line = self.line;
                let column = self.column;
                self.advance();
                tokens.push(Token::new(kind, line, column));
            } else {
                return fail(self.here(), format!("unexpected character '{}'", c));
            }
            if tokens.len() > count {
                end = self.here();
            }
        }

        tokens.push(Token::new(TokenKind::Eof, end.line, end.column));
        Ok(tokens)
    }

    // Read an operator that may be one or two characters:
    //   =  ==   <  <=   >  >=   !=   and  ..
    // A lone `!` or `.` is not a valid token yet, so it is an error.
    fn read_operator(&mut self) -> Result<Token, Error> {
        let line = self.line;
        let column = self.column;
        let c = self.advance().unwrap(); // the first operator char

        let kind = match c {
            '=' => {
                if self.match_char('=') {
                    TokenKind::EqualEqual
                } else {
                    TokenKind::Equals
                }
            }
            '<' => {
                if self.match_char('=') {
                    TokenKind::LessEqual
                } else {
                    TokenKind::Less
                }
            }
            '>' => {
                if self.match_char('=') {
                    TokenKind::GreaterEqual
                } else {
                    TokenKind::Greater
                }
            }
            '!' => {
                if self.match_char('=') {
                    TokenKind::BangEqual
                } else {
                    return fail(Pos { line, column }, "unexpected character '!'".to_string());
                }
            }
            '.' => {
                if self.match_char('.') {
                    TokenKind::DotDot
                } else {
                    return fail(Pos { line, column }, "unexpected character '.'".to_string());
                }
            }
            _ => unreachable!(),
        };

        Ok(Token::new(kind, line, column))
    }

    // Skip a comment delimited by ~ on both sides, e.g. ~ like this ~.
    // The comment may span multiple lines. If the closing ~ is never
    // found, that's an error rather than silently eating the rest of
    // the file.
    fn skip_comment(&mut self) -> Result<(), Error> {
        let start = self.here();
        self.advance(); // consume the opening ~

        while let Some(c) = self.peek() {
            if c == '~' {
                self.advance(); // consume the closing ~
                return Ok(());
            }
            self.advance();
        }

        fail(start, "this comment is never closed with ~".to_string())
    }

    fn read_number(&mut self) -> Token {
        let line = self.line;
        let column = self.column;
        let mut text = String::new();

        while let Some(c) = self.peek() {
            if c.is_ascii_digit() {
                text.push(c);
                self.advance();
            } else {
                break;
            }
        }

        Token::new(TokenKind::Integer(text), line, column)
    }

    // Read a string literal: "..." with backslash escapes. The quotes are
    // consumed but not stored, and escapes are resolved HERE so later phases
    // see the real characters. A raw newline or end-of-input before the
    // closing quote is an error (use \n for a newline inside a string).
    fn read_string(&mut self) -> Result<Token, Error> {
        let start = self.here();
        self.advance(); // consume the opening "

        let mut text = String::new();
        while let Some(c) = self.peek() {
            match c {
                '"' => {
                    self.advance(); // consume the closing "
                    return Ok(Token::new(TokenKind::Str(text), start.line, start.column));
                }
                '\n' => break,
                '\\' => {
                    let backslash = self.here();
                    self.advance();
                    let real = match self.advance() {
                        Some('n') => '\n',
                        Some('t') => '\t',
                        Some('"') => '"',
                        Some('\\') => '\\',
                        Some('\r' | '\n') | None => break,
                        Some(other) => {
                            return fail(backslash, format!("unknown escape sequence '\\{}'", other));
                        }
                    };
                    text.push(real);
                }
                _ => {
                    text.push(c);
                    self.advance();
                }
            }
        }

        fail(start, "this string is never closed with \"".to_string())
    }

    fn read_identifier_or_keyword(&mut self) -> Token {
        let line = self.line;
        let column = self.column;
        let mut text = String::new();

        while let Some(c) = self.peek() {
            if is_identifier_continue(c) {
                text.push(c);
                self.advance();
            } else {
                break;
            }
        }

        let kind = keyword_kind(&text).unwrap_or(TokenKind::Identifier(text));
        Token::new(kind, line, column)
    }
}

fn single_char_token(c: char) -> Option<TokenKind> {
    match c {
        '+' => Some(TokenKind::Plus),
        '-' => Some(TokenKind::Minus),
        '*' => Some(TokenKind::Star),
        '/' => Some(TokenKind::Slash),
        '%' => Some(TokenKind::Percent),
        '(' => Some(TokenKind::LeftParen),
        ')' => Some(TokenKind::RightParen),
        '[' => Some(TokenKind::LeftBracket),
        ']' => Some(TokenKind::RightBracket),
        '{' => Some(TokenKind::LeftBrace),
        '}' => Some(TokenKind::RightBrace),
        ',' => Some(TokenKind::Comma),
        _ => None,
    }
}

fn is_identifier_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_'
}

fn is_identifier_continue(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

fn keyword_kind(word: &str) -> Option<TokenKind> {
    match word {
        "let" => Some(TokenKind::Let),
        "const" => Some(TokenKind::Const),
        "if" => Some(TokenKind::If),
        "else" => Some(TokenKind::Else),
        "while" => Some(TokenKind::While),
        "for" => Some(TokenKind::For),
        "in" => Some(TokenKind::In),
        "break" => Some(TokenKind::Break),
        "continue" => Some(TokenKind::Continue),
        "fn" => Some(TokenKind::Fn),
        "return" => Some(TokenKind::Return),
        "true" => Some(TokenKind::True),
        "false" => Some(TokenKind::False),
        "print" => Some(TokenKind::Print),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_input_gives_only_eof() {
        let mut lexer = Lexer::new("");
        let tokens = lexer.tokenize().unwrap();
        assert_eq!(tokens, vec![Token::new(TokenKind::Eof, 1, 1)]);
    }

    #[test]
    fn single_number() {
        let mut lexer = Lexer::new("42");
        let tokens = lexer.tokenize().unwrap();
        assert_eq!(tokens[0].kind, TokenKind::Integer("42".to_string()));
    }

    #[test]
    fn multi_digit_number_is_one_token() {
        let mut lexer = Lexer::new("12345");
        let tokens = lexer.tokenize().unwrap();
        assert_eq!(tokens.len(), 2);
        assert_eq!(tokens[0].kind, TokenKind::Integer("12345".to_string()));
    }

    #[test]
    fn operators_and_numbers() {
        let mut lexer = Lexer::new("1 + 2 * 3");
        let tokens = lexer.tokenize().unwrap();
        let kinds: Vec<TokenKind> = tokens.into_iter().map(|t| t.kind).collect();
        assert_eq!(
            kinds,
            vec![
                TokenKind::Integer("1".to_string()),
                TokenKind::Plus,
                TokenKind::Integer("2".to_string()),
                TokenKind::Star,
                TokenKind::Integer("3".to_string()),
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn parentheses() {
        let mut lexer = Lexer::new("(1)");
        let tokens = lexer.tokenize().unwrap();
        let kinds: Vec<TokenKind> = tokens.into_iter().map(|t| t.kind).collect();
        assert_eq!(
            kinds,
            vec![
                TokenKind::LeftParen,
                TokenKind::Integer("1".to_string()),
                TokenKind::RightParen,
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn unexpected_character_errors() {
        let mut lexer = Lexer::new("1 @ 2");
        let result = lexer.tokenize();
        assert!(result.is_err());
    }

    #[test]
    fn identifier_is_recognized() {
        let mut lexer = Lexer::new("count");
        let tokens = lexer.tokenize().unwrap();
        assert_eq!(tokens[0].kind, TokenKind::Identifier("count".to_string()));
    }

    #[test]
    fn identifier_with_digits_and_underscore() {
        let mut lexer = Lexer::new("_temp1");
        let tokens = lexer.tokenize().unwrap();
        assert_eq!(tokens[0].kind, TokenKind::Identifier("_temp1".to_string()));
    }

    #[test]
    fn keywords_are_distinguished_from_identifiers() {
        let mut lexer = Lexer::new("let x");
        let tokens = lexer.tokenize().unwrap();
        assert_eq!(tokens[0].kind, TokenKind::Let);
        assert_eq!(tokens[1].kind, TokenKind::Identifier("x".to_string()));
    }

    #[test]
    fn lettuce_is_not_the_let_keyword() {
        let mut lexer = Lexer::new("lettuce");
        let tokens = lexer.tokenize().unwrap();
        assert_eq!(tokens[0].kind, TokenKind::Identifier("lettuce".to_string()));
    }

    #[test]
    fn number_next_to_identifier_splits_correctly() {
        let mut lexer = Lexer::new("1x");
        let tokens = lexer.tokenize().unwrap();
        assert_eq!(tokens[0].kind, TokenKind::Integer("1".to_string()));
        assert_eq!(tokens[1].kind, TokenKind::Identifier("x".to_string()));
    }

    #[test]
    fn comment_is_skipped() {
        let mut lexer = Lexer::new("1 ~ this is ignored ~ 2");
        let tokens = lexer.tokenize().unwrap();
        let kinds: Vec<TokenKind> = tokens.into_iter().map(|t| t.kind).collect();
        assert_eq!(
            kinds,
            vec![
                TokenKind::Integer("1".to_string()),
                TokenKind::Integer("2".to_string()),
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn multiline_comment_is_skipped() {
        let mut lexer = Lexer::new("1 ~ spanning\ntwo lines ~ 2");
        let tokens = lexer.tokenize().unwrap();
        let kinds: Vec<TokenKind> = tokens.into_iter().map(|t| t.kind).collect();
        assert_eq!(
            kinds,
            vec![
                TokenKind::Integer("1".to_string()),
                TokenKind::Integer("2".to_string()),
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn unterminated_comment_errors() {
        let mut lexer = Lexer::new("1 ~ oops no closing");
        let result = lexer.tokenize();
        assert!(result.is_err());
    }

    #[test]
    fn assignment_expression() {
        let mut lexer = Lexer::new("let count = 42");
        let tokens = lexer.tokenize().unwrap();
        let kinds: Vec<TokenKind> = tokens.into_iter().map(|t| t.kind).collect();
        assert_eq!(
            kinds,
            vec![
                TokenKind::Let,
                TokenKind::Identifier("count".to_string()),
                TokenKind::Equals,
                TokenKind::Integer("42".to_string()),
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn comparison_operators() {
        let mut lexer = Lexer::new("< <= > >= == !=");
        let tokens = lexer.tokenize().unwrap();
        let kinds: Vec<TokenKind> = tokens.into_iter().map(|t| t.kind).collect();
        assert_eq!(
            kinds,
            vec![
                TokenKind::Less,
                TokenKind::LessEqual,
                TokenKind::Greater,
                TokenKind::GreaterEqual,
                TokenKind::EqualEqual,
                TokenKind::BangEqual,
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn single_equals_is_still_assignment() {
        let mut lexer = Lexer::new("=");
        let tokens = lexer.tokenize().unwrap();
        assert_eq!(tokens[0].kind, TokenKind::Equals);
    }

    #[test]
    fn double_equals_is_one_token() {
        let mut lexer = Lexer::new("==");
        let tokens = lexer.tokenize().unwrap();
        assert_eq!(tokens.len(), 2); // EqualEqual + Eof
        assert_eq!(tokens[0].kind, TokenKind::EqualEqual);
    }

    #[test]
    fn bare_bang_is_an_error() {
        let mut lexer = Lexer::new("!5");
        assert!(lexer.tokenize().is_err());
    }
    #[test]
    fn braces_are_tokenized() {
        let mut lexer = Lexer::new("{ }");
        let tokens = lexer.tokenize().unwrap();
        let kinds: Vec<TokenKind> = tokens.into_iter().map(|t| t.kind).collect();
        assert_eq!(
            kinds,
            vec![TokenKind::LeftBrace, TokenKind::RightBrace, TokenKind::Eof]
        );
    }
    #[test]
    fn print_is_a_keyword() {
        let mut lexer = Lexer::new("print");
        let tokens = lexer.tokenize().unwrap();
        assert_eq!(tokens[0].kind, TokenKind::Print);
    }

    #[test]
    fn percent_is_tokenized() {
        let mut lexer = Lexer::new("10 % 3");
        let tokens = lexer.tokenize().unwrap();
        assert_eq!(tokens[1].kind, TokenKind::Percent);
    }

    fn error_at(source: &str) -> (usize, usize) {
        let pos = Lexer::new(source).tokenize().unwrap_err().pos;
        (pos.line, pos.column)
    }

    #[test]
    fn errors_point_at_the_exact_place() {
        assert_eq!(error_at("let a = 1\nlet b = @"), (2, 9));
        assert_eq!(error_at("print \"abc\nprint 1"), (1, 7)); // the opening quote
        assert_eq!(error_at("\"ab\\qcd\""), (1, 4)); // the backslash
        assert_eq!(error_at("1\n ~ no end"), (2, 2));
    }

    #[test]
    fn eof_sits_right_after_the_last_token() {
        let tokens = Lexer::new("1 +\n\n~ note ~\n").tokenize().unwrap();
        assert_eq!(tokens[2], Token::new(TokenKind::Eof, 1, 4));
    }

    #[test]
    fn a_repl_input_can_start_on_a_later_line() {
        let tokens = Lexer::starting_at("x", 7).tokenize().unwrap();
        assert_eq!(tokens[0].line, 7);
    }

    #[test]
    fn a_range_is_number_dots_number() {
        let kinds: Vec<TokenKind> = Lexer::new("0..15").tokenize().unwrap()
            .into_iter().map(|t| t.kind).collect();
        let expected = vec![
            TokenKind::Integer("0".to_string()),
            TokenKind::DotDot,
            TokenKind::Integer("15".to_string()),
            TokenKind::Eof,
        ];
        assert_eq!(kinds, expected);
    }

    #[test]
    fn a_single_dot_is_an_error() {
        assert_eq!(error_at("print 3.5"), (1, 8));
    }

    #[test]
    fn break_and_continue_are_keywords() {
        let tokens = Lexer::new("break continue breaks").tokenize().unwrap();
        assert_eq!(tokens[0].kind, TokenKind::Break);
        assert_eq!(tokens[1].kind, TokenKind::Continue);
        assert_eq!(tokens[2].kind, TokenKind::Identifier("breaks".to_string()));
    }
}
