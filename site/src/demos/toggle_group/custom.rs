use dioxus::prelude::*;
use shadcn_dioxus::{Field, ToggleGroup, ToggleGroupMode, ToggleSize, ToggleVariant};

#[component]
pub fn ToggleGroupCustom() -> Element {
    let mut font_weight = use_signal(|| "normal".to_string());

    rsx! {
        Field::Root {
            Field::Label { "Font Weight" }
            ToggleGroup::Root {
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
                ToggleGroup::Item {
                    value: "light",
                    "aria-label": "Light",
                    class: "flex size-16 flex-col items-center justify-center rounded-xl",
                    span { class: "text-2xl leading-none font-light", "Aa" }
                    span { class: "text-xs text-muted-foreground", "Light" }
                }
                ToggleGroup::Item {
                    value: "normal",
                    "aria-label": "Normal",
                    class: "flex size-16 flex-col items-center justify-center rounded-xl",
                    span { class: "text-2xl leading-none font-normal", "Aa" }
                    span { class: "text-xs text-muted-foreground", "Normal" }
                }
                ToggleGroup::Item {
                    value: "medium",
                    "aria-label": "Medium",
                    class: "flex size-16 flex-col items-center justify-center rounded-xl",
                    span { class: "text-2xl leading-none font-medium", "Aa" }
                    span { class: "text-xs text-muted-foreground", "Medium" }
                }
                ToggleGroup::Item {
                    value: "bold",
                    "aria-label": "Bold",
                    class: "flex size-16 flex-col items-center justify-center rounded-xl",
                    span { class: "text-2xl leading-none font-bold", "Aa" }
                    span { class: "text-xs text-muted-foreground", "Bold" }
                }
            }
            Field::Description {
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
