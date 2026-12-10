# Calculator Desktop App — Build Plan (Rust + egui)

## 1. Goal
A cross-platform desktop calculator with a clean GUI, built in Rust using `egui` (via `eframe`). It supports everyday arithmetic and an optional scientific mode, with both mouse and keyboard input, a running expression display, and calculation history.

## 2. Tech Stack
- **Language:** Rust (stable)
- **GUI framework:** `egui` + `eframe` (native windowing/backend)
- **Expression parsing (optional, for advanced mode):** `meval` or a small hand-rolled recursive-descent parser
- **Packaging:** `cargo bundle` or native OS installers later (optional, Phase 5)

## 3. Project Setup
```bash
cargo new calculator
cd calculator
```

`Cargo.toml` dependencies:
```toml
[dependencies]
eframe = "0.28"
egui = "0.28"
```

## 4. Project Structure
```
calculator_app/
├── Cargo.toml
├── PLAN.md
└── src/
    ├── main.rs          # entry point, eframe setup
    ├── app.rs           # CalculatorApp struct + update() loop
    ├── engine.rs        # expression evaluation logic (no egui types)
    └── ui.rs            # display, keypad, and history rendering
```

## 5. Core Data Model
Keep expression editing and evaluation state explicit so button and keyboard input share one path.
```rust
struct CalculatorApp {
    expression: String,       // expression being entered
    display: String,          // current result or error
    clear_on_next_input: bool,
    scientific_mode: bool,
    history: Vec<HistoryEntry>,
}

struct HistoryEntry {
    expression: String,
    result: String,
}

enum CalcEvent {
    Digit(char), Operator(Op), Decimal, OpenParen, CloseParen,
    Equals, Clear, Backspace, ToggleSign, Scientific(ScientificFn),
}

enum Op { Add, Sub, Mul, Div, Power }
enum ScientificFn { Sqrt, Sin, Cos, Tan, Ln, Log10 }
```
Use a parser/evaluator in `engine.rs` for typed expressions, parentheses, and scientific functions. Keep history persistence out of scope unless explicitly added later.

## 6. Milestones

### Phase 1 — Skeleton
- [ ] `cargo new`, add `eframe`/`egui` deps
- [ ] Open a blank native window via `eframe::run_native`
- [ ] Render a static display label + 4x5 button grid (no logic yet)

### Phase 2 — Everyday Arithmetic
- [ ] Wire digit buttons (0–9) to append to `expression`
- [ ] Support `+ − × ÷`, parentheses, decimals, and sign toggle
- [ ] Wire `=` to evaluate the expression and show the result
- [ ] Wire `C`/`CE` and Backspace to reset or edit input
- [ ] Add unit tests for precedence, chained operations, and malformed expressions

### Phase 3 — Keyboard Input
- [ ] Map number keys, operator keys, parentheses, Enter (`=`), Backspace, and Escape (`C`)
- [ ] Route keyboard and button input through the same `CalcEvent` / `handle_event()` path
- [ ] Use egui input events and avoid processing the same key press more than once

### Phase 4 — Scientific Mode and History
- [ ] Add a clearly labeled control to show/hide scientific functions
- [ ] Support power, square root, sine, cosine, tangent, natural log, and base-10 log
- [ ] Document angle units (radians or degrees) in the UI; use one consistently
- [ ] Show recent expression/result pairs in a scrollable history panel
- [ ] Allow selecting a history entry to reuse its expression; history need not persist between launches

### Phase 5 — Polish
- [ ] Show helpful errors for division by zero, invalid syntax, and function-domain errors; allow editing or clearing after an error
- [ ] Button styling (sizing, spacing, rounded corners, hover/press states)
- [ ] Light/dark theme toggle
- [ ] Resizable window with min-size constraint
- [ ] Format large numbers (scientific notation fallback) and avoid floating-point display artifacts
- [ ] Check keyboard and mouse parity, focus behavior, and usability at the minimum window size

### Phase 6 — Extras (optional)
- [ ] Memory functions (M+, M-, MR, MC)
- [ ] Percentage (%) and additional scientific functions
- [ ] Copy result to clipboard (`arboard` crate)
- [ ] App icon + packaging for Windows/Linux/macOS

## 7. Key Implementation Notes
- Keep `engine.rs` independent of egui so evaluation logic is unit-testable in isolation.
- Use a single `CalcEvent` path for button and keyboard actions; handle each event once in `handle_event()` to avoid input behavior diverging.
- Prefer a well-tested expression parser/evaluator for precedence, parentheses, and scientific functions; validate that its supported syntax matches the UI.
- Avoid floating-point display artifacts (e.g. `0.1 + 0.2`) with a documented formatting policy and tests. Do not silently round the value used for subsequent calculations.
- Keep history entries as the original expression and formatted result. Persistence is not required for the first release.

## 8. Testing
- Unit tests in `engine.rs` for basic operations, precedence, parentheses, decimals, negative values, scientific functions, malformed expressions, division by zero, and function-domain errors.
- UI/input tests where practical, plus a manual pass confirming keyboard and mouse parity, history reuse, and recovery after errors.

## 9. Build & Run
```bash
cargo run              # dev
cargo build --release   # optimized binary
```
