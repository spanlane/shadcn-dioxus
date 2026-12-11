use dioxus::prelude::*;
use shadcn_dioxus::Button;

#[component]
pub fn ButtonDefault() -> Element {
    rsx! {
        Button { "Button" }
    }
}
