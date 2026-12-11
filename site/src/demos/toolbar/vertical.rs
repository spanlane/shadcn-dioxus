use dioxus::prelude::*;
use shadcn_dioxus::icons::{Bold, Italic, Save, Underline};
use shadcn_dioxus::{
    Toolbar, ToolbarButton, ToolbarOrientation, ToolbarSeparator, ToolbarToggleGroup,
    ToolbarToggleGroupMode, ToolbarToggleItem,
};

#[component]
pub fn ToolbarVertical() -> Element {
    rsx! {
        Toolbar {
            orientation: ToolbarOrientation::Vertical,
            "aria-label": "Vertical formatting tools",
            ToolbarToggleGroup {
                r#type: ToolbarToggleGroupMode::Multiple,
                default_values: Some(vec!["bold".to_string()]),
                ToolbarToggleItem {
                    value: "bold",
                    "aria-label": "Toggle bold",
                    Bold {}
                }
                ToolbarToggleItem {
                    value: "italic",
                    "aria-label": "Toggle italic",
                    Italic {}
                }
                ToolbarToggleItem {
                    value: "underline",
                    "aria-label": "Toggle underline",
                    Underline {}
                }
            }
            ToolbarSeparator {}
            ToolbarButton {
                "aria-label": "Save document",
                Save {}
            }
        }
    }
}
