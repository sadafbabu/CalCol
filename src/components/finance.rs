use web_sys::HtmlInputElement;
use yew::prelude::*;

use crate::engine::finance::{calculate_discount, calculate_loan, calculate_tip_split};
use crate::pwa::vibrate_tap;

#[derive(Clone, Copy, PartialEq, Eq)]
enum FinanceTab {
    Loan,
    Discount,
    TipSplit,
}

fn fmt_money(v: f64) -> String {
    format!("{v:.2}")
}

#[function_component(FinanceView)]
pub fn finance_view() -> Html {
    let tab = use_state(|| FinanceTab::Loan);

    // Loan inputs
    let principal = use_state(|| "25000".to_string());
    let apr = use_state(|| "7.5".to_string());
    let months = use_state(|| "60".to_string());

    // Discount inputs
    let price = use_state(|| "1200".to_string());
    let discount_pct = use_state(|| "20".to_string());
    let tax_pct = use_state(|| "5".to_string());

    // Tip / Split inputs
    let bill = use_state(|| "84.50".to_string());
    let tip_pct = use_state(|| "15".to_string());
    let people = use_state(|| "3".to_string());

    let bind_input = |state: UseStateHandle<String>| {
        Callback::from(move |e: InputEvent| {
            if let Some(el) = e.target_dyn_into::<HtmlInputElement>() {
                state.set(el.value());
            }
        })
    };

    let select_tab = |target: FinanceTab| {
        let tab = tab.clone();
        Callback::from(move |_: MouseEvent| {
            vibrate_tap();
            tab.set(target);
        })
    };

    html! {
        <section class="tool-shell" aria-label="Finance Toolkit">
            <div class="cat-strip" role="tablist" aria-label="Finance calculators">
                <button
                    type="button"
                    role="tab"
                    aria-selected={(*tab == FinanceTab::Loan).to_string()}
                    class={classes!("seg-btn", (*tab == FinanceTab::Loan).then_some("is-active"))}
                    onclick={select_tab(FinanceTab::Loan)}
                >
                    { "Loan / EMI" }
                </button>
                <button
                    type="button"
                    role="tab"
                    aria-selected={(*tab == FinanceTab::Discount).to_string()}
                    class={classes!("seg-btn", (*tab == FinanceTab::Discount).then_some("is-active"))}
                    onclick={select_tab(FinanceTab::Discount)}
                >
                    { "Discount & Tax" }
                </button>
                <button
                    type="button"
                    role="tab"
                    aria-selected={(*tab == FinanceTab::TipSplit).to_string()}
                    class={classes!("seg-btn", (*tab == FinanceTab::TipSplit).then_some("is-active"))}
                    onclick={select_tab(FinanceTab::TipSplit)}
                >
                    { "Tip & Split" }
                </button>
            </div>

            { match *tab {
                FinanceTab::Loan => {
                    let p = principal.trim().parse::<f64>().unwrap_or(0.0);
                    let r = apr.trim().parse::<f64>().unwrap_or(f64::NAN);
                    let m = months.trim().parse::<u32>().unwrap_or(0);
                    let calc = calculate_loan(p, r, m);
                    html! {
                        <div class="panel-card">
                            <div class="form-grid">
                                <label class="input-group">
                                    <span class="field-label">{ "Loan Principal" }</span>
                                    <input type="text" inputmode="decimal" class="mono-input" value={(*principal).clone()} oninput={bind_input(principal.clone())} />
                                </label>
                                <label class="input-group">
                                    <span class="field-label">{ "Annual Interest (%)" }</span>
                                    <input type="text" inputmode="decimal" class="mono-input" value={(*apr).clone()} oninput={bind_input(apr.clone())} />
                                </label>
                                <label class="input-group">
                                    <span class="field-label">{ "Term (Months)" }</span>
                                    <input type="text" inputmode="numeric" class="mono-input" value={(*months).clone()} oninput={bind_input(months.clone())} />
                                </label>
                            </div>

                            if let Some(res) = calc {
                                <div class="result-banner">
                                    <div>
                                        <div class="result-caption">{ "Monthly Payment (EMI)" }</div>
                                        <div class="result-value">{ fmt_money(res.monthly_emi) }</div>
                                    </div>
                                </div>
                                <div class="metric-grid">
                                    <div class="metric-tile">
                                        <span class="metric-label">{ "Total Interest" }</span>
                                        <span class="metric-num">{ fmt_money(res.total_interest) }</span>
                                    </div>
                                    <div class="metric-tile">
                                        <span class="metric-label">{ "Total Payable" }</span>
                                        <span class="metric-num">{ fmt_money(res.total_payment) }</span>
                                    </div>
                                    <div class="metric-tile">
                                        <span class="metric-label">{ "Interest Share" }</span>
                                        <span class="metric-num">{ format!("{:.1}%", res.interest_share_pct) }</span>
                                    </div>
                                </div>
                            } else {
                                <p class="calc-error-text">{ "Enter a positive principal, non-negative rate, and at least 1 month." }</p>
                            }
                        </div>
                    }
                }
                FinanceTab::Discount => {
                    let pr = price.trim().parse::<f64>().unwrap_or(-1.0);
                    let dc = discount_pct.trim().parse::<f64>().unwrap_or(-1.0);
                    let tx = tax_pct.trim().parse::<f64>().unwrap_or(-1.0);
                    let calc = calculate_discount(pr, dc, tx);
                    html! {
                        <div class="panel-card">
                            <div class="form-grid">
                                <label class="input-group">
                                    <span class="field-label">{ "Original Price" }</span>
                                    <input type="text" inputmode="decimal" class="mono-input" value={(*price).clone()} oninput={bind_input(price.clone())} />
                                </label>
                                <label class="input-group">
                                    <span class="field-label">{ "Discount (%)" }</span>
                                    <input type="text" inputmode="decimal" class="mono-input" value={(*discount_pct).clone()} oninput={bind_input(discount_pct.clone())} />
                                </label>
                                <label class="input-group">
                                    <span class="field-label">{ "Tax / VAT (%)" }</span>
                                    <input type="text" inputmode="decimal" class="mono-input" value={(*tax_pct).clone()} oninput={bind_input(tax_pct.clone())} />
                                </label>
                            </div>

                            if let Some(res) = calc {
                                <div class="result-banner">
                                    <div>
                                        <div class="result-caption">{ "Final Price" }</div>
                                        <div class="result-value">{ fmt_money(res.final_price) }</div>
                                    </div>
                                </div>
                                <div class="metric-grid">
                                    <div class="metric-tile">
                                        <span class="metric-label">{ "You Save" }</span>
                                        <span class="metric-num is-positive">{ fmt_money(res.savings) }</span>
                                    </div>
                                    <div class="metric-tile">
                                        <span class="metric-label">{ "Subtotal" }</span>
                                        <span class="metric-num">{ fmt_money(res.subtotal) }</span>
                                    </div>
                                    <div class="metric-tile">
                                        <span class="metric-label">{ "Tax Amount" }</span>
                                        <span class="metric-num">{ fmt_money(res.tax_amount) }</span>
                                    </div>
                                </div>
                            } else {
                                <p class="calc-error-text">{ "Enter a valid price, discount (0–100%), and tax percentage." }</p>
                            }
                        </div>
                    }
                }
                FinanceTab::TipSplit => {
                    let b = bill.trim().parse::<f64>().unwrap_or(-1.0);
                    let t = tip_pct.trim().parse::<f64>().unwrap_or(-1.0);
                    let ppl = people.trim().parse::<u32>().unwrap_or(0);
                    let calc = calculate_tip_split(b, t, ppl);
                    html! {
                        <div class="panel-card">
                            <div class="form-grid">
                                <label class="input-group">
                                    <span class="field-label">{ "Bill Amount" }</span>
                                    <input type="text" inputmode="decimal" class="mono-input" value={(*bill).clone()} oninput={bind_input(bill.clone())} />
                                </label>
                                <label class="input-group">
                                    <span class="field-label">{ "Tip (%)" }</span>
                                    <input type="text" inputmode="decimal" class="mono-input" value={(*tip_pct).clone()} oninput={bind_input(tip_pct.clone())} />
                                </label>
                                <label class="input-group">
                                    <span class="field-label">{ "Split Between (People)" }</span>
                                    <input type="text" inputmode="numeric" class="mono-input" value={(*people).clone()} oninput={bind_input(people.clone())} />
                                </label>
                            </div>

                            <div class="quick-tips">
                                { for ["10", "15", "18", "20"].iter().map(|&pct| {
                                    let tip_state = tip_pct.clone();
                                    let active = tip_pct.trim() == pct;
                                    html! {
                                        <button
                                            type="button"
                                            class={classes!("ctrl-chip", active.then_some("is-active"))}
                                            onclick={Callback::from(move |_| {
                                                vibrate_tap();
                                                tip_state.set(pct.into());
                                            })}
                                        >
                                            { format!("{pct}%") }
                                        </button>
                                    }
                                }) }
                            </div>

                            if let Some(res) = calc {
                                <div class="result-banner">
                                    <div>
                                        <div class="result-caption">{ "Per Person" }</div>
                                        <div class="result-value">{ fmt_money(res.per_person) }</div>
                                    </div>
                                </div>
                                <div class="metric-grid">
                                    <div class="metric-tile">
                                        <span class="metric-label">{ "Tip Total" }</span>
                                        <span class="metric-num">{ fmt_money(res.tip_amount) }</span>
                                    </div>
                                    <div class="metric-tile">
                                        <span class="metric-label">{ "Total Bill" }</span>
                                        <span class="metric-num">{ fmt_money(res.total_bill) }</span>
                                    </div>
                                </div>
                            } else {
                                <p class="calc-error-text">{ "Enter a valid bill, tip percentage, and at least 1 person." }</p>
                            }
                        </div>
                    }
                }
            } }
        </section>
    }
}
