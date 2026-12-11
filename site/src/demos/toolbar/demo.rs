use dioxus::prelude::*;
use shadcn_dioxus::icons::{Bold, Italic, Save, Underline};
use shadcn_dioxus::{
    Toolbar, ToolbarButton, ToolbarLink, ToolbarSeparator, ToolbarToggleGroup,
    ToolbarToggleGroupMode, ToolbarToggleItem,
};

#[component]
pub fn ToolbarDemo() -> Element {
    let mut formats = use_signal(|| vec!["bold".to_string()]);
    let mut alignment = use_signal(|| "left".to_string());
    let mut last_action = use_signal(|| "None".to_string());

    let active_formats = {
        let current = formats();
        if current.is_empty() {
            "none".to_string()
        } else {
            current.join(", ")
        }
    };
    let active_alignment = alignment();
    let action_text = last_action();

    rsx! {
        div {
            class: "flex flex-col items-center gap-3",
            Toolbar {
                "aria-label": "Text formatting",
                ToolbarToggleGroup {
                    r#type: ToolbarToggleGroupMode::Multiple,
                    values: Some(formats()),
                    on_values_change: move |next: Vec<String>| formats.set(next),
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
                ToolbarToggleGroup {
                    r#type: ToolbarToggleGroupMode::Single,
                    value: alignment(),
                    on_value_change: move |next: String| {
                        if !next.is_empty() {
                            alignment.set(next);
                        }
                    },
                    ToolbarToggleItem { value: "left", "aria-label": "Align left", "Left" }
                    ToolbarToggleItem { value: "center", "aria-label": "Align center", "Center" }
                    ToolbarToggleItem { value: "right", "aria-label": "Align right", "Right" }
                }
                ToolbarSeparator {}
                ToolbarButton {
                    on_click: move |_| last_action.set("Saved".to_string()),
                    Save {}
                    "Save"
                }
                ToolbarLink {
                    href: "#api-reference",
                    "API"
                }
            }
            p {
                class: "text-xs text-muted-foreground",
                "Formats: {active_formats} · Align: {active_alignment} · Action: {action_text}"
            }
        }
    }
}
