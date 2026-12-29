use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = window, js_name = __calcolIsStandalone)]
    fn js_is_standalone() -> bool;

    #[wasm_bindgen(js_namespace = window, js_name = __calcolIsIos)]
    fn js_is_ios() -> bool;

    #[wasm_bindgen(js_namespace = window, js_name = __calcolCanInstall)]
    fn js_can_install() -> bool;

    #[wasm_bindgen(js_namespace = window, js_name = __calcolTriggerInstall)]
    fn js_trigger_install();

    #[wasm_bindgen(js_namespace = window, js_name = __calcolRequestUpdate)]
    fn js_request_update();

    #[wasm_bindgen(js_namespace = window, js_name = __calcolUpdateStatus)]
    fn js_update_status() -> String;

    #[wasm_bindgen(js_namespace = window, js_name = __calcolVibrate)]
    fn js_vibrate(ms: u32);

    #[wasm_bindgen(js_namespace = window, js_name = __calcolRenderLatex)]
    fn js_render_latex(tex: &str, display_mode: bool) -> String;
}

pub fn is_standalone() -> bool {
    js_is_standalone()
}

pub fn is_ios() -> bool {
    js_is_ios()
}

pub fn can_install() -> bool {
    js_can_install()
}

pub fn trigger_install() {
    js_trigger_install();
}

pub fn vibrate_tap() {
    js_vibrate(8);
}

pub fn render_latex_html(tex: &str, display_mode: bool) -> String {
    js_render_latex(tex, display_mode)
}

pub fn is_online() -> bool {
    web_sys::window()
        .map(|w| w.navigator().on_line())
        .unwrap_or(true)
}

pub fn copy_to_clipboard(text: &str) {
    if let Some(window) = web_sys::window() {
        let clipboard = window.navigator().clipboard();
        let _ = clipboard.write_text(text);
    }
}

pub fn request_update() {
    js_request_update();
}

pub fn update_status() -> String {
    js_update_status()
}
