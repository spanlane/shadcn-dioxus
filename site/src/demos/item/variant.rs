use dioxus::prelude::*;
use dioxus_icons::lucide::Inbox;
use shadcn_dioxus::{Item, ItemMediaVariant, ItemVariant};

#[component]
pub fn ItemVariantDemo() -> Element {
    rsx! {
        div {
            class: "flex w-full max-w-md flex-col gap-6",
            Item::Root {
                Item::Media {
                    variant: ItemMediaVariant::Icon,
                    has_description: true,
                    Inbox { class: "size-4", "aria-hidden": "true" }
                }
                Item::Content {
                    Item::Title { "Default Variant" }
                    Item::Description { "Transparent background with no border." }
                }
            }
            Item::Root {
                variant: ItemVariant::Outline,
                Item::Media {
                    variant: ItemMediaVariant::Icon,
                    has_description: true,
                    Inbox { class: "size-4", "aria-hidden": "true" }
                }
                Item::Content {
                    Item::Title { "Outline Variant" }
                    Item::Description { "Outlined style with a visible border." }
                }
            }
            Item::Root {
                variant: ItemVariant::Muted,
                Item::Media {
                    variant: ItemMediaVariant::Icon,
                    has_description: true,
                    Inbox { class: "size-4", "aria-hidden": "true" }
                }
                Item::Content {
                    Item::Title { "Muted Variant" }
                    Item::Description { "Muted background for secondary content." }
                }
            }
        }
    }
}
