use dioxus::prelude::*;
use dioxus_icons::lucide::Inbox;
use shadcn_dioxus::{
    Item, ItemContent, ItemDescription, ItemMedia, ItemMediaVariant, ItemSize, ItemTitle,
    ItemVariant,
};

#[component]
pub fn ItemSizeDemo() -> Element {
    rsx! {
        div {
            class: "flex w-full max-w-md flex-col gap-6",
            Item {
                variant: ItemVariant::Outline,
                ItemMedia {
                    variant: ItemMediaVariant::Icon,
                    has_description: true,
                    Inbox { class: "size-4", "aria-hidden": "true" }
                }
                ItemContent {
                    ItemTitle { "Default Size" }
                    ItemDescription { "The standard size for most use cases." }
                }
            }
            Item {
                variant: ItemVariant::Outline,
                size: ItemSize::Sm,
                ItemMedia {
                    variant: ItemMediaVariant::Icon,
                    has_description: true,
                    Inbox { class: "size-4", "aria-hidden": "true" }
                }
                ItemContent {
                    ItemTitle { "Small Size" }
                    ItemDescription { "A compact size for dense layouts." }
                }
            }
            Item {
                variant: ItemVariant::Outline,
                size: ItemSize::Xs,
                ItemMedia {
                    variant: ItemMediaVariant::Icon,
                    has_description: true,
                    Inbox { class: "size-4", "aria-hidden": "true" }
                }
                ItemContent {
                    ItemTitle { "Extra Small Size" }
                    ItemDescription { "The most compact size available." }
                }
            }
        }
    }
}
