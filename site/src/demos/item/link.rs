use dioxus::prelude::*;
use dioxus_icons::lucide::{ChevronRight, ExternalLink};
use shadcn_dioxus::{
    Item, ItemActions, ItemContent, ItemDescription, ItemTitle, ItemVariant,
};

#[component]
pub fn ItemLink() -> Element {
    rsx! {
        div {
            class: "flex w-full max-w-md flex-col gap-4",
            Item {
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        a {
                            href: "#",
                            ..attrs,
                            ItemContent {
                                ItemTitle { "Visit our documentation" }
                                ItemDescription {
                                    "Learn how to get started with our components."
                                }
                            }
                            ItemActions {
                                ChevronRight { class: "size-4 cn-rtl-flip", "aria-hidden": "true" }
                            }
                        }
                    }
                }),
            }
            Item {
                variant: ItemVariant::Outline,
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        a {
                            href: "#",
                            target: "_blank",
                            rel: "noopener noreferrer",
                            ..attrs,
                            ItemContent {
                                ItemTitle { "External resource" }
                                ItemDescription {
                                    "Opens in a new tab with security attributes."
                                }
                            }
                            ItemActions {
                                ExternalLink { class: "size-4", "aria-hidden": "true" }
                            }
                        }
                    }
                }),
            }
        }
    }
}
