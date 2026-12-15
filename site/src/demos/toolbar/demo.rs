use dioxus::prelude::*;
use shadcn_dioxus::icons::{Bold, Italic, Save, Underline};
use shadcn_dioxus::{Toolbar, ToolbarToggleGroupMode};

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
            Toolbar::Root {
                "aria-label": "Text formatting",
                Toolbar::ToggleGroup {
                    r#type: ToolbarToggleGroupMode::Multiple,
                    values: Some(formats()),
                    on_values_change: move |next: Vec<String>| formats.set(next),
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
                Toolbar::ToggleGroup {
                    r#type: ToolbarToggleGroupMode::Single,
                    value: alignment(),
                    on_value_change: move |next: String| {
                        if !next.is_empty() {
                            alignment.set(next);
                        }
                    },
                    Toolbar::ToggleItem { value: "left", "aria-label": "Align left", "Left" }
                    Toolbar::ToggleItem { value: "center", "aria-label": "Align center", "Center" }
                    Toolbar::ToggleItem { value: "right", "aria-label": "Align right", "Right" }
                }
                Toolbar::Separator {}
                Toolbar::Button {
                    on_click: move |_| last_action.set("Saved".to_string()),
                    Save {}
                    "Save"
                }
                Toolbar::Link {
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
