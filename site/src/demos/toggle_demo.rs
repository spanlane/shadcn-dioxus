use dioxus::prelude::*;
use shadcn_dioxus::{Toggle, ToggleSize, ToggleVariant};

#[component]
pub fn ToggleDemo() -> Element {
    let mut bold = use_signal(|| false);
    let mut italic = use_signal(|| true);

    rsx! {
        div {
            class: "flex flex-col items-center gap-3",
            div {
                class: "flex flex-wrap items-center gap-2",
                Toggle {
                    variant: ToggleVariant::Default,
                    size: ToggleSize::Default,
                    pressed: Some(bold()),
                    on_pressed_change: move |next| bold.set(next),
                    "aria-label": "Toggle bold",
                    span { class: "font-bold", "B" }
                }
                Toggle {
                    variant: ToggleVariant::Outline,
                    size: ToggleSize::Default,
                    pressed: Some(italic()),
                    on_pressed_change: move |next| italic.set(next),
                    "aria-label": "Toggle italic",
                    span { class: "italic", "I" }
                }
                Toggle {
                    variant: ToggleVariant::Outline,
                    size: ToggleSize::Sm,
                    "aria-label": "Small toggle",
                    "Sm"
                }
                Toggle {
                    variant: ToggleVariant::Outline,
                    size: ToggleSize::Lg,
                    "aria-label": "Large toggle",
                    "Lg"
                }
            }
            p {
                class: "text-xs text-muted-foreground",
                "Bold: {bold()} | Italic: {italic()}"
            }
        }
    }
}
