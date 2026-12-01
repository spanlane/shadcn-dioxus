use dioxus::prelude::*;
use shadcn_dioxus::icons::CircleCheck;
use shadcn_dioxus::{Badge, BadgeVariant};

#[component]
pub fn BadgeDemo() -> Element {
    rsx! {
        div {
            class: "flex flex-col gap-3",
            div {
                class: "flex flex-wrap items-center gap-2",
                Badge {
                    variant: BadgeVariant::Default,
                    "Default"
                }
                Badge {
                    variant: BadgeVariant::Secondary,
                    "Secondary"
                }
                Badge {
                    variant: BadgeVariant::Destructive,
                    "Destructive"
                }
                Badge {
                    variant: BadgeVariant::Outline,
                    "Outline"
                }
                Badge {
                    variant: BadgeVariant::Ghost,
                    "Ghost"
                }
                Badge {
                    variant: BadgeVariant::Link,
                    "Link"
                }
            }
            div {
                class: "flex flex-wrap items-center gap-2",
                Badge {
                    variant: BadgeVariant::Secondary,
                    icon_start: true,
                    CircleCheck { class: "size-3" }
                    "Verified"
                }
            }
        }
    }
}
