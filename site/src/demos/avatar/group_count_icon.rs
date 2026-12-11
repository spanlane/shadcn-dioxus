use dioxus::prelude::*;
use shadcn_dioxus::icons::Plus;
use shadcn_dioxus::{
    Avatar, AvatarFallback, AvatarGroup, AvatarGroupCount, AvatarImage, AvatarSize,
};

#[component]
pub fn AvatarGroupCountIconExample() -> Element {
    rsx! {
        AvatarGroup { class: "grayscale",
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
            AvatarGroupCount { size: Some(AvatarSize::Default),
                Plus {}
            }
        }
    }
}
