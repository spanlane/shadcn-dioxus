use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonGroup, ButtonVariant, Field, FieldLabel, Input};

#[component]
pub fn InputButtonGroup() -> Element {
    rsx! {
        Field {
            class: "w-full max-w-xs",
            FieldLabel { r#for: "input-button-group", "Search" }
            ButtonGroup {
                class: "w-full",
                Input {
                    id: "input-button-group",
                    placeholder: "Type to search...",
                }
                Button { variant: ButtonVariant::Outline, "Search" }
            }
        }
    }
}
