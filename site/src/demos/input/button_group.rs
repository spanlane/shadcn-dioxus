use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonGroup, ButtonVariant, Field, Input};

#[component]
pub fn InputButtonGroup() -> Element {
    rsx! {
        Field::Root {
            Field::Label { r#for: "input-button-group", "Search" }
            ButtonGroup::Root {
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
