use dioxus::prelude::*;

#[component]
pub fn TypographyLead() -> Element {
    rsx! {
        p {
            class: "text-xl text-muted-foreground",
            "A modal dialog that interrupts the user with important content and expects a response."
        }
    }
}
