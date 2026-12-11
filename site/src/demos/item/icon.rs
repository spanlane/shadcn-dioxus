use dioxus::prelude::*;
use dioxus_icons::lucide::ShieldAlert;
use shadcn_dioxus::{
    Button, ButtonSize, ButtonVariant, Item, ItemActions, ItemContent, ItemDescription, ItemMedia,
    ItemMediaVariant, ItemTitle, ItemVariant,
};

#[component]
pub fn ItemIcon() -> Element {
    rsx! {
        div {
            class: "flex w-full max-w-lg flex-col gap-6",
            Item {
                variant: ItemVariant::Outline,
                ItemMedia {
                    variant: ItemMediaVariant::Icon,
                    has_description: true,
                    ShieldAlert { class: "size-4", "aria-hidden": "true" }
                }
                ItemContent {
                    ItemTitle { "Security Alert" }
                    ItemDescription { "New login detected from unknown device." }
                }
                ItemActions {
                    Button {
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Outline,
                        "Review"
                    }
                }
            }
        }
    }
}
