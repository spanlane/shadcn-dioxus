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
                Kbd { "⌥" }
                Kbd { "⌃" }
            }
            KbdGroup {
                Kbd { "Ctrl" }
                span { "+" }
                Kbd { "B" }
            }
        }
    }
}
