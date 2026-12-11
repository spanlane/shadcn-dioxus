use dioxus::prelude::*;
use shadcn_dioxus::{Badge, BadgeVariant};

#[component]
pub fn BadgeVariants() -> Element {
    rsx! {
        div { class: "flex flex-wrap gap-2",
            Badge { "Default" }
            Badge { variant: BadgeVariant::Secondary, "Secondary" }
            Badge { variant: BadgeVariant::Destructive, "Destructive" }
            Badge { variant: BadgeVariant::Outline, "Outline" }
            Badge { variant: BadgeVariant::Ghost, "Ghost" }
        }
    }
}
