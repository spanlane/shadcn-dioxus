use dioxus::prelude::*;
use dioxus_icons::lucide::Plus;
use shadcn_dioxus::{Avatar, Button, ButtonSize, ButtonVariant, Item, ItemVariant};

#[component]
pub fn ItemAvatar() -> Element {
    rsx! {
        div {
            class: "flex w-full max-w-lg flex-col gap-6",
            Item::Root {
                variant: ItemVariant::Outline,
                Item::Media {
                    Avatar::Root {
                        class: "size-10",
                        Avatar::Image { src: "https://github.com/evilrabbit.png", alt: "Evil Rabbit" }
                        Avatar::Fallback { "ER" }
                    }
                }
                Item::Content {
                    Item::Title { "Evil Rabbit" }
                    Item::Description { "Last seen 5 months ago" }
                }
                Item::Actions {
                    Button {
                        size: ButtonSize::IconSm,
                        variant: ButtonVariant::Outline,
                        class: "rounded-full",
                        "aria-label": "Invite",
                        Plus { class: "size-4", "aria-hidden": "true" }
                    }
                }
            }
            Item::Root {
                variant: ItemVariant::Outline,
                Item::Media {
                    div {
                        class: "flex -space-x-2 *:data-[slot=avatar]:ring-2 *:data-[slot=avatar]:ring-background *:data-[slot=avatar]:grayscale",
                        Avatar::Root {
                            class: "hidden sm:flex",
                            Avatar::Image { src: "https://github.com/shadcn.png", alt: "@shadcn" }
                            Avatar::Fallback { "CN" }
                        }
                        Avatar::Root {
                            class: "hidden sm:flex",
                            Avatar::Image { src: "https://github.com/maxleiter.png", alt: "@maxleiter" }
                            Avatar::Fallback { "LR" }
                        }
                        Avatar::Root {
                            Avatar::Image { src: "https://github.com/evilrabbit.png", alt: "@evilrabbit" }
                            Avatar::Fallback { "ER" }
                        }
                    }
                }
                Item::Content {
                    Item::Title { "No Team Members" }
                    Item::Description { "Invite your team to collaborate on this project." }
                }
                Item::Actions {
                    Button {
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Outline,
                        "Invite"
                    }
                }
            }
        }
    }
}
