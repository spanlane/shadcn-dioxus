use dioxus::prelude::*;
use shadcn_dioxus::{Checkbox, Label};

#[component]
pub fn LabelDemo() -> Element {
    rsx! {
        div { class: "flex items-center gap-2",
            Checkbox { id: "terms" }
            Label { r#for: "terms", "Accept terms and conditions" }
        }
    }
}
