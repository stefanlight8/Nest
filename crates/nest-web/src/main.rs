use dioxus::prelude::*;

fn main() {
    dioxus::launch(|| {
        rsx! {
            Router::<Route> {}
        }
    });
}

#[derive(Debug, Clone, Routable, PartialEq)]
enum Route {
    #[route("/")]
    Index {},
}

#[component]
fn Index() -> Element {
    rsx! {
        "Hello, world!"
    }
}
