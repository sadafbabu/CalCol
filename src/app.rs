use gloo_events::EventListener;
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;
use yew::prelude::*;

use crate::components::calculator::CalculatorView;
use crate::components::converter::ConverterView;
use crate::components::finance::FinanceView;
use crate::components::programmer::ProgrammerView;
use crate::pwa::{
    can_install, is_ios, is_online, is_standalone, request_update, trigger_install, update_status,
    vibrate_tap,
};
use crate::storage::{load_history, save_history, HistoryEntry};

pub const APP_VERSION: &str = concat!("v", env!("CARGO_PKG_VERSION"));

#[derive(Clone, Copy, PartialEq, Eq)]
enum ActiveMode {
    Calc,
    Units,
    Prog,
    Finance,
}

#[function_component(App)]
pub fn app() -> Html {
    let mode = use_state(|| ActiveMode::Calc);
    let history = use_state(load_history);
    let history_open = use_state(|| false);
    let recall_expr = use_state(|| Option::<String>::None);
    let online = use_state(is_online);
    let standalone = use_state(is_standalone);
    let install_ready = use_state(can_install);
    let install_modal_open = use_state(|| false);
    let update_message = use_state(String::new);
    let updating = use_state(|| false);
    let history_trigger = use_node_ref();
    let history_dialog = use_node_ref();
    let install_dialog = use_node_ref();
    let had_dialog = use_mut_ref(|| false);

    {
        let history_trigger = history_trigger.clone();
        let history_dialog = history_dialog.clone();
        let install_dialog = install_dialog.clone();
        let had_dialog = had_dialog.clone();
        use_effect_with(
            (*history_open, *install_modal_open),
            move |(history, install)| {
                if *history || *install {
                    *had_dialog.borrow_mut() = true;
                    let active = if *install {
                        &install_dialog
                    } else {
                        &history_dialog
                    };
                    if let Some(dialog) = active.cast::<HtmlElement>() {
                        let _ = dialog.focus();
                    }
                } else if *had_dialog.borrow() {
                    *had_dialog.borrow_mut() = false;
                    if let Some(trigger) = history_trigger.cast::<HtmlElement>() {
                        let _ = trigger.focus();
                    }
                }
                || ()
            },
        );
    }
    let on_dialog_key = {
        let history_open = history_open.clone();
        let install_modal_open = install_modal_open.clone();
        Callback::from(move |event: KeyboardEvent| {
            event.stop_propagation();
            if event.key() == "Escape" {
                event.prevent_default();
                history_open.set(false);
                install_modal_open.set(false);
            } else if event.key() == "Tab" {
                let Some(dialog) = event
                    .current_target()
                    .and_then(|target| target.dyn_into::<HtmlElement>().ok())
                else {
                    return;
                };
                let Ok(items) = dialog.query_selector_all(
                    "button:not([disabled]), a[href], input:not([disabled]), [tabindex='0']",
                ) else {
                    return;
                };
                let (Some(first), Some(last)) =
                    (items.item(0), items.item(items.length().saturating_sub(1)))
                else {
                    return;
                };
                let (Ok(first), Ok(last)) = (
                    first.dyn_into::<HtmlElement>(),
                    last.dyn_into::<HtmlElement>(),
                ) else {
                    return;
                };
                let active = web_sys::window()
                    .and_then(|win| win.document())
                    .and_then(|doc| doc.active_element());
                let is_dialog = active
                    .as_ref()
                    .is_some_and(|el| el == dialog.unchecked_ref::<web_sys::Element>());
                let is_first = active
                    .as_ref()
                    .is_some_and(|el| el == first.unchecked_ref::<web_sys::Element>());
                let is_last = active
                    .as_ref()
                    .is_some_and(|el| el == last.unchecked_ref::<web_sys::Element>());
                if (event.shift_key() && (is_first || is_dialog))
                    || (!event.shift_key() && (is_last || is_dialog))
                {
                    event.prevent_default();
                    let _ = if event.shift_key() {
                        last.focus()
                    } else {
                        first.focus()
                    };
                }
            }
        })
    };

    {
        let online = online.clone();
        let install_ready = install_ready.clone();
        let standalone = standalone.clone();
        let updating = updating.clone();
        let update_message = update_message.clone();
        use_effect_with((), move |_| {
            let window = web_sys::window().expect("window available");
            let on_online = {
                let online = online.clone();
                EventListener::new(&window, "online", move |_| online.set(true))
            };
            let on_offline = {
                let online = online.clone();
                EventListener::new(&window, "offline", move |_| online.set(false))
            };
            let on_install_ready = {
                let install_ready = install_ready.clone();
                EventListener::new(&window, "calcol:install-ready", move |_| {
                    install_ready.set(true);
                })
            };
            let on_installed = {
                let install_ready = install_ready.clone();
                let standalone = standalone.clone();
                EventListener::new(&window, "calcol:installed", move |_| {
                    install_ready.set(false);
                    standalone.set(true);
                })
            };
            let on_update = EventListener::new(&window, "calcol:update-status", move |_| {
                let status = update_status();
                updating.set(status == "Checking for updates…" || status == "Applying update…");
                update_message.set(status);
            });
            move || {
                drop(on_update);
                drop(on_online);
                drop(on_offline);
                drop(on_install_ready);
                drop(on_installed);
            }
        });
    }

    let on_record = {
        let history = history.clone();
        Callback::from(move |entry: HistoryEntry| {
            let mut next = (*history).clone();
            next.insert(0, entry);
            if next.len() > 60 {
                next.truncate(60);
            }
            save_history(&next);
            history.set(next);
        })
    };

    let on_clear_history = {
        let history = history.clone();
        Callback::from(move |_: MouseEvent| {
            vibrate_tap();
            save_history(&[]);
            history.set(Vec::new());
        })
    };

    let on_select_history = {
        let recall_expr = recall_expr.clone();
        let mode = mode.clone();
        let history_open = history_open.clone();
        Callback::from(move |val: String| {
            vibrate_tap();
            recall_expr.set(Some(val));
            mode.set(ActiveMode::Calc);
            history_open.set(false);
        })
    };

    let on_recall_consumed = {
        let recall_expr = recall_expr.clone();
        Callback::from(move |_: ()| recall_expr.set(None))
    };

    let on_install_click = {
        let install_ready = install_ready.clone();
        let install_modal_open = install_modal_open.clone();
        Callback::from(move |_: MouseEvent| {
            vibrate_tap();
            if *install_ready {
                trigger_install();
            } else {
                install_modal_open.set(true);
            }
        })
    };

    let switch_mode = |target: ActiveMode| {
        let mode = mode.clone();
        Callback::from(move |_: MouseEvent| {
            vibrate_tap();
            mode.set(target);
        })
    };

    let render_history_items = |entries: &[HistoryEntry]| -> Html {
        if entries.is_empty() {
            return html! {
                <div class="empty-history">
                    <p>{ "No saved calculations yet." }</p>
                    <p class="empty-history-sub">{ "Completed calculations appear here and persist offline." }</p>
                </div>
            };
        }
        html! {
            <div class="history-list">
                { for entries.iter().map(|item| {
                    let expr_copy = item.expression.clone();
                    let res_copy = item.result.clone();
                    let cb = on_select_history.clone();
                    html! {
                        <button
                            type="button"
                            class="history-row"
                            onclick={Callback::from(move |_| cb.emit(res_copy.clone()))}
                            title="Tap to load result"
                        >
                            <div class="history-expr-row">
                                <span class="history-expr">{ expr_copy }</span>
                                <span class="history-mode">{ &item.mode }</span>
                            </div>
                            <div class="history-res">{ format!("= {}", item.result) }</div>
                        </button>
                    }
                }) }
            </div>
        }
    };

    let ios_device = is_ios();

    html! {
        <div class="app-root">
            <header class="top-bar" aria-label="App controls">
                <div class="top-bar-inner">
                    <p class="update-status" role="status" aria-live="polite">{ &*update_message }</p>
                    <div class="top-actions">
                        <button
                            type="button"
                            class="icon-action-btn"
                            ref={history_trigger}
                            aria-label="Open calculation history"
                            aria-haspopup="dialog"
                            title="History"
                            onclick={
                                let history_open = history_open.clone();
                                Callback::from(move |_| {
                                    vibrate_tap();
                                    history_open.set(true);
                                })
                            }
                        >
                            <svg width="19" height="19" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                <path d="M3 12a9 9 0 1 0 2.7-6.4L3 8.3"/>
                                <path d="M3 3v5.3h5.3M12 7v5l3.5 2"/>
                            </svg>
                            <span>{ "History" }</span>
                        </button>
                        <button
                            type="button"
                            class={classes!("icon-action-btn", "update-button", (*updating).then_some("is-updating"))}
                            aria-label="Check for app updates and reload"
                            title="Check for updates and reload"
                            disabled={*updating}
                            aria-busy={(*updating).to_string()}
                            onclick={Callback::from(move |_| { vibrate_tap(); request_update(); })}
                        >
                            <svg width="19" height="19" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                <path d="M20 11a8.1 8.1 0 0 0-13.8-5.7L3 8.5"/>
                                <path d="M3 3.5v5h5M4 13a8.1 8.1 0 0 0 13.8 5.7l3.2-3.2M21 20.5v-5h-5"/>
                            </svg>
                        </button>
                    </div>
                </div>
            </header>

            if !*online {
                <div class="offline-banner" role="status">
                    { "Offline · Running locally in WebAssembly" }
                </div>
            }

            <main class="workspace">
                <div class="primary-column">
                    { match *mode {
                        ActiveMode::Calc => html! {
                            <CalculatorView
                                on_record={on_record}
                                recall_expression={(*recall_expr).clone()}
                                on_recall_consumed={on_recall_consumed}
                            />
                        },
                        ActiveMode::Units => html! { <ConverterView /> },
                        ActiveMode::Prog => html! { <ProgrammerView /> },
                        ActiveMode::Finance => html! { <FinanceView /> },
                    } }
                </div>

            </main>

            <nav class="bottom-tab-bar" aria-label="Primary navigation">
                <button
                    type="button"
                    class={classes!("tab-item", (*mode == ActiveMode::Calc).then_some("is-active"))}
                    aria-pressed={(*mode == ActiveMode::Calc).to_string()}
                    onclick={switch_mode(ActiveMode::Calc)}
                >
                    <svg width="19" height="19" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <rect x="4" y="2" width="16" height="20" rx="3"/>
                        <line x1="8" y1="6" x2="16" y2="6"/>
                        <line x1="8" y1="11" x2="8.01" y2="11"/>
                        <line x1="12" y1="11" x2="12.01" y2="11"/>
                        <line x1="16" y1="11" x2="16.01" y2="11"/>
                        <line x1="8" y1="15" x2="8.01" y2="15"/>
                        <line x1="12" y1="15" x2="12.01" y2="15"/>
                        <line x1="16" y1="15" x2="16.01" y2="15"/>
                    </svg>
                    <span>{ "Calc" }</span>
                </button>

                <button
                    type="button"
                    class={classes!("tab-item", (*mode == ActiveMode::Units).then_some("is-active"))}
                    aria-pressed={(*mode == ActiveMode::Units).to_string()}
                    onclick={switch_mode(ActiveMode::Units)}
                >
                    <svg width="19" height="19" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <path d="M21 6H3"/>
                        <path d="M10 12H3"/>
                        <path d="M10 18H3"/>
                        <path d="m16 14 3-3 3 3"/>
                        <path d="M19 11v9"/>
                    </svg>
                    <span>{ "Units" }</span>
                </button>

                <button
                    type="button"
                    class={classes!("tab-item", (*mode == ActiveMode::Prog).then_some("is-active"))}
                    aria-pressed={(*mode == ActiveMode::Prog).to_string()}
                    onclick={switch_mode(ActiveMode::Prog)}
                >
                    <svg width="19" height="19" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <polyline points="16 18 22 12 16 6"/>
                        <polyline points="8 6 2 12 8 18"/>
                    </svg>
                    <span>{ "Prog" }</span>
                </button>

                <button
                    type="button"
                    class={classes!("tab-item", (*mode == ActiveMode::Finance).then_some("is-active"))}
                    aria-pressed={(*mode == ActiveMode::Finance).to_string()}
                    onclick={switch_mode(ActiveMode::Finance)}
                >
                    <svg width="19" height="19" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <line x1="12" y1="2" x2="12" y2="22"/>
                        <path d="M17 5H9.5a3.5 3.5 0 0 0 0 7h5a3.5 3.5 0 0 1 0 7H6"/>
                    </svg>
                    <span>{ "Finance" }</span>
                </button>
            </nav>

            if *history_open {
                <div
                    class="sheet-backdrop"
                    onclick={
                        let history_open = history_open.clone();
                        Callback::from(move |_| history_open.set(false))
                    }
                >
                    <div
                        class="bottom-sheet"
                        role="dialog"
                        aria-modal="true"
                        aria-label="Calculation History"
                        ref={history_dialog}
                        tabindex="-1"
                        onkeydown={on_dialog_key.clone()}
                        onclick={Callback::from(|e: MouseEvent| e.stop_propagation())}
                    >
                        <div class="sheet-handle" aria-hidden="true"></div>
                        <div class="sheet-head">
                            <h2 class="sheet-title">{ "History" }</h2>
                            <div class="sheet-head-actions">
                                if !history.is_empty() {
                                    <button type="button" class="text-action-btn" onclick={on_clear_history}>
                                        { "Clear All" }
                                    </button>
                                }
                                <button
                                    type="button"
                                    class="text-action-btn"
                                    onclick={
                                        let history_open = history_open.clone();
                                        Callback::from(move |_| history_open.set(false))
                                    }
                                >
                                    { "Done" }
                                </button>
                            </div>
                        </div>
                        <div class="sheet-body">
                            { render_history_items(&history) }
                        </div>
                        <footer class="history-footer">
                            <span class="history-version">{ format!("CalCol {APP_VERSION}") }</span>
                            if !*standalone {
                                <button type="button" class="text-action-btn" onclick={
                                    let history_open = history_open.clone();
                                    let on_install_click = on_install_click.clone();
                                    Callback::from(move |event: MouseEvent| {
                                        history_open.set(false);
                                        on_install_click.emit(event);
                                    })
                                }>{ "Install app" }</button>
                            }
                        </footer>
                    </div>
                </div>
            }

            if *install_modal_open {
                <div
                    class="sheet-backdrop"
                    onclick={
                        let install_modal_open = install_modal_open.clone();
                        Callback::from(move |_| install_modal_open.set(false))
                    }
                >
                    <div
                        class="bottom-sheet"
                        role="dialog"
                        aria-modal="true"
                        aria-label="Install CalCol on your device"
                        ref={install_dialog}
                        tabindex="-1"
                        onkeydown={on_dialog_key}
                        onclick={Callback::from(|e: MouseEvent| e.stop_propagation())}
                    >
                        <div class="sheet-handle" aria-hidden="true"></div>
                        <div class="sheet-head">
                            <h2 class="sheet-title">{ "Install CalCol App" }</h2>
                            <button
                                type="button"
                                class="text-action-btn"
                                onclick={
                                    let install_modal_open = install_modal_open.clone();
                                    Callback::from(move |_| install_modal_open.set(false))
                                }
                            >
                                { "Close" }
                            </button>
                        </div>
                        <div class="sheet-body install-guide">
                            <p class="guide-lead">
                                { "Install CalCol directly from your browser for full-screen, offline WebAssembly speed on your home screen." }
                            </p>
                            if ios_device {
                                <ol class="guide-steps">
                                    <li>{ "Tap the Share button at the bottom of Safari." }</li>
                                    <li>{ "Scroll down and tap \"Add to Home Screen\"." }</li>
                                    <li>{ "Tap \"Add\" in the top-right corner to install CalCol." }</li>
                                </ol>
                            } else {
                                <ol class="guide-steps">
                                    <li>{ "Open your browser menu (⋮ in Chrome / Edge / Brave)." }</li>
                                    <li>{ "Tap \"Install app\" or \"Add to Home screen\"." }</li>
                                    <li>{ "Confirm to launch CalCol as a standalone offline app." }</li>
                                </ol>
                            }
                            <div class="guide-foot">{ format!("CalCol {APP_VERSION} · Ready for offline use after app assets finish caching") }</div>
                        </div>
                    </div>
                </div>
            }
        </div>
    }
}
