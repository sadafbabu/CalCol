use yew::prelude::*;

use crate::engine::programmer::{
    append_digit, apply_binary_op, backspace_digit, bitwise_not, format_radix, negate, toggle_bit,
    BitOp, Radix, WordWidth,
};
use crate::pwa::vibrate_tap;

#[function_component(ProgrammerView)]
pub fn programmer_view() -> Html {
    let value = use_state(|| 0_u64);
    let accumulator = use_state(|| Option::<u64>::None);
    let pending_op = use_state(|| Option::<BitOp>::None);
    let awaiting_operand = use_state(|| false);
    let radix = use_state(|| Radix::Dec);
    let width = use_state(|| WordWidth::Bits32);
    let bit_view = use_state(|| false);
    let error = use_state(|| Option::<String>::None);

    let on_digit = {
        let value = value.clone();
        let awaiting_operand = awaiting_operand.clone();
        let radix = radix.clone();
        let width = width.clone();
        let error = error.clone();
        Callback::from(move |d: u64| {
            vibrate_tap();
            error.set(None);
            let base_val = if *awaiting_operand {
                awaiting_operand.set(false);
                0
            } else {
                *value
            };
            value.set(append_digit(base_val, d, *radix, *width));
        })
    };

    let on_op = {
        let value = value.clone();
        let accumulator = accumulator.clone();
        let pending_op = pending_op.clone();
        let awaiting_operand = awaiting_operand.clone();
        let width = width.clone();
        let error = error.clone();
        Callback::from(move |op: BitOp| {
            vibrate_tap();
            error.set(None);
            if let (Some(acc), Some(prev_op)) = (*accumulator, *pending_op) {
                if !*awaiting_operand {
                    if let Some(res) = apply_binary_op(prev_op, acc, *value, *width) {
                        value.set(res);
                        accumulator.set(Some(res));
                    } else {
                        error.set(Some("Cannot divide by zero".into()));
                        accumulator.set(None);
                        pending_op.set(None);
                        return;
                    }
                }
            } else {
                accumulator.set(Some(*value));
            }
            pending_op.set(Some(op));
            awaiting_operand.set(true);
        })
    };

    let on_equals = {
        let value = value.clone();
        let accumulator = accumulator.clone();
        let pending_op = pending_op.clone();
        let awaiting_operand = awaiting_operand.clone();
        let width = width.clone();
        let error = error.clone();
        Callback::from(move |_: MouseEvent| {
            vibrate_tap();
            if let (Some(acc), Some(op)) = (*accumulator, *pending_op) {
                match apply_binary_op(op, acc, *value, *width) {
                    Some(res) => {
                        value.set(res);
                        accumulator.set(None);
                        pending_op.set(None);
                        awaiting_operand.set(true);
                        error.set(None);
                    }
                    None => {
                        error.set(Some("Cannot divide by zero".into()));
                    }
                }
            }
        })
    };

    let on_clear = {
        let value = value.clone();
        let accumulator = accumulator.clone();
        let pending_op = pending_op.clone();
        let awaiting_operand = awaiting_operand.clone();
        let error = error.clone();
        Callback::from(move |_: MouseEvent| {
            vibrate_tap();
            value.set(0);
            accumulator.set(None);
            pending_op.set(None);
            awaiting_operand.set(false);
            error.set(None);
        })
    };

    let on_backspace = {
        let value = value.clone();
        let radix = radix.clone();
        let width = width.clone();
        Callback::from(move |_: MouseEvent| {
            vibrate_tap();
            value.set(backspace_digit(*value, *radix, *width));
        })
    };

    let on_not = {
        let value = value.clone();
        let width = width.clone();
        Callback::from(move |_: MouseEvent| {
            vibrate_tap();
            value.set(bitwise_not(*value, *width));
        })
    };

    let on_neg = {
        let value = value.clone();
        let width = width.clone();
        Callback::from(move |_: MouseEvent| {
            vibrate_tap();
            value.set(negate(*value, *width));
        })
    };

    let on_cycle_width = {
        let width = width.clone();
        let value = value.clone();
        Callback::from(move |_: MouseEvent| {
            vibrate_tap();
            let next = width.next();
            width.set(next);
            value.set(*value & next.mask());
        })
    };

    let on_toggle_bits = {
        let bit_view = bit_view.clone();
        Callback::from(move |_: MouseEvent| {
            vibrate_tap();
            bit_view.set(!*bit_view);
        })
    };

    let current_base = radix.base() as u64;
    let masked = *value & width.mask();

    let render_radix_row = |r: Radix| {
        let active = *radix == r;
        let radix_state = radix.clone();
        html! {
            <button
                type="button"
                class={classes!("radix-row", active.then_some("is-active"))}
                onclick={Callback::from(move |_| {
                    vibrate_tap();
                    radix_state.set(r);
                })}
            >
                <span class="radix-label">{ r.label() }</span>
                <span class="radix-value">{ format_radix(masked, r, *width) }</span>
            </button>
        }
    };

    let mk_digit = |label: &'static str, d: u64| {
        let enabled = d < current_base;
        let cb = on_digit.clone();
        html! {
            <button
                type="button"
                class="key key--num key--prog"
                disabled={!enabled}
                onclick={Callback::from(move |_| cb.emit(d))}
            >
                { label }
            </button>
        }
    };

    let mk_op = |label: &'static str, op: BitOp, extra: &'static str| {
        let cb = on_op.clone();
        let active = *pending_op == Some(op) && *awaiting_operand;
        html! {
            <button
                type="button"
                class={classes!(extra, active.then_some("is-selected"))}
                onclick={Callback::from(move |_| cb.emit(op))}
            >
                { label }
            </button>
        }
    };

    let shown_bits = width.bits().min(16);

    html! {
        <section class="tool-shell" aria-label="Programmer Calculator">
            <div class="panel-card prog-display">
                <div class="prog-toolbar">
                    <button type="button" class="ctrl-chip" onclick={on_cycle_width}>
                        { width.label() }
                    </button>
                    <button
                        type="button"
                        class={classes!("ctrl-chip", (*bit_view).then_some("is-active"))}
                        onclick={on_toggle_bits}
                    >
                        { if *bit_view { "Keypad" } else { "Bit Toggles" } }
                    </button>
                </div>

                if let (Some(acc), Some(op)) = (*accumulator, *pending_op) {
                    <div class="calc-history-line">
                        { format!("{} {}", format_radix(acc, *radix, *width), op.symbol()) }
                    </div>
                }

                <div class="calc-readout calc-readout--medium">
                    { format_radix(masked, *radix, *width) }
                </div>

                if let Some(err) = (*error).clone() {
                    <div class="calc-error-text">{ err }</div>
                }

                <div class="radix-stack">
                    { render_radix_row(Radix::Hex) }
                    { render_radix_row(Radix::Dec) }
                    { render_radix_row(Radix::Oct) }
                    { render_radix_row(Radix::Bin) }
                </div>
            </div>

            // Bitwise operation strip
            <div class="bitop-strip">
                { mk_op("AND", BitOp::And, "sci-key") }
                { mk_op("OR", BitOp::Or, "sci-key") }
                { mk_op("XOR", BitOp::Xor, "sci-key") }
                <button type="button" class="sci-key" onclick={on_not}>{ "NOT" }</button>
                { mk_op("<<", BitOp::Shl, "sci-key") }
                { mk_op(">>", BitOp::Shr, "sci-key") }
            </div>

            if *bit_view {
                <div class="panel-card">
                    <h2 class="section-heading">{ format!("Interactive Bits ({}–0)", shown_bits - 1) }</h2>
                    <div class="bit-grid">
                        { for (0..shown_bits).rev().map(|idx| {
                            let is_one = ((masked >> idx) & 1) == 1;
                            let value_state = value.clone();
                            let w = *width;
                            html! {
                                <button
                                    type="button"
                                    class={classes!("bit-cell", is_one.then_some("is-one"))}
                                    onclick={Callback::from(move |_| {
                                        vibrate_tap();
                                        value_state.set(toggle_bit(*value_state, idx, w));
                                    })}
                                >
                                    <span class="bit-val">{ if is_one { "1" } else { "0" } }</span>
                                    <span class="bit-idx">{ idx }</span>
                                </button>
                            }
                        }) }
                    </div>
                </div>
            } else {
                <div class="prog-keypad">
                    { mk_digit("A", 10) }
                    { mk_digit("B", 11) }
                    <button type="button" class="key key--util key--danger key--prog" onclick={on_clear}>{ "AC" }</button>
                    <button type="button" class="key key--util key--prog" onclick={on_backspace}>{ "⌫" }</button>
                    { mk_op("÷", BitOp::Div, "key key--op key--prog") }

                    { mk_digit("C", 12) }
                    { mk_digit("D", 13) }
                    { mk_digit("7", 7) }
                    { mk_digit("8", 8) }
                    { mk_digit("9", 9) }

                    { mk_digit("E", 14) }
                    { mk_digit("F", 15) }
                    { mk_digit("4", 4) }
                    { mk_digit("5", 5) }
                    { mk_digit("6", 6) }

                    { mk_op("×", BitOp::Mul, "key key--op key--prog") }
                    { mk_op("−", BitOp::Sub, "key key--op key--prog") }
                    { mk_digit("1", 1) }
                    { mk_digit("2", 2) }
                    { mk_digit("3", 3) }

                    { mk_op("+", BitOp::Add, "key key--op key--prog") }
                    <button type="button" class="key key--util key--prog" onclick={on_neg}>{ "±" }</button>
                    { mk_digit("0", 0) }
                    <button type="button" class="key key--eq key--prog key--span2" onclick={on_equals}>{ "=" }</button>
                </div>
            }
        </section>
    }
}
