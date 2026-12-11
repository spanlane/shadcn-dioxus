use dioxus::prelude::*;
use shadcn_dioxus::{Avatar, AvatarFallback, AvatarImage, AvatarSize};

#[component]
pub fn AvatarSizeExample() -> Element {
    rsx! {
        div { class: "flex flex-wrap items-center gap-2 grayscale",
            Avatar { size: AvatarSize::Sm,
                AvatarImage { src: "https://github.com/shadcn.png", alt: "@shadcn" }
                AvatarFallback { "CN" }
            }
            Avatar {
                AvatarImage { src: "https://github.com/shadcn.png", alt: "@shadcn" }
                AvatarFallback { "CN" }
            }
            Avatar { size: AvatarSize::Lg,
                AvatarImage { src: "https://github.com/shadcn.png", alt: "@shadcn" }
                AvatarFallback { "CN" }
            }
        }
    }
}
