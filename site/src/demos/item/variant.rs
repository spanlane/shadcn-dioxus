use dioxus::prelude::*;
use dioxus_icons::lucide::Inbox;
use shadcn_dioxus::{
    Item, ItemContent, ItemDescription, ItemMedia, ItemMediaVariant, ItemTitle, ItemVariant,
};

#[component]
pub fn ItemVariantDemo() -> Element {
    rsx! {
        div {
            class: "flex w-full max-w-md flex-col gap-6",
            Item {
                ItemMedia {
                    variant: ItemMediaVariant::Icon,
                    has_description: true,
                    Inbox { class: "size-4", "aria-hidden": "true" }
                }
                ItemContent {
                    ItemTitle { "Default Variant" }
                    ItemDescription { "Transparent background with no border." }
                }
            }
            Item {
                variant: ItemVariant::Outline,
                ItemMedia {
                    variant: ItemMediaVariant::Icon,
                    has_description: true,
                    Inbox { class: "size-4", "aria-hidden": "true" }
                }
                ItemContent {
                    ItemTitle { "Outline Variant" }
                    ItemDescription { "Outlined style with a visible border." }
                }
            }
            Item {
                variant: ItemVariant::Muted,
                ItemMedia {
                    variant: ItemMediaVariant::Icon,
                    has_description: true,
                    Inbox { class: "size-4", "aria-hidden": "true" }
                }
                ItemContent {
                    ItemTitle { "Muted Variant" }
                    ItemDescription { "Muted background for secondary content." }
                }
            }
        }
    }
}
