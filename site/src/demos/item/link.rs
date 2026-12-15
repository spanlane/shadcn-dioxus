use dioxus::prelude::*;
use dioxus_icons::lucide::{ChevronRight, ExternalLink};
use shadcn_dioxus::{Item, ItemVariant};

#[component]
pub fn ItemLink() -> Element {
    rsx! {
        div {
            class: "flex w-full max-w-md flex-col gap-4",
            Item::Root {
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        a {
                            href: "#",
                            ..attrs,
                            Item::Content {
                                Item::Title { "Visit our documentation" }
                                Item::Description {
                                    "Learn how to get started with our components."
                                }
                            }
                            Item::Actions {
                                ChevronRight { class: "size-4 cn-rtl-flip", "aria-hidden": "true" }
                            }
                        }
                    }
                }),
            }
            Item::Root {
                variant: ItemVariant::Outline,
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        a {
                            href: "#",
                            target: "_blank",
                            rel: "noopener noreferrer",
                            ..attrs,
                            Item::Content {
                                Item::Title { "External resource" }
                                Item::Description {
                                    "Opens in a new tab with security attributes."
                                }
                            }
                            Item::Actions {
                                ExternalLink { class: "size-4", "aria-hidden": "true" }
                            }
                        }
                    }
                }),
            }
        }
    }
}
