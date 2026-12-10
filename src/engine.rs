#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Add,
    Subtract,
    Multiply,
    Divide,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Token {
    Number(f64),
    Op(Op),
    LeftParen,
    RightParen,
}

#[derive(Debug, PartialEq)]
pub enum EvalError {
    InvalidExpression,
    DivisionByZero,
    NonFiniteResult,
}

pub fn evaluate(input: &str) -> Result<f64, EvalError> {
    let tokens = tokenize(input)?;
    if tokens.is_empty() {
        return Err(EvalError::InvalidExpression);
    }

    let mut parser = Parser {
        tokens: &tokens,
        position: 0,
    };
    let value = parser.expression()?;
    if parser.position != tokens.len() {
        return Err(EvalError::InvalidExpression);
    }
    if !value.is_finite() {
        return Err(EvalError::NonFiniteResult);
    }
    Ok(value)
}

fn tokenize(input: &str) -> Result<Vec<Token>, EvalError> {
    let chars: Vec<char> = input.chars().collect();
    let mut tokens = Vec::new();
    let mut i = 0;
    let mut expect_value = true;

    while i < chars.len() {
        let ch = chars[i];
        if ch.is_whitespace() {
            i += 1;
            continue;
        }

        if ch.is_ascii_digit() || ch == '.' {
            let start = i;
            let mut dots = 0;
            while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                if chars[i] == '.' {
                    dots += 1;
                }
                i += 1;
            }
            if dots > 1 {
                return Err(EvalError::InvalidExpression);
            }
            let text: String = chars[start..i].iter().collect();
            let number = text
                .parse::<f64>()
                .map_err(|_| EvalError::InvalidExpression)?;
            tokens.push(Token::Number(number));
            expect_value = false;
            continue;
        }

        let token = match ch {
            '(' => {
                if !expect_value {
                    return Err(EvalError::InvalidExpression);
                }
                expect_value = true;
                Token::LeftParen
            }
            ')' => {
                if expect_value {
                    return Err(EvalError::InvalidExpression);
                }
                expect_value = false;
                Token::RightParen
            }
            '+' => {
                if expect_value {
                    i += 1;
                    continue;
                }
                expect_value = true;
                Token::Op(Op::Add)
            }
            '-' if expect_value => {
                // Unary minus is represented as multiplication by -1 in the parser.
                i += 1;
                if i < chars.len() && chars[i] == '(' {
                    tokens.push(Token::Number(-1.0));
                    tokens.push(Token::Op(Op::Multiply));
                    continue;
                }
                let start = i;
                let mut dots = 0;
                while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                    if chars[i] == '.' {
                        dots += 1;
                    }
                    i += 1;
                }
                if start == i || dots > 1 {
                    return Err(EvalError::InvalidExpression);
                }
                let text: String = chars[start..i].iter().collect();
                let number = text
                    .parse::<f64>()
                    .map_err(|_| EvalError::InvalidExpression)?;
                tokens.push(Token::Number(-number));
                expect_value = false;
                continue;
            }
            '-' => {
                expect_value = true;
                Token::Op(Op::Subtract)
            }
            '*' | '×' => {
                expect_value = true;
                Token::Op(Op::Multiply)
            }
            '/' | '÷' => {
                expect_value = true;
                Token::Op(Op::Divide)
            }
            _ => return Err(EvalError::InvalidExpression),
        };
        tokens.push(token);
        i += 1;
    }
    if expect_value {
        return Err(EvalError::InvalidExpression);
    }
    Ok(tokens)
}

struct Parser<'a> {
    tokens: &'a [Token],
    position: usize,
}

impl Parser<'_> {
    fn expression(&mut self) -> Result<f64, EvalError> {
        let mut value = self.term()?;
        loop {
            match self.peek() {
                Some(Token::Op(Op::Add)) => {
                    self.position += 1;
                    value += self.term()?;
                }
                Some(Token::Op(Op::Subtract)) => {
                    self.position += 1;
                    value -= self.term()?;
                }
                _ => break,
            }
        }
        Ok(value)
    }

    fn term(&mut self) -> Result<f64, EvalError> {
        let mut value = self.factor()?;
        loop {
            match self.peek() {
                Some(Token::Op(Op::Multiply)) => {
                    self.position += 1;
                    value *= self.factor()?;
                }
                Some(Token::Op(Op::Divide)) => {
                    self.position += 1;
                    let divisor = self.factor()?;
                    if divisor == 0.0 {
                        return Err(EvalError::DivisionByZero);
                    }
                    value /= divisor;
                }
                _ => break,
            }
        }
        Ok(value)
    }

    fn factor(&mut self) -> Result<f64, EvalError> {
        match self.peek().copied() {
            Some(Token::Number(value)) => {
                self.position += 1;
                Ok(value)
            }
            Some(Token::LeftParen) => {
                self.position += 1;
                let value = self.expression()?;
                if self.peek() != Some(&Token::RightParen) {
                    return Err(EvalError::InvalidExpression);
                }
                self.position += 1;
                Ok(value)
            }
            _ => Err(EvalError::InvalidExpression),
        }
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.position)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(actual: f64, expected: f64) {
        assert!((actual - expected).abs() < 1e-10);
    }

    #[test]
    fn evaluates_precedence_and_parentheses() {
        close(evaluate("2 + 3 * 4").unwrap(), 14.0);
        close(evaluate("(2 + 3) * 4").unwrap(), 20.0);
        close(evaluate("-2 * (3 + 1)").unwrap(), -8.0);
    }

    #[test]
    fn evaluates_decimals_and_chains() {
        close(evaluate("0.1 + 0.2").unwrap(), 0.3);
        close(evaluate("12 / 3 - 1").unwrap(), 3.0);
    }

    #[test]
    fn reports_invalid_input_and_division_by_zero() {
        assert_eq!(evaluate("2 +").unwrap_err(), EvalError::InvalidExpression);
        assert_eq!(
            evaluate("(2 + 3").unwrap_err(),
            EvalError::InvalidExpression
        );
        assert_eq!(evaluate("1 / 0").unwrap_err(), EvalError::DivisionByZero);
    }
}
