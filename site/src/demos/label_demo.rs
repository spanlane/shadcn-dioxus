use dioxus::prelude::*;
use shadcn_dioxus::{Input, Label};

#[component]
pub fn LabelDemo() -> Element {
    rsx! {
        div {
            class: "grid w-full max-w-sm gap-2",
            Label {
                r#for: "label-demo-username",
                required: Some(true),
                "Username"
            }
            Input {
                id: "label-demo-username",
                placeholder: "@dioxus",
            }
        }
    }
}
