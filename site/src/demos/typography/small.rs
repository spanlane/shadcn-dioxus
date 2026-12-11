use dioxus::prelude::*;

#[component]
pub fn TypographySmall() -> Element {
    rsx! {
        small {
            class: "text-sm leading-none font-medium",
            "Email address"
        }
    }
}
