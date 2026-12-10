use crate::engine::{self, EvalError, Op};
use eframe::egui;

#[derive(Clone, Debug)]
struct HistoryEntry {
    expression: String,
    result: String,
}

#[derive(Clone, Debug)]
enum CalcEvent {
    Digit(char),
    Operator(Op),
    Decimal,
    OpenParen,
    CloseParen,
    Equals,
    Clear,
    Backspace,
    ToggleSign,
}

pub struct CalculatorApp {
    expression: String,
    result: String,
    clear_on_next_input: bool,
    history: Vec<HistoryEntry>,
}

impl Default for CalculatorApp {
    fn default() -> Self {
        Self {
            expression: String::new(),
            result: "0".to_owned(),
            clear_on_next_input: false,
            history: Vec::new(),
        }
    }
}

impl CalculatorApp {
    fn handle_event(&mut self, event: CalcEvent) {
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
            CalcEvent::ToggleSign => self.toggle_sign(),
        }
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
        } else if let Ok(value) = engine::evaluate(&self.expression) {
            self.result = format_number(value);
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

    fn toggle_sign(&mut self) {
        self.prepare_for_input();
        if self.expression.is_empty() {
            self.expression.push('-');
        } else if let Some(index) = self
            .expression
            .rfind(|ch: char| !ch.is_ascii_digit() && ch != '.')
        {
            if self.expression.as_bytes().get(index) == Some(&b'-') {
                self.expression.remove(index);
            } else {
                self.expression.insert(index + 1, '-');
            }
        } else if self.expression.starts_with('-') {
            self.expression.remove(0);
        } else {
            self.expression.insert(0, '-');
        }
        self.refresh_preview();
    }

    fn handle_keyboard(&mut self, ctx: &egui::Context) {
        let events = ctx.input(|input| input.events.clone());
        for event in events {
            if let egui::Event::Text(text) = event {
                for ch in text.chars() {
                    match ch {
                        '0'..='9' => self.handle_event(CalcEvent::Digit(ch)),
                        '+' => self.handle_event(CalcEvent::Operator(Op::Add)),
                        '-' => self.handle_event(CalcEvent::Operator(Op::Subtract)),
                        '*' | 'x' | 'X' => self.handle_event(CalcEvent::Operator(Op::Multiply)),
                        '/' => self.handle_event(CalcEvent::Operator(Op::Divide)),
                        '.' => self.handle_event(CalcEvent::Decimal),
                        '(' => self.handle_event(CalcEvent::OpenParen),
                        ')' => self.handle_event(CalcEvent::CloseParen),
                        '=' => self.handle_event(CalcEvent::Equals),
                        _ => {}
                    }
                }
            } else if let egui::Event::Key {
                key,
                pressed: true,
                repeat: false,
                ..
            } = event
            {
                match key {
                    egui::Key::Enter => self.handle_event(CalcEvent::Equals),
                    egui::Key::Backspace => self.handle_event(CalcEvent::Backspace),
                    egui::Key::Escape => self.handle_event(CalcEvent::Clear),
                    _ => {}
                }
            }
        }
    }

    fn button(&mut self, ui: &mut egui::Ui, label: &str, event: CalcEvent) {
        if ui
            .add_sized([ui.available_width(), 42.0], egui::Button::new(label))
            .clicked()
        {
            self.handle_event(event);
        }
    }

    fn keypad(&mut self, ui: &mut egui::Ui) {
        let rows: [[(&str, CalcEvent); 4]; 5] = [
            [
                ("C", CalcEvent::Clear),
                ("⌫", CalcEvent::Backspace),
                ("(", CalcEvent::OpenParen),
                (")", CalcEvent::CloseParen),
            ],
            [
                ("7", CalcEvent::Digit('7')),
                ("8", CalcEvent::Digit('8')),
                ("9", CalcEvent::Digit('9')),
                ("÷", CalcEvent::Operator(Op::Divide)),
            ],
            [
                ("4", CalcEvent::Digit('4')),
                ("5", CalcEvent::Digit('5')),
                ("6", CalcEvent::Digit('6')),
                ("×", CalcEvent::Operator(Op::Multiply)),
            ],
            [
                ("1", CalcEvent::Digit('1')),
                ("2", CalcEvent::Digit('2')),
                ("3", CalcEvent::Digit('3')),
                ("−", CalcEvent::Operator(Op::Subtract)),
            ],
            [
                ("±", CalcEvent::ToggleSign),
                ("0", CalcEvent::Digit('0')),
                (".", CalcEvent::Decimal),
                ("+", CalcEvent::Operator(Op::Add)),
            ],
        ];
        egui::Grid::new("calculator_keypad")
            .spacing([6.0, 6.0])
            .show(ui, |ui| {
                for row in rows {
                    for (label, event) in row {
                        self.button(ui, label, event);
                    }
                    ui.end_row();
                }
            });
        if ui
            .add_sized([ui.available_width(), 42.0], egui::Button::new("="))
            .clicked()
        {
            self.handle_event(CalcEvent::Equals);
        }
    }
}

impl eframe::App for CalculatorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_keyboard(ctx);
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Calculator");
            ui.add_space(8.0);
            ui.label(
                egui::RichText::new(if self.expression.is_empty() {
                    " "
                } else {
                    &self.expression
                })
                .size(18.0)
                .color(ui.visuals().weak_text_color()),
            );
            ui.label(egui::RichText::new(&self.result).size(32.0).strong());
            ui.add_space(12.0);
            self.keypad(ui);

            if !self.history.is_empty() {
                ui.add_space(16.0);
                ui.separator();
                ui.label("Recent calculations");
                egui::ScrollArea::vertical()
                    .max_height(140.0)
                    .show(ui, |ui| {
                        let mut selected = None;
                        for (index, entry) in self.history.iter().enumerate() {
                            if ui
                                .selectable_label(
                                    false,
                                    format!("{} = {}", entry.expression, entry.result),
                                )
                                .clicked()
                            {
                                selected = Some(index);
                            }
                        }
                        if let Some(index) = selected {
                            self.expression = self.history[index].expression.clone();
                            self.result = self.history[index].result.clone();
                            self.clear_on_next_input = false;
                        }
                    });
            }
        });
    }
}

fn format_number(value: f64) -> String {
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
