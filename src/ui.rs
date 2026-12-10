use crate::app::{self, CalculatorApp};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};
use std::cell::RefCell;
use std::rc::Rc;

slint::include_modules!();

const MAX_LCD_SIZE: f32 = 64.0;
const MIN_LCD_SIZE: f32 = 12.0;
const LCD_WIDTH: f32 = 270.0;

/// Splits the display text into runs: 7-segment digits vs. ordinary symbols
/// (commas, operators, words) that the segment font can't draw.
fn glyphs(text: &str) -> (Vec<Glyph>, f32) {
    let numeric = text
        .chars()
        .all(|c| c.is_ascii_digit() || ",.-+×÷()e ".contains(c));
    let mut runs: Vec<Glyph> = Vec::new();
    let mut units = 0.0;
    for ch in text.chars() {
        // DS-Digital covers ASCII only; × and ÷ fall back to Selawik.
        let lcd = numeric && ch.is_ascii();
        units += match (lcd, ch) {
            (true, '.' | ',' | ' ') => 0.25,
            (true, _) => 0.55,
            (false, _) if numeric => 0.5,
            (false, _) => 0.42,
        };
        match runs.last_mut() {
            Some(last) if last.lcd == lcd => last.text.push_str(&ch.to_string()),
            _ => runs.push(Glyph {
                text: ch.to_string().into(),
                lcd,
            }),
        }
    }
    let size = (LCD_WIDTH / f32::max(units, 1.0)).clamp(MIN_LCD_SIZE, MAX_LCD_SIZE);
    (runs, size)
}

fn refresh(app: &CalculatorApp, main: &MainWindow, history: &HistoryWindow) {
    let (runs, size) = glyphs(&app::group_thousands(&app.result));
    main.set_glyphs(ModelRc::new(VecModel::from(runs)));
    main.set_lcd_size(size);
    main.set_memory(app.memory.is_some());
    main.set_memory_value(
        app.memory
            .map(|value| app::group_thousands(&app::format_number(value)))
            .unwrap_or_default()
            .into(),
    );
    main.set_expression(if app.clear_on_next_input {
        format!("{} =", app::group_thousands(&app.expression)).into()
    } else {
        SharedString::new()
    });
    let items: Vec<HistoryItem> = app
        .history
        .iter()
        .map(|entry| HistoryItem {
            expression: app::group_thousands(&entry.expression).into(),
            result: app::group_thousands(&entry.result).into(),
        })
        .collect();
    history.set_items(ModelRc::new(VecModel::from(items)));
}

pub(crate) fn run() -> Result<(), slint::PlatformError> {
    let main = MainWindow::new()?;
    let history = HistoryWindow::new()?;
    let app = Rc::new(RefCell::new(CalculatorApp::default()));

    let update = {
        let app = app.clone();
        let main = main.as_weak();
        let history = history.as_weak();
        move || {
            if let (Some(main), Some(history)) = (main.upgrade(), history.upgrade()) {
                refresh(&app.borrow(), &main, &history);
            }
        }
    };
    update();

    main.on_action({
        let app = app.clone();
        let update = update.clone();
        move |action| {
            if let Some(event) = app::action_event(&action) {
                app.borrow_mut().handle_event(event);
                update();
            }
        }
    });

    main.on_key_text({
        let app = app.clone();
        let update = update.clone();
        move |text| {
            let mut handled = false;
            for ch in text.chars() {
                if let Some(event) = app::key_event(ch) {
                    app.borrow_mut().handle_event(event);
                    handled = true;
                }
            }
            if handled {
                update();
            }
            handled
        }
    });

    main.on_toggle_history({
        let main_weak = main.as_weak();
        let history_weak = history.as_weak();
        move || {
            let (Some(main), Some(history)) = (main_weak.upgrade(), history_weak.upgrade()) else {
                return;
            };
            let open = !main.get_history_open();
            main.set_history_open(open);
            if open {
                let pos = main.window().position();
                let size = main.window().size();
                history.window().set_position(slint::PhysicalPosition::new(
                    pos.x + size.width as i32 + 8,
                    pos.y,
                ));
                let _ = history.show();
            } else {
                let _ = history.hide();
            }
        }
    });

    history.window().on_close_requested({
        let main_weak = main.as_weak();
        move || {
            if let Some(main) = main_weak.upgrade() {
                main.set_history_open(false);
            }
            slint::CloseRequestResponse::HideWindow
        }
    });

    main.on_clear_history({
        let app = app.clone();
        let update = update.clone();
        move || {
            app.borrow_mut().history.clear();
            update();
        }
    });

    history.on_pick({
        let app = app.clone();
        let update = update.clone();
        move |index| {
            {
                let mut app = app.borrow_mut();
                if let Some(entry) = app.history.get(index as usize).cloned() {
                    app.expression = entry.expression;
                    app.result = entry.result;
                    app.clear_on_next_input = false;
                }
            }
            update();
        }
    });

    // Closing the calculator also closes history.
    main.window().on_close_requested({
        let history_weak = history.as_weak();
        move || {
            if let Some(history) = history_weak.upgrade() {
                let _ = history.hide();
            }
            slint::CloseRequestResponse::HideWindow
        }
    });

    main.run()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_digits_from_symbols() {
        let (runs, size) = glyphs("2,006.09");
        let parts: Vec<(String, bool)> = runs.iter().map(|g| (g.text.to_string(), g.lcd)).collect();
        assert_eq!(parts, [("2,006.09".to_owned(), true)]);
        let (runs, _) = glyphs("12×3");
        assert_eq!(runs.len(), 3);
        assert!(size <= MAX_LCD_SIZE);
        let (runs, _) = glyphs("Invalid input");
        assert!(runs.iter().all(|g| !g.lcd));
    }
}
