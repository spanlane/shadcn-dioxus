use dioxus::prelude::*;
use shadcn_dioxus::{Badge, BadgeVariant, Spinner};

#[component]
pub fn SpinnerBadge() -> Element {
    rsx! {
        div {
            class: "flex items-center gap-4 [--radius:1.2rem]",
            Badge {
                icon_start: true,
                Spinner { "data-icon": "inline-start" }
                "Syncing"
            }
            Badge {
                variant: BadgeVariant::Secondary,
                icon_start: true,
                Spinner { "data-icon": "inline-start" }
                "Updating"
            }
            Badge {
                variant: BadgeVariant::Outline,
                icon_start: true,
                Spinner { "data-icon": "inline-start" }
                "Processing"
            }
        }
    }
}
