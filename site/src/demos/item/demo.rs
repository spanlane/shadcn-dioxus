use dioxus::prelude::*;
use dioxus_icons::lucide::{BadgeCheck, ChevronRight};
use shadcn_dioxus::{Button, ButtonSize, ButtonVariant, Item, ItemSize, ItemVariant};

#[component]
pub fn ItemDemo() -> Element {
    rsx! {
        div {
            class: "flex w-full max-w-md flex-col gap-6",
            Item::Root {
                variant: ItemVariant::Outline,
                Item::Content {
                    Item::Title { "Basic Item" }
                    Item::Description { "A simple item with title and description." }
                }
                Item::Actions {
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        "Action"
                    }
                }
            }
            Item::Root {
                variant: ItemVariant::Outline,
                size: ItemSize::Sm,
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        a {
                            href: "#",
                            ..attrs,
                            Item::Media {
                                BadgeCheck { class: "size-5", "aria-hidden": "true" }
                            }
                            Item::Content {
                                Item::Title { "Your profile has been verified." }
                            }
                            Item::Actions {
                                ChevronRight { class: "size-4 cn-rtl-flip", "aria-hidden": "true" }
                            }
                        }
                    }
                }),
            }
        }
    }
}
