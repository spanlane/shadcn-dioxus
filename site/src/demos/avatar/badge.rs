use dioxus::prelude::*;
use shadcn_dioxus::{Avatar, AvatarBadge, AvatarFallback, AvatarImage};

#[component]
pub fn AvatarWithBadge() -> Element {
    rsx! {
        Avatar {
            AvatarImage { src: "https://github.com/shadcn.png", alt: "@shadcn" }
            AvatarFallback { "CN" }
            AvatarBadge { class: "bg-green-600 dark:bg-green-800" }
        }
    }
}
