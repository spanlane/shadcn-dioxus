use dioxus::prelude::*;
use shadcn_dioxus::{
    Field, FieldDescription, FieldLabel, ToggleGroup, ToggleGroupItem, ToggleGroupMode,
    ToggleSize, ToggleVariant,
};

#[component]
pub fn ToggleGroupCustom() -> Element {
    let mut font_weight = use_signal(|| "normal".to_string());

    rsx! {
        Field {
            FieldLabel { "Font Weight" }
            ToggleGroup {
                r#type: ToggleGroupMode::Single,
                value: font_weight(),
                on_value_change: move |next: String| {
                    if !next.is_empty() {
                        font_weight.set(next);
                    }
                },
                variant: Some(ToggleVariant::Outline),
                spacing: 2,
                size: Some(ToggleSize::Lg),
                ToggleGroupItem {
                    value: "light",
                    "aria-label": "Light",
                    class: "flex size-16 flex-col items-center justify-center rounded-xl",
                    span { class: "text-2xl leading-none font-light", "Aa" }
                    span { class: "text-xs text-muted-foreground", "Light" }
                }
                ToggleGroupItem {
                    value: "normal",
                    "aria-label": "Normal",
                    class: "flex size-16 flex-col items-center justify-center rounded-xl",
                    span { class: "text-2xl leading-none font-normal", "Aa" }
                    span { class: "text-xs text-muted-foreground", "Normal" }
                }
                ToggleGroupItem {
                    value: "medium",
                    "aria-label": "Medium",
                    class: "flex size-16 flex-col items-center justify-center rounded-xl",
                    span { class: "text-2xl leading-none font-medium", "Aa" }
                    span { class: "text-xs text-muted-foreground", "Medium" }
                }
                ToggleGroupItem {
                    value: "bold",
                    "aria-label": "Bold",
                    class: "flex size-16 flex-col items-center justify-center rounded-xl",
                    span { class: "text-2xl leading-none font-bold", "Aa" }
                    span { class: "text-xs text-muted-foreground", "Bold" }
                }
            }
            FieldDescription {
                "Use "
                code {
                    class: "rounded-md bg-muted px-1 py-0.5 font-mono",
                    "font-{font_weight}"
                }
                " to set the font weight."
            }
        }
    }
}
