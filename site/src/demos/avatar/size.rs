use dioxus::prelude::*;
use shadcn_dioxus::{Avatar, AvatarSize};

#[component]
pub fn AvatarSizeExample() -> Element {
    rsx! {
        div { class: "flex flex-wrap items-center gap-2 grayscale",
            Avatar::Root { size: AvatarSize::Sm,
                Avatar::Image { src: "https://github.com/shadcn.png", alt: "@shadcn" }
                Avatar::Fallback { "CN" }
            }
            Avatar::Root {
                Avatar::Image { src: "https://github.com/shadcn.png", alt: "@shadcn" }
                Avatar::Fallback { "CN" }
            }
            Avatar::Root { size: AvatarSize::Lg,
                Avatar::Image { src: "https://github.com/shadcn.png", alt: "@shadcn" }
                Avatar::Fallback { "CN" }
            }
        }
    }
}
