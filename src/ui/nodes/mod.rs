use dioxus::prelude::*;

#[allow(non_snake_case, reason = "Returns Dioxus Element")]
pub fn Nodes() -> Element {
    rsx!(
        div { "YOU are in nodes" }
    )
}