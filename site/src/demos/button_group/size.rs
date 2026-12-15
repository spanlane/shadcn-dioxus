use dioxus::prelude::*;
use dioxus_icons::lucide::Plus;
use shadcn_dioxus::{Button, ButtonGroup, ButtonSize, ButtonVariant};

#[component]
pub fn ButtonGroupSize() -> Element {
    rsx! {
        div {
            class: "flex flex-col items-start gap-8",
            ButtonGroup::Root {
                Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm, "Small" }
                Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm, "Button" }
                Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm, "Group" }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::IconSm,
                    "aria-label": "Add small",
                    Plus { "aria-hidden": "true" }
                }
            }
            ButtonGroup::Root {
                Button { variant: ButtonVariant::Outline, "Default" }
                Button { variant: ButtonVariant::Outline, "Button" }
                Button { variant: ButtonVariant::Outline, "Group" }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Icon,
                    "aria-label": "Add default",
                    Plus { "aria-hidden": "true" }
                }
            }
            ButtonGroup::Root {
                Button { variant: ButtonVariant::Outline, size: ButtonSize::Lg, "Large" }
                Button { variant: ButtonVariant::Outline, size: ButtonSize::Lg, "Button" }
                Button { variant: ButtonVariant::Outline, size: ButtonSize::Lg, "Group" }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::IconLg,
                    "aria-label": "Add large",
                    Plus { "aria-hidden": "true" }
                }
            }
        }
    }
}
