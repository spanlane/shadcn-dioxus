use dioxus::prelude::*;
use shadcn_dioxus::{Badge, BadgeVariant};

#[component]
pub fn BadgeDemo() -> Element {
    rsx! {
        div { class: "flex w-full flex-wrap justify-center gap-2",
            Badge { "Badge" }
            Badge { variant: BadgeVariant::Secondary, "Secondary" }
            Badge { variant: BadgeVariant::Destructive, "Destructive" }
            Badge { variant: BadgeVariant::Outline, "Outline" }
        }
    }
}
