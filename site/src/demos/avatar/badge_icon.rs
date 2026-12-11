use dioxus::prelude::*;
use shadcn_dioxus::icons::Plus;
use shadcn_dioxus::{Avatar, AvatarBadge, AvatarFallback, AvatarImage};

#[component]
pub fn AvatarBadgeIconExample() -> Element {
    rsx! {
        Avatar { class: "grayscale",
            AvatarImage { src: "https://github.com/pranathip.png", alt: "@pranathip" }
            AvatarFallback { "PP" }
            AvatarBadge {
                Plus {}
            }
        }
    }
}
