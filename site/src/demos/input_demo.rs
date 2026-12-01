use dioxus::prelude::*;
use shadcn_dioxus::{Input, Label};

#[component]
pub fn InputDemo() -> Element {
    rsx! {
        div {
            class: "grid w-full max-w-sm gap-4",
            div {
                class: "grid gap-1.5",
                Label {
                    r#for: "demo-email",
                    "Email"
                }
                Input {
                    id: "demo-email",
                    r#type: "email",
                    placeholder: "name@example.com",
                }
            }
            div {
                class: "grid gap-1.5",
                Label {
                    r#for: "demo-disabled-input",
                    "Disabled"
                }
                Input {
                    id: "demo-disabled-input",
                    r#type: "text",
                    placeholder: "Read-only field",
                    disabled: true,
                }
            }
        }
    }
}
