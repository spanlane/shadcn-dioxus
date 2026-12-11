use dioxus::prelude::*;
use shadcn_dioxus::{
    Avatar, AvatarFallback, AvatarImage, Button, ButtonSize, Empty, EmptyContent,
    EmptyDescription, EmptyHeader, EmptyMedia, EmptyMediaVariant, EmptyTitle,
};

#[component]
pub fn EmptyAvatar() -> Element {
    rsx! {
        Empty {
            EmptyHeader {
                EmptyMedia {
                    variant: EmptyMediaVariant::Default,
                    Avatar {
                        class: "size-12",
                        AvatarImage {
                            src: "https://github.com/shadcn.png",
                            alt: "@shadcn",
                            class: "grayscale",
                        }
                        AvatarFallback { "LR" }
                    }
                }
                EmptyTitle { "User Offline" }
                EmptyDescription {
                    "This user is currently offline. You can leave a message to notify them or try again later."
                }
            }
            EmptyContent {
                Button { size: ButtonSize::Sm, "Leave Message" }
            }
        }
    }
}
