use dioxus::prelude::*;
use shadcn_dioxus::{Avatar, AvatarFallback, AvatarImage};

#[component]
pub fn AvatarBasic() -> Element {
    rsx! {
        Avatar {
            AvatarImage {
                src: "https://github.com/shadcn.png",
                alt: "@shadcn",
                class: "grayscale",
            }
            AvatarFallback { "CN" }
        }
    }
}
