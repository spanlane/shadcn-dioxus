use dioxus::prelude::*;

#[component]
pub fn TypographyH3() -> Element {
    rsx! {
        h3 {
            class: "scroll-m-20 text-2xl font-semibold tracking-tight",
            "The Joke Tax"
        }
    }
}
