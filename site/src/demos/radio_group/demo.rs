use dioxus::prelude::*;
use shadcn_dioxus::{Label, RadioGroup, RadioGroupItem};

#[component]
pub fn RadioGroupDemo() -> Element {
    rsx! {
        RadioGroup {
            default_value: "comfortable",
            class: "w-fit",
            div { class: "flex items-center gap-3",
                RadioGroupItem { value: "default", id: "r1" }
                Label { r#for: "r1", "Default" }
            }
            div { class: "flex items-center gap-3",
                RadioGroupItem { value: "comfortable", id: "r2" }
                Label { r#for: "r2", "Comfortable" }
            }
            div { class: "flex items-center gap-3",
                RadioGroupItem { value: "compact", id: "r3" }
                Label { r#for: "r3", "Compact" }
            }
        }
    }
}
