use dioxus::prelude::*;
use shadcn_dioxus::icons::{Bold, Italic, Save, Underline};
use shadcn_dioxus::{Toolbar, ToolbarOrientation, ToolbarToggleGroupMode};

#[component]
pub fn ToolbarVertical() -> Element {
    rsx! {
        Toolbar::Root {
            orientation: ToolbarOrientation::Vertical,
            "aria-label": "Vertical formatting tools",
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
                    "aria-label": "Toggle italic",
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
                "aria-label": "Save document",
                Save {}
            }
        }
    }
}
