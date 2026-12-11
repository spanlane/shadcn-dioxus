use dioxus::prelude::*;
use dioxus_icons::lucide::{BadgeCheck, ChevronRight};
use shadcn_dioxus::{
    Button, ButtonSize, ButtonVariant, Item, ItemActions, ItemContent, ItemDescription, ItemMedia,
    ItemSize, ItemTitle, ItemVariant,
};

#[component]
pub fn ItemDemo() -> Element {
    rsx! {
        div {
            class: "flex w-full max-w-md flex-col gap-6",
            Item {
                variant: ItemVariant::Outline,
                ItemContent {
                    ItemTitle { "Basic Item" }
                    ItemDescription { "A simple item with title and description." }
                }
                ItemActions {
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        "Action"
                    }
                }
            }
            Item {
                variant: ItemVariant::Outline,
                size: ItemSize::Sm,
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        a {
                            href: "#",
                            ..attrs,
                            ItemMedia {
                                BadgeCheck { class: "size-5", "aria-hidden": "true" }
                            }
                            ItemContent {
                                ItemTitle { "Your profile has been verified." }
                            }
                            ItemActions {
                                ChevronRight { class: "size-4 cn-rtl-flip", "aria-hidden": "true" }
                            }
                        }
                    }
                }),
            }
        }
    }
}
