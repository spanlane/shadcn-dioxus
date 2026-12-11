use dioxus::prelude::*;
use shadcn_dioxus::{Badge, BadgeVariant, Spinner};

#[component]
pub fn BadgeWithSpinner() -> Element {
    rsx! {
        div { class: "flex flex-wrap gap-2",
            Badge { variant: BadgeVariant::Destructive, icon_start: true,
                Spinner { class: "size-3", "data-icon": "inline-start" }
                "Deleting"
            }
            Badge { variant: BadgeVariant::Secondary, icon_end: true,
                "Generating"
                Spinner { class: "size-3", "data-icon": "inline-end" }
            }
        }
    }
}
