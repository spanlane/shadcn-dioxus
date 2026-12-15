use dioxus::prelude::*;
use shadcn_dioxus::icons::{Bold, Italic, Underline};
use shadcn_dioxus::{Toolbar, ToolbarToggleGroupMode, cn};

#[component]
pub fn ToolbarFormatting() -> Element {
    let mut formats = use_signal(|| vec!["bold".to_string()]);
    let mut alignment = use_signal(|| "start".to_string());

    let current = formats();
    let is_bold = current.iter().any(|v| v == "bold");
    let is_italic = current.iter().any(|v| v == "italic");
    let is_underline = current.iter().any(|v| v == "underline");
    let align_class = match alignment().as_str() {
        "center" => "text-center",
        "end" => "text-end",
        _ => "text-start",
    };

    let preview_class = cn([
        "w-full max-w-sm rounded-md border bg-muted/40 px-4 py-3 text-sm transition-colors",
        align_class,
        if is_bold { "font-bold" } else { "font-normal" },
        if is_italic { "italic" } else { "" },
        if is_underline {
            "underline underline-offset-4"
        } else {
            ""
        },
    ]);

    rsx! {
        div {
            class: "flex w-full max-w-sm flex-col items-center gap-3",
            Toolbar::Root {
                "aria-label": "Editor formatting",
                Toolbar::ToggleGroup {
                    r#type: ToolbarToggleGroupMode::Multiple,
                    values: Some(formats()),
                    on_values_change: move |next: Vec<String>| formats.set(next),
                    Toolbar::ToggleItem {
                        value: "bold",
                        "aria-label": "Bold",
                        Bold {}
                    }
                    Toolbar::ToggleItem {
                        value: "italic",
                        "aria-label": "Italic",
                        Italic {}
                    }
                    Toolbar::ToggleItem {
                        value: "underline",
                        "aria-label": "Underline",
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
                    Toolbar::ToggleItem { value: "start", "aria-label": "Align start", "Start" }
                    Toolbar::ToggleItem { value: "center", "aria-label": "Align center", "Center" }
                    Toolbar::ToggleItem { value: "end", "aria-label": "Align end", "End" }
                }
                Toolbar::Separator {}
                Toolbar::Button {
                    on_click: move |_| {
                        formats.set(Vec::new());
                        alignment.set("start".to_string());
                    },
                    "Reset"
                }
            }
            p {
                class: "{preview_class}",
                "The quick brown fox jumps over the lazy dog."
            }
        }
    }
}
