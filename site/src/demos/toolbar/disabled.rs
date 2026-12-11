use dioxus::prelude::*;
use shadcn_dioxus::icons::{Bold, Italic, Save, Underline};
use shadcn_dioxus::{
    Toolbar, ToolbarButton, ToolbarSeparator, ToolbarToggleGroup, ToolbarToggleGroupMode,
    ToolbarToggleItem,
};

#[component]
pub fn ToolbarDisabled() -> Element {
    rsx! {
        Toolbar {
            "aria-label": "Toolbar with disabled controls",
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
                    disabled: true,
                    "aria-label": "Toggle italic (disabled)",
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
                disabled: true,
                Save {}
                "Save"
            }
        }
    }
}
