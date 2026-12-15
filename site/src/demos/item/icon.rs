use dioxus::prelude::*;
use dioxus_icons::lucide::ShieldAlert;
use shadcn_dioxus::{Button, ButtonSize, ButtonVariant, Item, ItemMediaVariant, ItemVariant};

#[component]
pub fn ItemIcon() -> Element {
    rsx! {
        div {
            class: "flex w-full max-w-lg flex-col gap-6",
            Item::Root {
                variant: ItemVariant::Outline,
                Item::Media {
                    variant: ItemMediaVariant::Icon,
                    has_description: true,
                    ShieldAlert { class: "size-4", "aria-hidden": "true" }
                }
                Item::Content {
                    Item::Title { "Security Alert" }
                    Item::Description { "New login detected from unknown device." }
                }
                Item::Actions {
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
