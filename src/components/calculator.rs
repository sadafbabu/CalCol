use gloo_events::EventListener;
use gloo_timers::callback::Timeout;
use wasm_bindgen::JsCast;
use yew::prelude::*;

use crate::engine::parser::{evaluate, format_number, AngleMode};
use crate::pwa::{copy_to_clipboard, vibrate_tap};
use crate::storage::{load_memory, save_memory, HistoryEntry};

#[derive(Properties, PartialEq)]
pub struct CalculatorProps {
    pub on_record: Callback<HistoryEntry>,
    pub recall_expression: Option<String>,
    pub on_recall_consumed: Callback<()>,
}

#[function_component(CalculatorView)]
pub fn calculator_view(props: &CalculatorProps) -> Html {
    let expr = use_state(String::new);
    let last_expr = use_state(String::new);
    let error_msg = use_state(|| Option::<String>::None);
    let angle_mode = use_state(|| AngleMode::Deg);
    let sci_open = use_state(|| true);
    let inv_mode = use_state(|| false);
    let ans = use_state(|| 0.0_f64);
    let memory = use_state(load_memory);
    let just_evaluated = use_state(|| false);
    let copied = use_state(|| false);

    // Handle expression recalled from history drawer
    {
        let expr = expr.clone();
        let error_msg = error_msg.clone();
        let just_evaluated = just_evaluated.clone();
        let on_consumed = props.on_recall_consumed.clone();
        use_effect_with(props.recall_expression.clone(), move |recalled| {
            if let Some(val) = recalled {
                expr.set(val.clone());
                error_msg.set(None);
                just_evaluated.set(false);
                on_consumed.emit(());
            }
            || ()
        });
    }

    // Live preview while typing
    let live_preview = {
        let current = (*expr).trim();
        if current.is_empty() || *just_evaluated {
            None
        } else {
            evaluate(current, *angle_mode, *ans)
                .ok()
                .map(format_number)
                .filter(|formatted| formatted != current)
        }
    };

    let append_token = {
        let expr = expr.clone();
        let error_msg = error_msg.clone();
        let just_evaluated = just_evaluated.clone();
        Callback::from(move |(token, is_operator): (&'static str, bool)| {
            vibrate_tap();
            error_msg.set(None);
            let mut next = if *just_evaluated {
                just_evaluated.set(false);
                if is_operator {
                    (*expr).clone()
                } else {
                    String::new()
                }
            } else {
                (*expr).clone()
            };

            if next.len() < 120 {
                next.push_str(token);
                expr.set(next);
            }
        })
    };

    let clear_all = {
        let expr = expr.clone();
        let last_expr = last_expr.clone();
        let error_msg = error_msg.clone();
        let just_evaluated = just_evaluated.clone();
        Callback::from(move |_: ()| {
            vibrate_tap();
            expr.set(String::new());
            last_expr.set(String::new());
            error_msg.set(None);
            just_evaluated.set(false);
        })
    };

    let backspace = {
        let expr = expr.clone();
        let error_msg = error_msg.clone();
        let just_evaluated = just_evaluated.clone();
        Callback::from(move |_: ()| {
            vibrate_tap();
            error_msg.set(None);
            just_evaluated.set(false);
            let mut cur = (*expr).clone();
            cur.pop();
            expr.set(cur);
        })
    };

    let evaluate_now = {
        let expr = expr.clone();
        let last_expr = last_expr.clone();
        let error_msg = error_msg.clone();
        let angle_mode = angle_mode.clone();
        let ans = ans.clone();
        let just_evaluated = just_evaluated.clone();
        let on_record = props.on_record.clone();
        Callback::from(move |_: ()| {
            vibrate_tap();
            let raw = (*expr).trim().to_string();
            if raw.is_empty() {
                return;
            }
            match evaluate(&raw, *angle_mode, *ans) {
                Ok(val) => {
                    let formatted = format_number(val);
                    ans.set(val);
                    last_expr.set(format!("{raw} ="));
                    expr.set(formatted.clone());
                    error_msg.set(None);
                    just_evaluated.set(true);
                    on_record.emit(HistoryEntry {
                        expression: raw,
                        result: formatted,
                        mode: match *angle_mode {
                            AngleMode::Deg => "DEG".into(),
                            AngleMode::Rad => "RAD".into(),
                        },
                    });
                }
                Err(err) => {
                    error_msg.set(Some(err.to_string()));
                }
            }
        })
    };

    let toggle_sign = {
        let expr = expr.clone();
        let error_msg = error_msg.clone();
        let just_evaluated = just_evaluated.clone();
        Callback::from(move |_: MouseEvent| {
            vibrate_tap();
            error_msg.set(None);
            just_evaluated.set(false);
            let cur = (*expr).clone();
            if let Some(stripped) = cur.strip_prefix('-') {
                expr.set(stripped.to_string());
            } else if !cur.is_empty() {
                expr.set(format!("-{cur}"));
            } else {
                expr.set("-".into());
            }
        })
    };

    // Physical keyboard support for desktop & mobile external keyboards
    {
        let append_token = append_token.clone();
        let clear_all = clear_all.clone();
        let backspace = backspace.clone();
        let evaluate_now = evaluate_now.clone();
        use_effect_with((), move |_| {
            let window = web_sys::window().expect("window available");
            let listener = EventListener::new(&window, "keydown", move |event| {
                if let Some(kb) = event.dyn_ref::<web_sys::KeyboardEvent>() {
                    if kb.meta_key() || kb.ctrl_key() || kb.alt_key() {
                        return;
                    }
                    // Ignore when typing inside an input/select element
                    if let Some(target) = kb.target() {
                        if let Some(el) = target.dyn_ref::<web_sys::Element>() {
                            let tag = el.tag_name();
                            if tag == "INPUT" || tag == "TEXTAREA" || tag == "SELECT" {
                                return;
                            }
                        }
                    }
                    let key = kb.key();
                    match key.as_str() {
                        "0" => append_token.emit(("0", false)),
                        "1" => append_token.emit(("1", false)),
                        "2" => append_token.emit(("2", false)),
                        "3" => append_token.emit(("3", false)),
                        "4" => append_token.emit(("4", false)),
                        "5" => append_token.emit(("5", false)),
                        "6" => append_token.emit(("6", false)),
                        "7" => append_token.emit(("7", false)),
                        "8" => append_token.emit(("8", false)),
                        "9" => append_token.emit(("9", false)),
                        "." => append_token.emit((".", false)),
                        "+" => append_token.emit(("+", true)),
                        "-" => append_token.emit(("−", true)),
                        "*" => append_token.emit(("×", true)),
                        "/" => {
                            kb.prevent_default();
                            append_token.emit(("÷", true));
                        }
                        "^" => append_token.emit(("^", true)),
                        "%" => append_token.emit(("%", true)),
                        "!" => append_token.emit(("!", true)),
                        "(" => append_token.emit(("(", false)),
                        ")" => append_token.emit((")", false)),
                        "Enter" | "=" => {
                            kb.prevent_default();
                            evaluate_now.emit(());
                        }
                        "Backspace" => {
                            kb.prevent_default();
                            backspace.emit(());
                        }
                        "Escape" => {
                            kb.prevent_default();
                            clear_all.emit(());
                        }
                        _ => {}
                    }
                }
            });
            move || drop(listener)
        });
    }

    let on_toggle_angle = {
        let angle_mode = angle_mode.clone();
        Callback::from(move |_: MouseEvent| {
            vibrate_tap();
            angle_mode.set(match *angle_mode {
                AngleMode::Deg => AngleMode::Rad,
                AngleMode::Rad => AngleMode::Deg,
            });
        })
    };

    let on_toggle_sci = {
        let sci_open = sci_open.clone();
        Callback::from(move |_: MouseEvent| {
            vibrate_tap();
            sci_open.set(!*sci_open);
        })
    };

    let on_toggle_inv = {
        let inv_mode = inv_mode.clone();
        Callback::from(move |_: MouseEvent| {
            vibrate_tap();
            inv_mode.set(!*inv_mode);
        })
    };

    let on_copy = {
        let expr = expr.clone();
        let copied = copied.clone();
        Callback::from(move |_: MouseEvent| {
            let txt = (*expr).trim().to_string();
            if txt.is_empty() {
                return;
            }
            vibrate_tap();
            copy_to_clipboard(&txt);
            copied.set(true);
            let copied_reset = copied.clone();
            Timeout::new(1500, move || copied_reset.set(false)).forget();
        })
    };

    // Memory actions
    let mem_clear = {
        let memory = memory.clone();
        Callback::from(move |_: MouseEvent| {
            vibrate_tap();
            memory.set(0.0);
            save_memory(0.0);
        })
    };
    let mem_recall = {
        let memory = memory.clone();
        let expr = expr.clone();
        let just_evaluated = just_evaluated.clone();
        Callback::from(move |_: MouseEvent| {
            vibrate_tap();
            let val = format_number(*memory);
            if *just_evaluated {
                expr.set(val);
                just_evaluated.set(false);
            } else {
                expr.set(format!("{}{}", *expr, val));
            }
        })
    };
    let mem_add = {
        let memory = memory.clone();
        let expr = expr.clone();
        let angle_mode = angle_mode.clone();
        let ans = ans.clone();
        Callback::from(move |_: MouseEvent| {
            vibrate_tap();
            if let Ok(v) = evaluate(&expr, *angle_mode, *ans) {
                let next = *memory + v;
                memory.set(next);
                save_memory(next);
            }
        })
    };
    let mem_sub = {
        let memory = memory.clone();
        let expr = expr.clone();
        let angle_mode = angle_mode.clone();
        let ans = ans.clone();
        Callback::from(move |_: MouseEvent| {
            vibrate_tap();
            if let Ok(v) = evaluate(&expr, *angle_mode, *ans) {
                let next = *memory - v;
                memory.set(next);
                save_memory(next);
            }
        })
    };

    let mk_btn = |label: &'static str, token: &'static str, is_op: bool, class: &'static str| {
        let cb = append_token.clone();
        html! {
            <button
                type="button"
                class={class}
                onclick={Callback::from(move |_| cb.emit((token, is_op)))}
            >
                { label }
            </button>
        }
    };

    let display_text = if expr.is_empty() {
        "0".to_string()
    } else {
        (*expr).clone()
    };

    let display_size_class = if display_text.len() > 16 {
        "calc-readout calc-readout--compact"
    } else if display_text.len() > 11 {
        "calc-readout calc-readout--medium"
    } else {
        "calc-readout"
    };

    let mem_active = memory.abs() > 1e-12;

    html! {
        <section class="calc-shell" aria-label="Scientific Calculator">
            // Display Deck
            <div class="calc-display">
                <div class="calc-display-meta">
                    <div class="calc-meta-left">
                        <button
                            type="button"
                            class="ctrl-chip"
                            onclick={on_toggle_angle}
                            aria-label="Toggle angle unit between Degrees and Radians"
                        >
                            { match *angle_mode { AngleMode::Deg => "DEG", AngleMode::Rad => "RAD" } }
                        </button>
                        <button
                            type="button"
                            class={classes!("ctrl-chip", (*sci_open).then_some("is-active"))}
                            onclick={on_toggle_sci}
                            aria-pressed={(*sci_open).to_string()}
                        >
                            { if *sci_open { "SCI" } else { "STD" } }
                        </button>
                        if mem_active {
                            <span class="meta-mem-tag">{ format!("M {}", format_number(*memory)) }</span>
                        }
                    </div>
                    <button
                        type="button"
                        class="ctrl-chip"
                        onclick={on_copy}
                        aria-label="Copy current readout"
                    >
                        { if *copied { "Copied" } else { "Copy" } }
                    </button>
                </div>

                <div class="calc-history-line" aria-live="off">
                    { (*last_expr).clone() }
                </div>

                <div class={display_size_class} role="textbox" aria-readonly="true" aria-label="Calculator display">
                    { display_text }
                </div>

                <div class="calc-preview-line" aria-live="polite">
                    if let Some(err) = (*error_msg).clone() {
                        <span class="calc-error-text">{ err }</span>
                    } else if let Some(prev) = live_preview {
                        <span class="calc-preview-text">{ format!("= {prev}") }</span>
                    } else {
                        <span class="calc-preview-placeholder">{ "\u{00a0}" }</span>
                    }
                </div>
            </div>

            // Memory Bar
            <div class="mem-strip" role="group" aria-label="Memory controls">
                <button type="button" class="mem-btn" onclick={mem_clear} disabled={!mem_active}>{ "MC" }</button>
                <button type="button" class="mem-btn" onclick={mem_recall} disabled={!mem_active}>{ "MR" }</button>
                <button type="button" class="mem-btn" onclick={mem_add}>{ "M+" }</button>
                <button type="button" class="mem-btn" onclick={mem_sub}>{ "M−" }</button>
                { mk_btn("Ans", "Ans", false, "mem-btn") }
            </div>

            // Scientific Functions Grid (collapsible for compact mobile standard mode)
            if *sci_open {
                <div class="sci-grid" role="group" aria-label="Scientific functions">
                    <button
                        type="button"
                        class={classes!("sci-key", (*inv_mode).then_some("is-accent"))}
                        onclick={on_toggle_inv}
                        aria-pressed={(*inv_mode).to_string()}
                    >
                        { "2nd" }
                    </button>
                    if *inv_mode {
                        { mk_btn("sin⁻¹", "asin(", false, "sci-key") }
                        { mk_btn("cos⁻¹", "acos(", false, "sci-key") }
                        { mk_btn("tan⁻¹", "atan(", false, "sci-key") }
                        { mk_btn("eˣ", "exp(", false, "sci-key") }
                    } else {
                        { mk_btn("sin", "sin(", false, "sci-key") }
                        { mk_btn("cos", "cos(", false, "sci-key") }
                        { mk_btn("tan", "tan(", false, "sci-key") }
                        { mk_btn("ln", "ln(", false, "sci-key") }
                    }

                    if *inv_mode {
                        { mk_btn("log₂", "log2(", false, "sci-key") }
                        { mk_btn("∛", "cbrt(", false, "sci-key") }
                        { mk_btn("x²", "^2", true, "sci-key") }
                        { mk_btn("|x|", "abs(", false, "sci-key") }
                        { mk_btn("τ", "τ", false, "sci-key") }
                    } else {
                        { mk_btn("log", "log(", false, "sci-key") }
                        { mk_btn("√", "√(", false, "sci-key") }
                        { mk_btn("xʸ", "^", true, "sci-key") }
                        { mk_btn("n!", "!", true, "sci-key") }
                        { mk_btn("π", "π", false, "sci-key") }
                    }

                    { mk_btn("(", "(", false, "sci-key") }
                    { mk_btn(")", ")", false, "sci-key") }
                    { mk_btn("e", "e", false, "sci-key") }
                    { mk_btn("1/x", "1÷(", false, "sci-key") }
                    <button type="button" class="sci-key" onclick={toggle_sign}>{ "±" }</button>
                </div>
            }

            // Primary Tactile Keypad (Thumb-Zone Optimized)
            <div class="keypad-grid" role="group" aria-label="Numeric and operator keypad">
                <button
                    type="button"
                    class="key key--util key--danger"
                    onclick={Callback::from(move |_| clear_all.emit(()))}
                >
                    { "AC" }
                </button>
                <button
                    type="button"
                    class="key key--util"
                    aria-label="Backspace"
                    onclick={Callback::from(move |_| backspace.emit(()))}
                >
                    { "⌫" }
                </button>
                { mk_btn("%", "%", true, "key key--util") }
                { mk_btn("÷", "÷", true, "key key--op") }

                { mk_btn("7", "7", false, "key key--num") }
                { mk_btn("8", "8", false, "key key--num") }
                { mk_btn("9", "9", false, "key key--num") }
                { mk_btn("×", "×", true, "key key--op") }

                { mk_btn("4", "4", false, "key key--num") }
                { mk_btn("5", "5", false, "key key--num") }
                { mk_btn("6", "6", false, "key key--num") }
                { mk_btn("−", "−", true, "key key--op") }

                { mk_btn("1", "1", false, "key key--num") }
                { mk_btn("2", "2", false, "key key--num") }
                { mk_btn("3", "3", false, "key key--num") }
                { mk_btn("+", "+", true, "key key--op") }

                { mk_btn("00", "00", false, "key key--num") }
                { mk_btn("0", "0", false, "key key--num") }
                { mk_btn(".", ".", false, "key key--num") }
                <button
                    type="button"
                    class="key key--eq"
                    aria-label="Evaluate expression"
                    onclick={Callback::from(move |_| evaluate_now.emit(()))}
                >
                    { "=" }
                </button>
            </div>
        </section>
    }
}
