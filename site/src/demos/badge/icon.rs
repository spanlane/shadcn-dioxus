use dioxus::prelude::*;
use dioxus_icons::lucide::BadgeCheck;
use shadcn_dioxus::icons::Bookmark;
use shadcn_dioxus::{Badge, BadgeVariant};

#[component]
pub fn BadgeWithIcon() -> Element {
    rsx! {
        div { class: "flex flex-wrap gap-2",
            Badge { variant: BadgeVariant::Secondary, icon_start: true,
                BadgeCheck { class: "size-3", "data-icon": "inline-start", "aria-hidden": "true" }
                "Verified"
            }
            Badge { variant: BadgeVariant::Outline, icon_end: true,
                "Bookmark"
                Bookmark { class: "size-3", "data-icon": "inline-end" }
            }
        }
    }
}
