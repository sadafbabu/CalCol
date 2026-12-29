use gloo_events::EventListener;
use gloo_timers::callback::Timeout;
use wasm_bindgen::JsCast;
use yew::prelude::*;

use crate::engine::latex::{expression_to_latex, format_decimal_latex, format_exact_latex};
use crate::engine::parser::{evaluate, format_number, AngleMode};
use crate::pwa::{copy_to_clipboard, render_latex_html, vibrate_tap};
use crate::storage::{load_memory, save_memory, HistoryEntry};

#[derive(Properties, PartialEq)]
struct MathViewProps {
    tex: String,
    #[prop_or(false)]
    display_mode: bool,
    #[prop_or_default]
    class: Classes,
}

#[function_component(MathView)]
fn math_view(props: &MathViewProps) -> Html {
    let container_ref = use_node_ref();
    let tex = props.tex.clone();
    let display_mode = props.display_mode;

    use_effect_with((tex, display_mode), {
        let container_ref = container_ref.clone();
        move |(tex_str, is_display)| {
            if let Some(el) = container_ref.cast::<web_sys::Element>() {
                let html = render_latex_html(tex_str, *is_display);
                el.set_inner_html(&html);
            }
            || ()
        }
    });

    html! { <div ref={container_ref} class={props.class.clone()} /> }
}

#[derive(Properties, PartialEq)]
pub struct CalculatorProps {
    pub on_record: Callback<HistoryEntry>,
    pub recall_expression: Option<String>,
    pub on_recall_consumed: Callback<()>,
}

#[function_component(CalculatorView)]
pub fn calculator_view(props: &CalculatorProps) -> Html {
    let expr = use_state(String::new);
    let evaluated_expr_tex = use_state(|| Option::<String>::None);
    let evaluated_val = use_state(|| Option::<f64>::None);
    let exact_mode = use_state(|| true);
    let error_msg = use_state(|| Option::<String>::None);
    let angle_mode = use_state(|| AngleMode::Deg);
    let shift_on = use_state(|| false);
    let ans = use_state(|| 0.0_f64);
    let memory = use_state(load_memory);
    let just_evaluated = use_state(|| false);
    let copied_kind = use_state(|| Option::<&'static str>::None);

    // Handle expression recalled from history drawer
    {
        let expr = expr.clone();
        let evaluated_expr_tex = evaluated_expr_tex.clone();
        let evaluated_val = evaluated_val.clone();
        let error_msg = error_msg.clone();
        let just_evaluated = just_evaluated.clone();
        let on_consumed = props.on_recall_consumed.clone();
        use_effect_with(props.recall_expression.clone(), move |recalled| {
            if let Some(val) = recalled {
                expr.set(val.clone());
                evaluated_expr_tex.set(None);
                evaluated_val.set(None);
                error_msg.set(None);
                just_evaluated.set(false);
                on_consumed.emit(());
            }
            || ()
        });
    }

    // Live evaluated preview while typing
    let live_value = if *just_evaluated {
        *evaluated_val
    } else {
        let cur = (*expr).trim();
        if cur.is_empty() {
            None
        } else {
            evaluate(cur, *angle_mode, *ans).ok()
        }
    };

    let exact_latex = live_value.and_then(format_exact_latex);

    let input_latex = if *just_evaluated {
        evaluated_expr_tex
            .as_ref()
            .cloned()
            .unwrap_or_else(|| expression_to_latex(&expr))
    } else if expr.is_empty() {
        "0".into()
    } else {
        expression_to_latex(&expr)
    };

    let output_latex = if let Some(v) = live_value {
        if *exact_mode {
            exact_latex
                .clone()
                .unwrap_or_else(|| format_decimal_latex(v))
        } else {
            format_decimal_latex(v)
        }
    } else {
        String::new()
    };

    let append_token = {
        let expr = expr.clone();
        let evaluated_expr_tex = evaluated_expr_tex.clone();
        let evaluated_val = evaluated_val.clone();
        let error_msg = error_msg.clone();
        let just_evaluated = just_evaluated.clone();
        let shift_on = shift_on.clone();
        Callback::from(move |(token, is_operator): (&'static str, bool)| {
            vibrate_tap();
            error_msg.set(None);
            shift_on.set(false);
            let mut next = if *just_evaluated {
                just_evaluated.set(false);
                evaluated_expr_tex.set(None);
                evaluated_val.set(None);
                if is_operator {
                    "Ans".to_string()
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
        let evaluated_expr_tex = evaluated_expr_tex.clone();
        let evaluated_val = evaluated_val.clone();
        let error_msg = error_msg.clone();
        let just_evaluated = just_evaluated.clone();
        let shift_on = shift_on.clone();
        Callback::from(move |_: ()| {
            vibrate_tap();
            expr.set(String::new());
            evaluated_expr_tex.set(None);
            evaluated_val.set(None);
            error_msg.set(None);
            just_evaluated.set(false);
            shift_on.set(false);
        })
    };

    let backspace = {
        let expr = expr.clone();
        let evaluated_expr_tex = evaluated_expr_tex.clone();
        let evaluated_val = evaluated_val.clone();
        let error_msg = error_msg.clone();
        let just_evaluated = just_evaluated.clone();
        let shift_on = shift_on.clone();
        Callback::from(move |_: ()| {
            vibrate_tap();
            error_msg.set(None);
            shift_on.set(false);
            if *just_evaluated {
                just_evaluated.set(false);
                evaluated_expr_tex.set(None);
                evaluated_val.set(None);
            }
            let mut cur = (*expr).clone();
            cur.pop();
            expr.set(cur);
        })
    };

    let evaluate_now = {
        let expr = expr.clone();
        let evaluated_expr_tex = evaluated_expr_tex.clone();
        let evaluated_val = evaluated_val.clone();
        let error_msg = error_msg.clone();
        let angle_mode = angle_mode.clone();
        let ans = ans.clone();
        let just_evaluated = just_evaluated.clone();
        let shift_on = shift_on.clone();
        let on_record = props.on_record.clone();
        Callback::from(move |_: ()| {
            vibrate_tap();
            shift_on.set(false);
            let raw = (*expr).trim().to_string();
            if raw.is_empty() {
                return;
            }
            match evaluate(&raw, *angle_mode, *ans) {
                Ok(val) => {
                    let formatted = format_number(val);
                    let expr_tex = expression_to_latex(&raw);
                    ans.set(val);
                    evaluated_expr_tex.set(Some(expr_tex));
                    evaluated_val.set(Some(val));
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
        let shift_on = shift_on.clone();
        Callback::from(move |_: ()| {
            vibrate_tap();
            error_msg.set(None);
            shift_on.set(false);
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

    // Physical keyboard support
    {
        let append_token = append_token.clone();
        let clear_all = clear_all.clone();
        let backspace = backspace.clone();
        let evaluate_now = evaluate_now.clone();
        use_effect(move || {
            let window = web_sys::window().expect("window available");
            let listener = EventListener::new(&window, "keydown", move |event| {
                if let Some(kb) = event.dyn_ref::<web_sys::KeyboardEvent>() {
                    if kb.meta_key() || kb.ctrl_key() || kb.alt_key() {
                        return;
                    }
                    if let Some(target) = kb.target() {
                        if let Some(el) = target.dyn_ref::<web_sys::Element>() {
                            let tag = el.tag_name();
                            if tag == "INPUT"
                                || tag == "TEXTAREA"
                                || tag == "SELECT"
                                || el.closest("[role=dialog]").ok().flatten().is_some()
                                || (tag == "BUTTON" && kb.key() == "Enter")
                            {
                                return;
                            }
                        }
                    }
                    match kb.key().as_str() {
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
        let shift_on = shift_on.clone();
        Callback::from(move |_: ()| {
            vibrate_tap();
            shift_on.set(false);
            angle_mode.set(match *angle_mode {
                AngleMode::Deg => AngleMode::Rad,
                AngleMode::Rad => AngleMode::Deg,
            });
        })
    };

    let on_toggle_exact = {
        let exact_mode = exact_mode.clone();
        let shift_on = shift_on.clone();
        Callback::from(move |_: ()| {
            vibrate_tap();
            shift_on.set(false);
            exact_mode.set(!*exact_mode);
        })
    };

    let on_toggle_shift = {
        let shift_on = shift_on.clone();
        Callback::from(move |_: MouseEvent| {
            vibrate_tap();
            shift_on.set(!*shift_on);
        })
    };

    let on_copy_val = {
        let expr = expr.clone();
        let copied_kind = copied_kind.clone();
        Callback::from(move |_: MouseEvent| {
            let txt = (*expr).trim().to_string();
            if txt.is_empty() {
                return;
            }
            vibrate_tap();
            copy_to_clipboard(&txt);
            copied_kind.set(Some("val"));
            let reset = copied_kind.clone();
            Timeout::new(1400, move || reset.set(None)).forget();
        })
    };

    let on_copy_tex = {
        let input_latex = input_latex.clone();
        let output_latex = output_latex.clone();
        let copied_kind = copied_kind.clone();
        Callback::from(move |_: MouseEvent| {
            vibrate_tap();
            let payload = if !output_latex.is_empty() && output_latex != input_latex {
                format!("{input_latex} = {output_latex}")
            } else {
                input_latex.clone()
            };
            copy_to_clipboard(&payload);
            copied_kind.set(Some("tex"));
            let reset = copied_kind.clone();
            Timeout::new(1400, move || reset.set(None)).forget();
        })
    };

    // Memory actions
    let mem_add = {
        let memory = memory.clone();
        let expr = expr.clone();
        let angle_mode = angle_mode.clone();
        let ans = ans.clone();
        let shift_on = shift_on.clone();
        Callback::from(move |_: ()| {
            vibrate_tap();
            shift_on.set(false);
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
        let shift_on = shift_on.clone();
        Callback::from(move |_: ()| {
            vibrate_tap();
            shift_on.set(false);
            if let Ok(v) = evaluate(&expr, *angle_mode, *ans) {
                let next = *memory - v;
                memory.set(next);
                save_memory(next);
            }
        })
    };
    let mem_recall = {
        let memory = memory.clone();
        let expr = expr.clone();
        let just_evaluated = just_evaluated.clone();
        let shift_on = shift_on.clone();
        Callback::from(move |_: ()| {
            vibrate_tap();
            shift_on.set(false);
            let val = format_number(*memory);
            if *just_evaluated {
                expr.set(val);
                just_evaluated.set(false);
            } else {
                expr.set(format!("{}{}", *expr, val));
            }
        })
    };
    let mem_clear = {
        let memory = memory.clone();
        let shift_on = shift_on.clone();
        Callback::from(move |_: ()| {
            vibrate_tap();
            shift_on.set(false);
            memory.set(0.0);
            save_memory(0.0);
        })
    };

    let is_shifted = *shift_on;
    let mem_active = memory.abs() > 1e-12;
    let has_exact = exact_latex.is_some();

    // Casio CW dual-legend scientific button helper
    let mk_sci = |pri_label: &'static str,
                  sec_label: &'static str,
                  pri_tok: &'static str,
                  pri_op: bool,
                  sec_tok: &'static str,
                  sec_op: bool| {
        let cb = append_token.clone();
        html! {
            <button
                type="button"
                class={classes!("cw-sci", is_shifted.then_some("is-shift-active"))}
                aria-label={if is_shifted { sec_label } else { pri_label }}
                onclick={Callback::from(move |_| {
                    if is_shifted {
                        cb.emit((sec_tok, sec_op));
                    } else {
                        cb.emit((pri_tok, pri_op));
                    }
                })}
            >
                <span class="cw-sec">{ sec_label }</span>
                <span class="cw-pri">{ pri_label }</span>
            </button>
        }
    };

    let mk_main = |label: &'static str, token: &'static str, is_op: bool, cls: &'static str| {
        let cb = append_token.clone();
        html! {
            <button
                type="button"
                class={cls}
                onclick={Callback::from(move |_| cb.emit((token, is_op)))}
            >
                { label }
            </button>
        }
    };

    html! {
        <section class="cw-calc" aria-label="Casio CW Style Scientific Calculator">
            // Casio ClassWiz Style Natural Textbook LaTeX LCD
            <div class="cw-lcd" aria-label="Natural Textbook Display">
                <div class="cw-lcd-bar">
                    <div class="cw-lcd-flags">
                        if is_shifted {
                            <span class="lcd-flag lcd-flag--inv">{ "S" }</span>
                        }
                        <button
                            type="button"
                            class="lcd-btn"
                            onclick={
                                let cb = on_toggle_angle.clone();
                                Callback::from(move |_| cb.emit(()))
                            }
                            aria-label="Switch Degrees or Radians"
                        >
                            { match *angle_mode { AngleMode::Deg => "DEG", AngleMode::Rad => "RAD" } }
                        </button>
                        <span class="lcd-sep">{ "·" }</span>
                        <span class="lcd-flag">{ "MATH" }</span>
                        if mem_active {
                            <span class="lcd-sep">{ "·" }</span>
                            <span class="lcd-flag lcd-memory" title={format!("Memory: {}", format_number(*memory))}>{ "M" }</span>
                        }
                        if has_exact {
                            <span class="lcd-sep">{ "·" }</span>
                            <button
                                type="button"
                                class="lcd-btn"
                                onclick={
                                    let cb = on_toggle_exact.clone();
                                    Callback::from(move |_| cb.emit(()))
                                }
                            >
                                { if *exact_mode { "EXACT" } else { "DEC" } }
                            </button>
                        }
                    </div>

                    <div class="cw-lcd-actions">
                        <button type="button" class="lcd-btn" onclick={on_copy_tex} aria-label="Copy LaTeX">
                            { if *copied_kind == Some("tex") { "TeX ✓" } else { "TeX" } }
                        </button>
                        <button type="button" class="lcd-btn" onclick={on_copy_val} aria-label="Copy value">
                            { if *copied_kind == Some("val") { "Copied" } else { "Copy" } }
                        </button>
                    </div>
                </div>

                // Top Line: Live LaTeX Natural Textbook Expression
                <div class="cw-lcd-input" role="textbox" aria-readonly="true" aria-label="LaTeX expression">
                    <MathView tex={input_latex} class={classes!("katex-input-line")} />
                </div>

                // Bottom Line: Exact Symbolic / Decimal LaTeX Output
                <div class="cw-lcd-output" aria-live="polite">
                    if let Some(err) = (*error_msg).clone() {
                        <span class="lcd-error">{ err }</span>
                    } else if !output_latex.is_empty() {
                        <MathView
                            tex={output_latex}
                            class={classes!("katex-output-line", (*just_evaluated).then_some("is-final"))}
                        />
                    } else {
                        <span class="lcd-placeholder">{ "\u{00a0}" }</span>
                    }
                </div>
            </div>

            // Casio CW Upper Scientific Deck (6 columns × 3 rows)
            <div class="cw-sci-deck" role="group" aria-label="Scientific functions">
                <button
                    type="button"
                    class={classes!("cw-sci", "cw-sci--shift", is_shifted.then_some("is-on"))}
                    onclick={on_toggle_shift}
                    aria-pressed={is_shifted.to_string()}
                >
                    <span class="cw-sec">{ "2nd" }</span>
                    <span class="cw-pri">{ "SHIFT" }</span>
                </button>

                { mk_sci("a/b", "1/x", "÷", true, "1÷(", false) }
                { mk_sci("√□", "∛□", "√(", false, "∛(", false) }
                { mk_sci("x²", "x³", "^2", true, "^3", true) }
                { mk_sci("x□", "|x|", "^(", true, "abs(", false) }

                <button
                    type="button"
                    class={classes!("cw-sci", is_shifted.then_some("is-shift-active"))}
                    aria-label={if is_shifted { "Switch angle mode" } else { "Switch exact or decimal result" }}
                    onclick={
                        let tog_ex = on_toggle_exact.clone();
                        let tog_ang = on_toggle_angle.clone();
                        Callback::from(move |_| {
                            if is_shifted {
                                tog_ang.emit(());
                            } else {
                                tog_ex.emit(());
                            }
                        })
                    }
                >
                    <span class="cw-sec">{ "D/R" }</span>
                    <span class="cw-pri">{ "S⇔D" }</span>
                </button>

                { mk_sci("sin", "sin⁻¹", "sin(", false, "asin(", false) }
                { mk_sci("cos", "cos⁻¹", "cos(", false, "acos(", false) }
                { mk_sci("tan", "tan⁻¹", "tan(", false, "atan(", false) }
                { mk_sci("ln", "eˣ", "ln(", false, "exp(", false) }
                { mk_sci("log", "10ˣ", "log(", false, "10^(", false) }
                { mk_sci("(", "log₂", "(", false, "log2(", false) }

                { mk_sci("π", "τ", "π", false, "τ", false) }
                { mk_sci("e", "%", "e", false, "%", true) }

                <button
                    type="button"
                    class={classes!("cw-sci", is_shifted.then_some("is-shift-active"))}
                    onclick={
                        let cb = append_token.clone();
                        let sign = toggle_sign.clone();
                        Callback::from(move |_| {
                            if is_shifted {
                                sign.emit(());
                            } else {
                                cb.emit(("!", true));
                            }
                        })
                    }
                >
                    <span class="cw-sec">{ "±" }</span>
                    <span class="cw-pri">{ "n!" }</span>
                </button>

                <button
                    type="button"
                    class={classes!("cw-sci", is_shifted.then_some("is-shift-active"))}
                    onclick={
                        let add = mem_add.clone();
                        let sub = mem_sub.clone();
                        Callback::from(move |_| {
                            if is_shifted {
                                sub.emit(());
                            } else {
                                add.emit(());
                            }
                        })
                    }
                >
                    <span class="cw-sec">{ "M−" }</span>
                    <span class="cw-pri">{ "M+" }</span>
                </button>

                <button
                    type="button"
                    class={classes!("cw-sci", is_shifted.then_some("is-shift-active"))}
                    onclick={
                        let rec = mem_recall.clone();
                        let clr = mem_clear.clone();
                        Callback::from(move |_| {
                            if is_shifted {
                                clr.emit(());
                            } else {
                                rec.emit(());
                            }
                        })
                    }
                >
                    <span class="cw-sec">{ "MC" }</span>
                    <span class="cw-pri">{ "MR" }</span>
                </button>

                { mk_sci(")", "round", ")", false, "round(", false) }
            </div>

            // Casio CW Lower Numeric & Operator Deck (5 columns × 4 rows)
            <div class="cw-main-deck" role="group" aria-label="Numeric and operator keypad">
                { mk_main("7", "7", false, "cw-key cw-key--num") }
                { mk_main("8", "8", false, "cw-key cw-key--num") }
                { mk_main("9", "9", false, "cw-key cw-key--num") }
                <button
                    type="button"
                    class="cw-key cw-key--ctrl"
                    aria-label="Delete last character"
                    onclick={Callback::from(move |_| backspace.emit(()))}
                >
                    { "DEL" }
                </button>
                <button
                    type="button"
                    class="cw-key cw-key--ctrl cw-key--clear"
                    aria-label="All clear"
                    onclick={Callback::from(move |_| clear_all.emit(()))}
                >
                    { "AC" }
                </button>

                { mk_main("4", "4", false, "cw-key cw-key--num") }
                { mk_main("5", "5", false, "cw-key cw-key--num") }
                { mk_main("6", "6", false, "cw-key cw-key--num") }
                { mk_main("×", "×", true, "cw-key cw-key--op") }
                { mk_main("÷", "÷", true, "cw-key cw-key--op") }

                { mk_main("1", "1", false, "cw-key cw-key--num") }
                { mk_main("2", "2", false, "cw-key cw-key--num") }
                { mk_main("3", "3", false, "cw-key cw-key--num") }
                { mk_main("+", "+", true, "cw-key cw-key--op") }
                { mk_main("−", "−", true, "cw-key cw-key--op") }

                { mk_main("0", "0", false, "cw-key cw-key--num") }
                { mk_main(".", ".", false, "cw-key cw-key--num") }
                { mk_main("×10ˣ", "×10^", true, "cw-key cw-key--num cw-key--exp") }
                { mk_main("Ans", "Ans", false, "cw-key cw-key--ctrl") }
                <button
                    type="button"
                    class="cw-key cw-key--exe"
                    aria-label="Execute calculation"
                    onclick={Callback::from(move |_| evaluate_now.emit(()))}
                >
                    { "EXE" }
                </button>
            </div>
        </section>
    }
}
