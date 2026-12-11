use dioxus::prelude::*;

#[component]
pub fn TypographyMuted() -> Element {
    rsx! {
        p {
            class: "text-sm text-muted-foreground",
            "Enter your email address."
        }
    }
}
