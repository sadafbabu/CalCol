mod app;
mod components;
mod engine;
mod pwa;
mod storage;

use app::App;

fn main() {
    yew::Renderer::<App>::new().render();
}
