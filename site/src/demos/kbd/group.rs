use dioxus::prelude::*;
use shadcn_dioxus::{Kbd, KbdGroup};

#[component]
pub fn KbdGroupExample() -> Element {
    rsx! {
        div {
            class: "flex flex-col items-center gap-4",
            p {
                class: "text-sm text-muted-foreground",
                "Use "
                KbdGroup {
                    Kbd { "Ctrl + B" }
                    Kbd { "Ctrl + K" }
                }
                " to open the command palette"
            }
        }
    }
}
