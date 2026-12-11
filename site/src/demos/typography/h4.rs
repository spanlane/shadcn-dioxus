use dioxus::prelude::*;

#[component]
pub fn TypographyH4() -> Element {
    rsx! {
        h4 {
            class: "scroll-m-20 text-xl font-semibold tracking-tight",
            "People stopped telling jokes"
        }
    }
}
