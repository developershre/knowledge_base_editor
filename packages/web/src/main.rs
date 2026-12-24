use dioxus::prelude::*;
use views::Home;

mod db;
mod state;
mod views;

#[derive(Debug, Clone, Routable, PartialEq)]
#[rustfmt::skip]
enum Route {
    #[route("/")]
    Home {},
}

pub const APP_LOGO: Asset = asset!("/assets/logo.png");
const MAIN_CSS: Asset = asset!("/assets/main.css");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let state = state::WebState::init();
    use_context_provider(|| state);

    rsx! {
        document::Link { rel: "icon", href: APP_LOGO }
        document::Title{ "Orynthia" }
        document::Link { rel: "stylesheet", href: ui::TAILWIND_CSS }
        document::Link { rel: "stylesheet", href: MAIN_CSS }
        Router::<Route> {}
    }
}
