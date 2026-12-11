use dioxus::prelude::*;
use dioxus_icons::lucide::Plus;
use shadcn_dioxus::{
    Avatar, AvatarFallback, AvatarImage, Button, ButtonSize, ButtonVariant, Item, ItemActions,
    ItemContent, ItemDescription, ItemMedia, ItemTitle, ItemVariant,
};

#[component]
pub fn ItemAvatar() -> Element {
    rsx! {
        div {
            class: "flex w-full max-w-lg flex-col gap-6",
            Item {
                variant: ItemVariant::Outline,
                ItemMedia {
                    Avatar {
                        class: "size-10",
                        AvatarImage { src: "https://github.com/evilrabbit.png", alt: "Evil Rabbit" }
                        AvatarFallback { "ER" }
                    }
                }
                ItemContent {
                    ItemTitle { "Evil Rabbit" }
                    ItemDescription { "Last seen 5 months ago" }
                }
                ItemActions {
                    Button {
                        size: ButtonSize::IconSm,
                        variant: ButtonVariant::Outline,
                        class: "rounded-full",
                        "aria-label": "Invite",
                        Plus { class: "size-4", "aria-hidden": "true" }
                    }
                }
            }
            Item {
                variant: ItemVariant::Outline,
                ItemMedia {
                    div {
                        class: "flex -space-x-2 *:data-[slot=avatar]:ring-2 *:data-[slot=avatar]:ring-background *:data-[slot=avatar]:grayscale",
                        Avatar {
                            class: "hidden sm:flex",
                            AvatarImage { src: "https://github.com/shadcn.png", alt: "@shadcn" }
                            AvatarFallback { "CN" }
                        }
                        Avatar {
                            class: "hidden sm:flex",
                            AvatarImage { src: "https://github.com/maxleiter.png", alt: "@maxleiter" }
                            AvatarFallback { "LR" }
                        }
                        Avatar {
                            AvatarImage { src: "https://github.com/evilrabbit.png", alt: "@evilrabbit" }
                            AvatarFallback { "ER" }
                        }
                    }
                }
                ItemContent {
                    ItemTitle { "No Team Members" }
                    ItemDescription { "Invite your team to collaborate on this project." }
                }
                ItemActions {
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
