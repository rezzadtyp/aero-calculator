use crate::engine::{self, EvalError, Op};

#[derive(Clone, Debug)]
pub(crate) struct HistoryEntry {
    pub(crate) expression: String,
    pub(crate) result: String,
}

#[derive(Clone, Debug)]
pub(crate) enum CalcEvent {
    Digit(char),
    Operator(Op),
    Decimal,
    OpenParen,
    CloseParen,
    Equals,
    Clear,
    Backspace,
    ClearEntry,
    Percent,
    Sqrt,
    Square,
    Reciprocal,
    ToggleSign,
    MemoryClear,
    MemoryRecall,
    MemoryStore,
    MemoryAdd,
    MemorySubtract,
}

pub struct CalculatorApp {
    pub(crate) expression: String,
    pub(crate) result: String,
    pub(crate) clear_on_next_input: bool,
    pub(crate) history: Vec<HistoryEntry>,
    pub(crate) memory: Option<f64>,
}

impl Default for CalculatorApp {
    fn default() -> Self {
        Self {
            expression: String::new(),
            result: "0".to_owned(),
            clear_on_next_input: false,
            history: Vec::new(),
            memory: None,
        }
    }
}

impl CalculatorApp {
    pub(crate) fn handle_event(&mut self, event: CalcEvent) {
        match event {
            CalcEvent::Clear => {
                self.expression.clear();
                self.result = "0".to_owned();
                self.clear_on_next_input = false;
            }
            CalcEvent::Backspace => {
                self.clear_on_next_input = false;
                self.expression.pop();
                self.refresh_preview();
            }
            CalcEvent::Equals => self.evaluate_expression(),
            CalcEvent::Digit(digit) => {
                self.prepare_for_input();
                self.expression.push(digit);
                self.refresh_preview();
            }
            CalcEvent::Decimal => {
                self.prepare_for_input();
                if self.current_number_has_decimal() {
                    return;
                }
                if self.expression.is_empty() || self.ends_with_operator_or_open_paren() {
                    self.expression.push('0');
                }
                self.expression.push('.');
                self.result = self.expression.clone();
            }
            CalcEvent::Operator(op) => {
                if self.clear_on_next_input {
                    self.expression = self.result.clone();
                    self.clear_on_next_input = false;
                }
                if self.expression.is_empty() && op == Op::Subtract {
                    self.expression.push('-');
                } else if !self.expression.is_empty() {
                    if self.expression.ends_with(['+', '-', '*', '/', '×', '÷']) {
                        self.expression.pop();
                    }
                    self.expression.push(match op {
                        Op::Add => '+',
                        Op::Subtract => '-',
                        Op::Multiply => '×',
                        Op::Divide => '÷',
                    });
                }
                self.clear_on_next_input = false;
                self.result = self.expression.clone();
            }
            CalcEvent::OpenParen => {
                self.prepare_for_input();
                self.expression.push('(');
                self.result = self.expression.clone();
            }
            CalcEvent::CloseParen => {
                self.expression.push(')');
                self.refresh_preview();
            }
            CalcEvent::ClearEntry => self.clear_entry(),
            CalcEvent::MemoryClear => self.memory = None,
            CalcEvent::MemoryRecall => {
                if let Some(value) = self.memory {
                    self.replace_entry(value);
                }
            }
            CalcEvent::MemoryStore | CalcEvent::MemoryAdd | CalcEvent::MemorySubtract => {
                if let Some(value) = self.current_value() {
                    let next = match event {
                        CalcEvent::MemoryStore => value,
                        CalcEvent::MemoryAdd => self.memory.unwrap_or(0.0) + value,
                        _ => self.memory.unwrap_or(0.0) - value,
                    };
                    if next.is_finite() {
                        self.memory = Some(next);
                    }
                }
            }
            CalcEvent::ToggleSign => {
                if let Some(value) = self.current_value() {
                    if value == 0.0 && self.expression.is_empty() {
                        self.expression.push('-');
                        self.result = self.expression.clone();
                    } else {
                        self.replace_entry(-value);
                    }
                }
            }
            CalcEvent::Percent | CalcEvent::Sqrt | CalcEvent::Square | CalcEvent::Reciprocal => {
                if let Some(value) = self.current_value() {
                    let next = match event {
                        CalcEvent::Percent => value / 100.0,
                        CalcEvent::Sqrt => value.sqrt(),
                        CalcEvent::Square => value * value,
                        CalcEvent::Reciprocal => 1.0 / value,
                        _ => unreachable!(),
                    };
                    if next.is_finite() {
                        self.replace_entry(next);
                    } else {
                        self.result = "Invalid input".to_owned();
                    }
                }
            }
        }
    }

    fn entry_start(&self) -> usize {
        let s = self.expression.as_str();
        if s.ends_with(')') {
            let mut depth = 0;
            for (i, ch) in s.char_indices().rev() {
                if ch == ')' {
                    depth += 1;
                }
                if ch == '(' {
                    depth -= 1;
                    if depth == 0 {
                        return i;
                    }
                }
            }
            return 0;
        }
        let mut start = s.len();
        for (i, ch) in s.char_indices().rev() {
            if ch.is_ascii_digit() || ch == '.' {
                start = i;
            } else if (ch == '+' || ch == '-')
                && i > 0
                && matches!(s.as_bytes()[i - 1], b'e' | b'E')
            {
                start = i;
            } else if ch == 'e' || ch == 'E' {
                start = i;
            } else {
                break;
            }
        }
        if start > 0 && s.as_bytes()[start - 1] == b'-' {
            let minus = start - 1;
            if minus == 0 || s[..minus].ends_with(['+', '-', '*', '/', '×', '÷', '(']) {
                start = minus;
            }
        }
        start
    }

    fn current_value(&self) -> Option<f64> {
        if self.clear_on_next_input {
            return self.result.parse().ok();
        }
        let entry = &self.expression[self.entry_start()..];
        if entry.is_empty() {
            return if self.expression.is_empty() {
                Some(0.0)
            } else {
                None
            };
        }
        engine::evaluate(entry).ok()
    }

    fn replace_entry(&mut self, value: f64) {
        if self.clear_on_next_input {
            self.expression.clear();
            self.clear_on_next_input = false;
        }
        let start = self.entry_start();
        self.expression.truncate(start);
        self.expression.push_str(&format_number(value));
        self.refresh_preview();
    }

    fn clear_entry(&mut self) {
        if self.clear_on_next_input {
            self.expression.clear();
            self.clear_on_next_input = false;
        } else {
            let start = self.entry_start();
            self.expression.truncate(start);
        }
        self.refresh_preview();
    }

    fn prepare_for_input(&mut self) {
        if self.clear_on_next_input {
            self.expression.clear();
            self.clear_on_next_input = false;
        }
    }

    fn evaluate_expression(&mut self) {
        if self.expression.is_empty() {
            return;
        }
        let original = self.expression.clone();
        match engine::evaluate(&original) {
            Ok(value) => {
                let formatted = format_number(value);
                self.history.insert(
                    0,
                    HistoryEntry {
                        expression: original,
                        result: formatted.clone(),
                    },
                );
                self.history.truncate(50);
                self.result = formatted;
                self.clear_on_next_input = true;
            }
            Err(error) => {
                self.result = match error {
                    EvalError::DivisionByZero => "Cannot divide by zero".to_owned(),
                    EvalError::InvalidExpression => "Invalid expression".to_owned(),
                    EvalError::NonFiniteResult => "Result is not finite".to_owned(),
                };
                self.clear_on_next_input = false;
            }
        }
    }

    fn refresh_preview(&mut self) {
        if self.expression.is_empty() {
            self.result = "0".to_owned();
        } else {
            self.result = self.expression.clone();
        }
    }

    fn current_number_has_decimal(&self) -> bool {
        self.expression
            .rsplit(|ch: char| !ch.is_ascii_digit() && ch != '.')
            .next()
            .is_some_and(|part| part.contains('.'))
    }

    fn ends_with_operator_or_open_paren(&self) -> bool {
        self.expression
            .ends_with(['+', '-', '*', '/', '×', '÷', '('])
    }
}

/// Maps a typed character (or Slint's special-key text) to a calculator event.
pub(crate) fn key_event(ch: char) -> Option<CalcEvent> {
    Some(match ch {
        '0'..='9' => CalcEvent::Digit(ch),
        '+' => CalcEvent::Operator(Op::Add),
        '-' => CalcEvent::Operator(Op::Subtract),
        '*' | 'x' | 'X' => CalcEvent::Operator(Op::Multiply),
        '/' => CalcEvent::Operator(Op::Divide),
        '.' | ',' => CalcEvent::Decimal,
        '(' => CalcEvent::OpenParen,
        ')' => CalcEvent::CloseParen,
        '%' => CalcEvent::Percent,
        '=' | '\n' | '\r' => CalcEvent::Equals,
        '\u{8}' => CalcEvent::Backspace,
        '\u{1b}' => CalcEvent::Clear,
        '\u{7f}' => CalcEvent::ClearEntry,
        _ => return None,
    })
}

/// Maps the action names used by the keypad in `ui/calculator.slint`.
pub(crate) fn action_event(action: &str) -> Option<CalcEvent> {
    Some(match action {
        "MC" => CalcEvent::MemoryClear,
        "MR" => CalcEvent::MemoryRecall,
        "MS" => CalcEvent::MemoryStore,
        "M+" => CalcEvent::MemoryAdd,
        "M-" => CalcEvent::MemorySubtract,
        "C" => CalcEvent::Clear,
        "CE" => CalcEvent::ClearEntry,
        "back" => CalcEvent::Backspace,
        "sqrt" => CalcEvent::Sqrt,
        "sq" => CalcEvent::Square,
        "inv" => CalcEvent::Reciprocal,
        "neg" => CalcEvent::ToggleSign,
        _ => {
            let mut chars = action.chars();
            let ch = chars.next()?;
            if chars.next().is_some() {
                return None;
            }
            return key_event(ch);
        }
    })
}

/// Adds thousands separators to every number in the text, e.g. "2006.09" → "2,006.09".
pub(crate) fn group_thousands(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 4);
    let mut digits = String::new();
    let mut in_fraction = false;
    let mut prev = ' ';
    let flush = |digits: &mut String, out: &mut String| {
        let len = digits.len();
        for (i, ch) in digits.chars().enumerate() {
            if i > 0 && (len - i) % 3 == 0 {
                out.push(',');
            }
            out.push(ch);
        }
        digits.clear();
    };
    for ch in text.chars() {
        if ch.is_ascii_digit() && !in_fraction {
            digits.push(ch);
            continue;
        }
        flush(&mut digits, &mut out);
        // Fractions and scientific-notation exponents are never grouped.
        let exponent_sign = prev == 'e' && (ch == '+' || ch == '-');
        if ch == '.' || ch == 'e' {
            in_fraction = true;
        } else if !ch.is_ascii_digit() && !exponent_sign {
            in_fraction = false;
        }
        prev = ch;
        out.push(ch);
    }
    flush(&mut digits, &mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chains_after_equals() {
        let mut app = CalculatorApp::default();
        for event in [
            CalcEvent::Digit('9'),
            CalcEvent::Operator(Op::Add),
            CalcEvent::Digit('3'),
            CalcEvent::Equals,
        ] {
            app.handle_event(event);
        }
        assert_eq!(app.result, "12");
        app.handle_event(CalcEvent::Operator(Op::Multiply));
        app.handle_event(CalcEvent::Digit('2'));
        app.handle_event(CalcEvent::Equals);
        assert_eq!(app.result, "24");
    }

    #[test]
    fn memory_and_unary_actions() {
        let mut app = CalculatorApp::default();
        app.handle_event(CalcEvent::Digit('9'));
        app.handle_event(CalcEvent::MemoryStore);
        app.handle_event(CalcEvent::Sqrt);
        assert_eq!(app.result, "3");
        app.handle_event(CalcEvent::MemoryAdd);
        assert_eq!(app.memory, Some(12.0));
        app.handle_event(CalcEvent::Clear);
        app.handle_event(CalcEvent::MemoryRecall);
        assert_eq!(app.result, "12");
        app.handle_event(CalcEvent::Percent);
        assert_eq!(app.result, "0.12");
        app.handle_event(CalcEvent::MemoryClear);
        assert_eq!(app.memory, None);
    }

    #[test]
    fn waits_for_equals_before_showing_answer() {
        let mut app = CalculatorApp::default();
        for event in [
            CalcEvent::Digit('2'),
            CalcEvent::Operator(Op::Add),
            CalcEvent::Digit('3'),
        ] {
            app.handle_event(event);
        }
        assert_eq!(app.result, "2+3");
        app.handle_event(CalcEvent::Equals);
        assert_eq!(app.result, "5");
    }

    #[test]
    fn negates_and_inverts_entry() {
        let mut app = CalculatorApp::default();
        for action in ["9", "-", "4", "neg", "="] {
            app.handle_event(action_event(action).unwrap());
        }
        assert_eq!(app.result, "13");
        for action in ["C", "4", "inv"] {
            app.handle_event(action_event(action).unwrap());
        }
        assert_eq!(app.result, "0.25");
    }

    #[test]
    fn groups_thousands_for_display() {
        assert_eq!(group_thousands("2006.09"), "2,006.09");
        assert_eq!(group_thousands("1234567×89"), "1,234,567×89");
        assert_eq!(group_thousands("0.123456"), "0.123456");
        assert_eq!(group_thousands("-1000"), "-1,000");
        assert_eq!(group_thousands("1.5e+12345"), "1.5e+12345");
    }

    #[test]
    fn maps_keypad_actions() {
        let mut app = CalculatorApp::default();
        for action in ["1", "2", "back", "3", "*", "4", "="] {
            app.handle_event(action_event(action).unwrap());
        }
        assert_eq!(app.result, "52");
        assert!(action_event("nope").is_none());
    }

    #[test]
    fn clear_entry_keeps_prior_expression() {
        let mut app = CalculatorApp::default();
        for event in [
            CalcEvent::Digit('2'),
            CalcEvent::Operator(Op::Add),
            CalcEvent::Digit('4'),
            CalcEvent::ClearEntry,
            CalcEvent::Digit('3'),
            CalcEvent::Equals,
        ] {
            app.handle_event(event);
        }
        assert_eq!(app.result, "5");
    }
}

pub(crate) fn format_number(value: f64) -> String {
    if value == 0.0 {
        return "0".to_owned();
    }
    if value.abs() >= 1e12 || value.abs() < 1e-8 {
        return format!("{value:.8e}");
    }
    let mut formatted = format!("{value:.10}");
    while formatted.contains('.') && formatted.ends_with('0') {
        formatted.pop();
    }
    if formatted.ends_with('.') {
        formatted.pop();
    }
    formatted
}
