use dioxus::prelude::*;
use shadcn_dioxus::icons::Italic;
use shadcn_dioxus::Toggle;

#[component]
pub fn ToggleWithText() -> Element {
    rsx! {
        Toggle {
            "aria-label": "Toggle italic",
            Italic {}
            "Italic"
        }
    }
}
