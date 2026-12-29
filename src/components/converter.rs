use web_sys::{HtmlInputElement, HtmlSelectElement};
use yew::prelude::*;

use crate::engine::converter::{convert, units_for, UnitCategory};
use crate::engine::parser::format_number;
use crate::pwa::vibrate_tap;

#[function_component(ConverterView)]
pub fn converter_view() -> Html {
    let category = use_state(|| UnitCategory::Length);
    let from_unit = use_state(|| "m".to_string());
    let to_unit = use_state(|| "ft".to_string());
    let raw_input = use_state(|| "1".to_string());

    let units = units_for(*category);
    let parsed_value = raw_input.trim().parse::<f64>().ok();
    let converted = parsed_value
        .and_then(|v| convert(*category, v, &from_unit, &to_unit))
        .map(format_number)
        .unwrap_or_else(|| "—".into());

    let on_select_category = {
        let category = category.clone();
        let from_unit = from_unit.clone();
        let to_unit = to_unit.clone();
        Callback::from(move |next_cat: UnitCategory| {
            vibrate_tap();
            let list = units_for(next_cat);
            category.set(next_cat);
            if list.len() >= 2 {
                from_unit.set(list[0].id.into());
                to_unit.set(list[1].id.into());
            }
        })
    };

    let on_input = {
        let raw_input = raw_input.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(el) = e.target_dyn_into::<HtmlInputElement>() {
                raw_input.set(el.value());
            }
        })
    };

    let on_from_change = {
        let from_unit = from_unit.clone();
        Callback::from(move |e: Event| {
            if let Some(el) = e.target_dyn_into::<HtmlSelectElement>() {
                from_unit.set(el.value());
            }
        })
    };

    let on_to_change = {
        let to_unit = to_unit.clone();
        Callback::from(move |e: Event| {
            if let Some(el) = e.target_dyn_into::<HtmlSelectElement>() {
                to_unit.set(el.value());
            }
        })
    };

    let on_swap = {
        let from_unit = from_unit.clone();
        let to_unit = to_unit.clone();
        Callback::from(move |_: MouseEvent| {
            vibrate_tap();
            let prev_from = (*from_unit).clone();
            let prev_to = (*to_unit).clone();
            from_unit.set(prev_to);
            to_unit.set(prev_from);
        })
    };

    html! {
        <section class="tool-shell" aria-label="Unit Converter">
            <div class="cat-strip" role="tablist" aria-label="Measurement categories">
                { for UnitCategory::ALL.iter().map(|&cat| {
                    let active = cat == *category;
                    let cb = on_select_category.clone();
                    html! {
                        <button
                            type="button"
                            role="tab"
                            aria-selected={active.to_string()}
                            class={classes!("seg-btn", active.then_some("is-active"))}
                            onclick={Callback::from(move |_| cb.emit(cat))}
                        >
                            { cat.label() }
                        </button>
                    }
                }) }
            </div>

            <div class="panel-card">
                <div class="field-row">
                    <label class="field-label" for="conv-input">{ "From" }</label>
                    <select
                        class="unit-select"
                        aria-label="Source unit"
                        value={(*from_unit).clone()}
                        onchange={on_from_change}
                    >
                        { for units.iter().map(|u| html! {
                            <option value={u.id} selected={u.id == *from_unit}>
                                { format!("{} ({})", u.name, u.symbol) }
                            </option>
                        }) }
                    </select>
                </div>

                <input
                    id="conv-input"
                    type="text"
                    inputmode="decimal"
                    class="mono-input"
                    value={(*raw_input).clone()}
                    oninput={on_input}
                    placeholder="Enter value"
                />

                <div class="swap-row">
                    <button type="button" class="swap-btn" onclick={on_swap}>
                        { "⇅ Swap Units" }
                    </button>
                </div>

                <div class="field-row">
                    <label class="field-label">{ "To" }</label>
                    <select
                        class="unit-select"
                        aria-label="Target unit"
                        value={(*to_unit).clone()}
                        onchange={on_to_change}
                    >
                        { for units.iter().map(|u| html! {
                            <option value={u.id} selected={u.id == *to_unit}>
                                { format!("{} ({})", u.name, u.symbol) }
                            </option>
                        }) }
                    </select>
                </div>

                <div class="result-banner" aria-live="polite">
                    <span class="result-value">{ converted }</span>
                    <span class="result-unit">
                        { units.iter().find(|u| u.id == *to_unit).map(|u| u.symbol).unwrap_or("") }
                    </span>
                </div>
            </div>

            // All Equivalent Units Reference Table
            if let Some(val) = parsed_value {
                <div class="panel-card">
                    <h2 class="section-heading">{ "All Equivalents" }</h2>
                    <div class="equiv-list">
                        { for units.iter().map(|u| {
                            let res = convert(*category, val, &from_unit, u.id)
                                .map(format_number)
                                .unwrap_or_else(|| "—".into());
                            html! {
                                <div class="equiv-row">
                                    <span class="equiv-name">{ u.name }</span>
                                    <span class="equiv-val">{ format!("{res} {}", u.symbol) }</span>
                                </div>
                            }
                        }) }
                    </div>
                </div>
            }
        </section>
    }
}
