use dioxus::prelude::*;
use dioxus_icons::lucide::Inbox;
use shadcn_dioxus::{Item, ItemMediaVariant, ItemSize, ItemVariant};

#[component]
pub fn ItemSizeDemo() -> Element {
    rsx! {
        div {
            class: "flex w-full max-w-md flex-col gap-6",
            Item::Root {
                variant: ItemVariant::Outline,
                Item::Media {
                    variant: ItemMediaVariant::Icon,
                    has_description: true,
                    Inbox { class: "size-4", "aria-hidden": "true" }
                }
                Item::Content {
                    Item::Title { "Default Size" }
                    Item::Description { "The standard size for most use cases." }
                }
            }
            Item::Root {
                variant: ItemVariant::Outline,
                size: ItemSize::Sm,
                Item::Media {
                    variant: ItemMediaVariant::Icon,
                    has_description: true,
                    Inbox { class: "size-4", "aria-hidden": "true" }
                }
                Item::Content {
                    Item::Title { "Small Size" }
                    Item::Description { "A compact size for dense layouts." }
                }
            }
            Item::Root {
                variant: ItemVariant::Outline,
                size: ItemSize::Xs,
                Item::Media {
                    variant: ItemMediaVariant::Icon,
                    has_description: true,
                    Inbox { class: "size-4", "aria-hidden": "true" }
                }
                Item::Content {
                    Item::Title { "Extra Small Size" }
                    Item::Description { "The most compact size available." }
                }
            }
        }
    }
}
