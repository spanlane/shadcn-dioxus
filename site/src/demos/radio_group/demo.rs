use dioxus::prelude::*;
use shadcn_dioxus::{Label, RadioGroup};

#[component]
pub fn RadioGroupDemo() -> Element {
    rsx! {
        RadioGroup::Root {
            default_value: "comfortable",
            class: "w-fit",
            div { class: "flex items-center gap-3",
                RadioGroup::Item { value: "default", id: "r1" }
                Label { r#for: "r1", "Default" }
            }
            div { class: "flex items-center gap-3",
                RadioGroup::Item { value: "comfortable", id: "r2" }
                Label { r#for: "r2", "Comfortable" }
            }
            div { class: "flex items-center gap-3",
                RadioGroup::Item { value: "compact", id: "r3" }
                Label { r#for: "r3", "Compact" }
            }
        }
    }
}
