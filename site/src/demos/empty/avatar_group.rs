use dioxus::prelude::*;
use dioxus_icons::lucide::Plus;
use shadcn_dioxus::{
    Avatar, AvatarFallback, AvatarImage, Button, ButtonSize, Empty, EmptyContent,
    EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle,
};

#[component]
pub fn EmptyAvatarGroup() -> Element {
    rsx! {
        Empty {
            EmptyHeader {
                EmptyMedia {
                    div {
                        class: "flex -space-x-2 *:data-[slot=avatar]:size-12 *:data-[slot=avatar]:ring-2 *:data-[slot=avatar]:ring-background *:data-[slot=avatar]:grayscale",
                        Avatar {
                            AvatarImage { src: "https://github.com/shadcn.png", alt: "@shadcn" }
                            AvatarFallback { "CN" }
                        }
                        Avatar {
                            AvatarImage { src: "https://github.com/maxleiter.png", alt: "@maxleiter" }
                            AvatarFallback { "LR" }
                        }
                        Avatar {
                            AvatarImage { src: "https://github.com/evilrabbit.png", alt: "@evilrabbit" }
                            AvatarFallback { "ER" }
                        }
                    }
                }
                EmptyTitle { "No Team Members" }
                EmptyDescription {
                    "Invite your team to collaborate on this project."
                }
            }
            EmptyContent {
                Button {
                    size: ButtonSize::Sm,
                    Plus { class: "size-4", "aria-hidden": "true" }
                    "Invite Members"
                }
            }
        }
    }
}
