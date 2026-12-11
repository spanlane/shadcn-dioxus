use dioxus::prelude::*;

#[component]
pub fn TypographyH2() -> Element {
    rsx! {
        h2 {
            class: "scroll-m-20 border-b pb-2 text-3xl font-semibold tracking-tight first:mt-0",
            "The People of the Kingdom"
        }
    }
}
