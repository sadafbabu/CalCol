use gloo_events::EventListener;
use yew::prelude::*;

use crate::components::calculator::CalculatorView;
use crate::components::converter::ConverterView;
use crate::components::finance::FinanceView;
use crate::components::programmer::ProgrammerView;
use crate::pwa::{can_install, is_ios, is_online, is_standalone, trigger_install, vibrate_tap};
use crate::storage::{load_history, save_history, HistoryEntry};

pub const APP_VERSION: &str = "v0.1.0-alpha.1";

#[derive(Clone, Copy, PartialEq, Eq)]
enum ActiveMode {
    Calc,
    Units,
    Prog,
    Finance,
}

impl ActiveMode {
    fn label(self) -> &'static str {
        match self {
            ActiveMode::Calc => "Calc",
            ActiveMode::Units => "Units",
            ActiveMode::Prog => "Prog",
            ActiveMode::Finance => "Finance",
        }
    }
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

    // Listen to browser online/offline & PWA install lifecycle events
    {
        let online = online.clone();
        let install_ready = install_ready.clone();
        let standalone = standalone.clone();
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
            move || {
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
                            title="Tap to use result"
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
            // Top Bar (3-Zone Contract: Brand — Desktop Mode Nav — Primary Install Action)
            <header class="top-bar">
                <div class="brand-cluster">
                    <span class="brand-mark" aria-hidden="true">
                        <svg width="20" height="20" viewBox="0 0 24 24" fill="none">
                            <rect x="2" y="2" width="20" height="20" rx="5" stroke="#FF9F0A" stroke-width="2" />
                            <path d="M7.5 9.5H11.5M9.5 7.5V11.5" stroke="#F5F5F7" stroke-width="1.8" stroke-linecap="round"/>
                            <path d="M13.5 15.5H17.5M13.5 13H17.5" stroke="#FF9F0A" stroke-width="1.8" stroke-linecap="round"/>
                        </svg>
                    </span>
                    <div class="brand-text">
                        <span class="brand-name">{ "CalCol" }</span>
                        <span class="brand-meta">{ format!("Rust WASM · {APP_VERSION}") }</span>
                    </div>
                </div>

                <nav class="desktop-nav" aria-label="Calculator modes">
                    { for [ActiveMode::Calc, ActiveMode::Units, ActiveMode::Prog, ActiveMode::Finance].iter().map(|&m| {
                        let active = *mode == m;
                        html! {
                            <button
                                type="button"
                                class={classes!("nav-link", active.then_some("is-active"))}
                                onclick={switch_mode(m)}
                            >
                                { m.label() }
                            </button>
                        }
                    }) }
                </nav>

                <div class="top-actions">
                    <button
                        type="button"
                        class="icon-action-btn mobile-only"
                        aria-label="Open calculation history"
                        onclick={
                            let history_open = history_open.clone();
                            Callback::from(move |_| {
                                vibrate_tap();
                                history_open.set(true);
                            })
                        }
                    >
                        <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                            <circle cx="12" cy="12" r="9"/>
                            <polyline points="12 7 12 12 15.5 14"/>
                        </svg>
                    </button>

                    if !*standalone {
                        <button
                            type="button"
                            class="install-cta"
                            onclick={on_install_click}
                        >
                            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                <path d="M12 3v12"/>
                                <path d="m7 10 5 5 5-5"/>
                                <path d="M5 20h14"/>
                            </svg>
                            <span>{ "Install" }</span>
                        </button>
                    }
                </div>
            </header>

            if !*online {
                <div class="offline-banner" role="status">
                    { "Offline mode active — CalCol WebAssembly runs locally on your device." }
                </div>
            }

            // Main Responsive Workspace (Mobile Single-Column / Desktop 2-Column)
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

                // Desktop Persistent Side Panel (History + Alpha Info)
                <aside class="desktop-sidebar" aria-label="History and Quick Reference">
                    <div class="sidebar-card">
                        <div class="sidebar-head">
                            <h2 class="section-heading">{ "History" }</h2>
                            if !history.is_empty() {
                                <button type="button" class="text-action-btn" onclick={on_clear_history.clone()}>
                                    { "Clear" }
                                </button>
                            }
                        </div>
                        { render_history_items(&history) }
                    </div>

                    <div class="sidebar-card sidebar-footer">
                        <div class="sidebar-meta-line">{ format!("CalCol {APP_VERSION} · Alpha Release") }</div>
                        <div class="sidebar-meta-sub">{ "Pure Rust frontend compiled to WebAssembly · Offline PWA" }</div>
                    </div>
                </aside>
            </main>

            // Mobile Fixed Bottom Tab Bar (Thumb-Zone Navigation)
            <nav class="bottom-tab-bar" aria-label="Primary navigation">
                <button
                    type="button"
                    class={classes!("tab-item", (*mode == ActiveMode::Calc).then_some("is-active"))}
                    onclick={switch_mode(ActiveMode::Calc)}
                >
                    <svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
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
                    onclick={switch_mode(ActiveMode::Units)}
                >
                    <svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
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
                    onclick={switch_mode(ActiveMode::Prog)}
                >
                    <svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <polyline points="16 18 22 12 16 6"/>
                        <polyline points="8 6 2 12 8 18"/>
                    </svg>
                    <span>{ "Prog" }</span>
                </button>

                <button
                    type="button"
                    class={classes!("tab-item", (*mode == ActiveMode::Finance).then_some("is-active"))}
                    onclick={switch_mode(ActiveMode::Finance)}
                >
                    <svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <line x1="12" y1="2" x2="12" y2="22"/>
                        <path d="M17 5H9.5a3.5 3.5 0 0 0 0 7h5a3.5 3.5 0 0 1 0 7H6"/>
                    </svg>
                    <span>{ "Finance" }</span>
                </button>
            </nav>

            // Mobile History Bottom Sheet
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
                    </div>
                </div>
            }

            // Mobile Install Guide Modal (iOS Safari + Manual Fallback)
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
                            <div class="guide-foot">{ format!("CalCol {APP_VERSION} · Works 100% offline once installed") }</div>
                        </div>
                    </div>
                </div>
            }
        </div>
    }
}
