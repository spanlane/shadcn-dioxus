use dioxus::prelude::*;

#[component]
pub fn TypographyList() -> Element {
    rsx! {
        ul {
            class: "my-6 ms-6 list-disc [&>li]:mt-2",
            li { "1st level of puns: 5 gold coins" }
            li { "2nd level of jokes: 10 gold coins" }
            li { "3rd level of one-liners: 20 gold coins" }
        }
    }
}
