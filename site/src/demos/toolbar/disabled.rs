use dioxus::prelude::*;
use shadcn_dioxus::icons::{Bold, Italic, Save, Underline};
use shadcn_dioxus::{Toolbar, ToolbarToggleGroupMode};

#[component]
pub fn ToolbarDisabled() -> Element {
    rsx! {
        Toolbar::Root {
            "aria-label": "Toolbar with disabled controls",
            Toolbar::ToggleGroup {
                r#type: ToolbarToggleGroupMode::Multiple,
                default_values: Some(vec!["bold".to_string()]),
                Toolbar::ToggleItem {
                    value: "bold",
                    "aria-label": "Toggle bold",
                    Bold {}
                }
                Toolbar::ToggleItem {
                    value: "italic",
                    disabled: true,
                    "aria-label": "Toggle italic (disabled)",
                    Italic {}
                }
                Toolbar::ToggleItem {
                    value: "underline",
                    "aria-label": "Toggle underline",
                    Underline {}
                }
            }
            Toolbar::Separator {}
            Toolbar::Button {
                disabled: true,
                Save {}
                "Save"
            }
        }
    }
}
