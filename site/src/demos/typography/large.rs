use dioxus::prelude::*;

#[component]
pub fn TypographyLarge() -> Element {
    rsx! {
        div {
            class: "text-lg font-semibold",
            "Are you absolutely sure?"
        }
    }
}
