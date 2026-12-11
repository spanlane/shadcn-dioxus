use dioxus::prelude::*;
use shadcn_dioxus::{
    Item, ItemContent, ItemDescription, ItemGroup, ItemHeader, ItemTitle, ItemVariant,
};

#[derive(Clone, Copy)]
struct ModelCard {
    name: &'static str,
    description: &'static str,
    image: &'static str,
}

const MODELS: [ModelCard; 3] = [
    ModelCard {
        name: "v0-1.5-sm",
        description: "Everyday tasks and UI generation.",
        image: "https://images.unsplash.com/photo-1650804068570-7fb2e3dbf888?q=80&w=640&auto=format&fit=crop",
    },
    ModelCard {
        name: "v0-1.5-lg",
        description: "Advanced thinking or reasoning.",
        image: "https://images.unsplash.com/photo-1610280777472-54133d004c8c?q=80&w=640&auto=format&fit=crop",
    },
    ModelCard {
        name: "v0-2.0-mini",
        description: "Open source model for everyone.",
        image: "https://images.unsplash.com/photo-1602146057681-08560aee8cde?q=80&w=640&auto=format&fit=crop",
    },
];

#[component]
pub fn ItemHeaderDemo() -> Element {
    rsx! {
        div {
            class: "flex w-full max-w-xl flex-col gap-6",
            ItemGroup {
                class: "grid grid-cols-3 gap-4",
                for model in MODELS {
                    Item {
                        key: "{model.name}",
                        variant: ItemVariant::Outline,
                        ItemHeader {
                            img {
                                src: model.image,
                                alt: model.name,
                                width: "128",
                                height: "128",
                                class: "aspect-square w-full rounded-sm object-cover",
                            }
                        }
                        ItemContent {
                            ItemTitle { "{model.name}" }
                            ItemDescription { "{model.description}" }
                        }
                    }
                }
            }
        }
    }
}
