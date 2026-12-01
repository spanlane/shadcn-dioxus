use dioxus::prelude::*;
use shadcn_dioxus::{Kbd, KbdGroup};

#[component]
pub fn KbdDemo() -> Element {
    rsx! {
        div {
            class: "flex flex-col items-center gap-4",
            KbdGroup {
                Kbd { "⌘" }
                Kbd { "⇧" }
                Kbd { "P" }
            }
            div {
                class: "flex items-center gap-2 text-sm text-muted-foreground",
                span { "Press" }
                KbdGroup {
                    Kbd { "Ctrl" }
                    span { "+" }
                    Kbd { "K" }
                }
                span { "to open command menu" }
            }
        }
    }
}
