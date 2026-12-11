use dioxus::prelude::*;

#[component]
pub fn TypographyH1() -> Element {
    rsx! {
        h1 {
            class: "scroll-m-20 text-center text-4xl font-extrabold tracking-tight text-balance",
            "Taxing Laughter: The Joke Tax Chronicles"
        }
    }
}
