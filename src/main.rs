use std::fmt;
use std::io::{self, Write};

fn main() {
    println!("Calculator — type an expression or 'quit' to exit.");
    println!("Supported: +  -  *  /  ^  ( )  and unary minus");
    println!();

    let stdin = io::stdin();
    let mut history: Vec<(String, f64)> = Vec::new();

    loop {
        print!("> ");
        io::stdout().flush().unwrap();

        let mut line = String::new();
        if stdin.read_line(&mut line).is_err() {
            break;
        }

        let input = line.trim();
        if input.is_empty() {
            continue;
        }
        if input == "quit" || input == "exit" || input == "q" {
            break;
        }
        if input == "history" {
            if history.is_empty() {
                println!("  (no history yet)");
            } else {
                for (i, (expr, val)) in history.iter().enumerate() {
                    println!("  {}: {} = {}", i + 1, expr, val);
                }
            }
            continue;
        }
        if input == "help" {
            print_help();
            continue;
        }

        match eval(input) {
            Ok(result) => {
                println!("= {}", result);
                history.push((input.to_string(), result));
            }
            Err(e) => eprintln!("Error: {}", e),
        }
    }
}

fn print_help() {
    println!("  Commands:");
    println!("    history   show past calculations");
    println!("    help      show this message");
    println!("    quit      exit");
    println!("  Operators: + - * / ^ (exponent)");
    println!("  Examples:");
    println!("    2 + 3 * 4       => 14");
    println!("    (2 + 3) * 4     => 20");
    println!("    -3^2            => -9");
    println!("    2^10            => 1024");
}

// ── evaluator ────────────────────────────────────────────────────────────────

fn eval(input: &str) -> Result<f64, CalcError> {
    let mut p = Parser::new(input)?;
    let result = p.expr()?;
    if p.pos < p.tokens.len() {
        return Err(CalcError::UnexpectedToken(
            p.tokens[p.pos].clone(),
        ));
    }
    Ok(result)
}

// ── error type ────────────────────────────────────────────────────────────────

#[derive(Debug)]
enum CalcError {
    UnexpectedChar(char),
    UnexpectedToken(Token),
    UnexpectedEof,
    DivisionByZero,
}

impl fmt::Display for CalcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CalcError::UnexpectedChar(c) => write!(f, "unexpected character '{}'", c),
            CalcError::UnexpectedToken(t) => write!(f, "unexpected token '{:?}'", t),
            CalcError::UnexpectedEof => write!(f, "unexpected end of expression"),
            CalcError::DivisionByZero => write!(f, "division by zero"),
        }
    }
}

// ── lexer ─────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Number(f64),
    Plus,
    Minus,
    Star,
    Slash,
    Caret,
    LParen,
    RParen,
}

fn tokenize(input: &str) -> Result<Vec<Token>, CalcError> {
    let mut tokens = Vec::new();
    let mut chars = input.chars().peekable();

    while let Some(&c) = chars.peek() {
        match c {
            ' ' | '\t' => {
                chars.next();
            }
            '0'..='9' | '.' => {
                let mut num = String::new();
                while let Some(&d) = chars.peek() {
                    if d.is_ascii_digit() || d == '.' {
                        num.push(d);
                        chars.next();
                    } else {
                        break;
                    }
                }
                let v: f64 = num.parse().map_err(|_| CalcError::UnexpectedChar('.'))?;
                tokens.push(Token::Number(v));
            }
            '+' => { tokens.push(Token::Plus);   chars.next(); }
            '-' => { tokens.push(Token::Minus);  chars.next(); }
            '*' => { tokens.push(Token::Star);   chars.next(); }
            '/' => { tokens.push(Token::Slash);  chars.next(); }
            '^' => { tokens.push(Token::Caret);  chars.next(); }
            '(' => { tokens.push(Token::LParen); chars.next(); }
            ')' => { tokens.push(Token::RParen); chars.next(); }
            other => return Err(CalcError::UnexpectedChar(other)),
        }
    }

    Ok(tokens)
}

// ── recursive-descent parser ──────────────────────────────────────────────────
// Grammar (highest precedence first):
//   expr   → term   (('+' | '-') term)*
//   term   → factor (('*' | '/') factor)*
//   factor → base   ('^' factor)?        (right-associative)
//   base   → '-' base | '(' expr ')' | Number

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn new(input: &str) -> Result<Self, CalcError> {
        Ok(Parser { tokens: tokenize(input)?, pos: 0 })
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn consume(&mut self) -> Option<Token> {
        let t = self.tokens.get(self.pos).cloned();
        if t.is_some() { self.pos += 1; }
        t
    }

    // expr → term (('+' | '-') term)*
    fn expr(&mut self) -> Result<f64, CalcError> {
        let mut lhs = self.term()?;
        loop {
            match self.peek() {
                Some(Token::Plus) => { self.consume(); lhs += self.term()?; }
                Some(Token::Minus) => { self.consume(); lhs -= self.term()?; }
                _ => break,
            }
        }
        Ok(lhs)
    }

    // term → factor (('*' | '/') factor)*
    fn term(&mut self) -> Result<f64, CalcError> {
        let mut lhs = self.factor()?;
        loop {
            match self.peek() {
                Some(Token::Star) => { self.consume(); lhs *= self.factor()?; }
                Some(Token::Slash) => {
                    self.consume();
                    let rhs = self.factor()?;
                    if rhs == 0.0 { return Err(CalcError::DivisionByZero); }
                    lhs /= rhs;
                }
                _ => break,
            }
        }
        Ok(lhs)
    }

    // factor → base ('^' factor)?   right-associative
    fn factor(&mut self) -> Result<f64, CalcError> {
        let base = self.base()?;
        if self.peek() == Some(&Token::Caret) {
            self.consume();
            let exp = self.factor()?;
            Ok(base.powf(exp))
        } else {
            Ok(base)
        }
    }

    // base → '-' base | '(' expr ')' | Number
    fn base(&mut self) -> Result<f64, CalcError> {
        match self.peek().cloned() {
            Some(Token::Minus) => {
                self.consume();
                Ok(-self.base()?)
            }
            Some(Token::LParen) => {
                self.consume();
                let v = self.expr()?;
                match self.consume() {
                    Some(Token::RParen) => Ok(v),
                    Some(t) => Err(CalcError::UnexpectedToken(t)),
                    None => Err(CalcError::UnexpectedEof),
                }
            }
            Some(Token::Number(n)) => {
                self.consume();
                Ok(n)
            }
            Some(t) => Err(CalcError::UnexpectedToken(t)),
            None => Err(CalcError::UnexpectedEof),
        }
    }
}

// ── tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::eval;

    fn approx(a: f64, b: f64) -> bool { (a - b).abs() < 1e-10 }

    #[test] fn addition()       { assert!(approx(eval("1 + 2").unwrap(), 3.0)); }
    #[test] fn subtraction()    { assert!(approx(eval("10 - 4").unwrap(), 6.0)); }
    #[test] fn multiplication() { assert!(approx(eval("3 * 7").unwrap(), 21.0)); }
    #[test] fn division()       { assert!(approx(eval("15 / 4").unwrap(), 3.75)); }
    #[test] fn precedence()     { assert!(approx(eval("2 + 3 * 4").unwrap(), 14.0)); }
    #[test] fn parentheses()    { assert!(approx(eval("(2 + 3) * 4").unwrap(), 20.0)); }
    #[test] fn exponent()       { assert!(approx(eval("2 ^ 10").unwrap(), 1024.0)); }
    #[test] fn unary_minus()    { assert!(approx(eval("-5 + 3").unwrap(), -2.0)); }
    #[test] fn nested()         { assert!(approx(eval("(1 + (2 * 3)) ^ 2").unwrap(), 49.0)); }
    #[test] fn div_by_zero()    { assert!(eval("1 / 0").is_err()); }
    #[test] fn float_ops()      { assert!(approx(eval("1.5 * 2").unwrap(), 3.0)); }
    #[test] fn right_assoc_pow(){ assert!(approx(eval("2 ^ 3 ^ 2").unwrap(), 512.0)); }
}
