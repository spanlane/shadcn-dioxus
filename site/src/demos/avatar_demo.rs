use dioxus::prelude::*;
use shadcn_dioxus::{
    Avatar, AvatarBadge, AvatarFallback, AvatarGroup, AvatarGroupCount, AvatarImage, AvatarSize,
};

#[component]
pub fn AvatarDemo() -> Element {
    rsx! {
        div {
            class: "flex flex-col items-center gap-6",
            div {
                class: "flex items-center gap-4",
                Avatar {
                    size: AvatarSize::Sm,
                    AvatarFallback { "SM" }
                }
                Avatar {
                    size: AvatarSize::Default,
                    AvatarImage {
                        src: "https://github.com/shadcn.png",
                        alt: "@shadcn",
                    }
                    AvatarFallback { "CN" }
                    AvatarBadge { class: "bg-green-600 dark:bg-green-800" }
                }
                Avatar {
                    size: AvatarSize::Lg,
                    AvatarFallback { "DX" }
                }
            }
            AvatarGroup {
                Avatar {
                    size: AvatarSize::Default,
                    AvatarFallback { "AL" }
                }
                Avatar {
                    size: AvatarSize::Default,
                    AvatarFallback { "BK" }
                }
                Avatar {
                    size: AvatarSize::Default,
                    AvatarFallback { "CN" }
                }
                AvatarGroupCount {
                    size: Some(AvatarSize::Default),
                    "+3"
                }
            }
        }
    }
}
