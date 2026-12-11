use dioxus::prelude::*;

#[component]
pub fn TypographyBlockquote() -> Element {
    rsx! {
        blockquote {
            class: "mt-6 border-s-2 ps-6 italic",
            "\"After all,\" he said, \"everyone enjoys a good joke, so it's only fair that they should pay for the privilege.\""
        }
    }
}
