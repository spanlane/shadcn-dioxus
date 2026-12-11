use dioxus::prelude::*;
use shadcn_dioxus::{
    Avatar, AvatarBadge, AvatarFallback, AvatarGroup, AvatarGroupCount, AvatarImage, AvatarSize,
};

#[component]
pub fn AvatarDemo() -> Element {
    rsx! {
        div { class: "flex flex-row flex-wrap items-center gap-6 md:gap-12",
            Avatar {
                AvatarImage {
                    src: "https://github.com/shadcn.png",
                    alt: "@shadcn",
                    class: "grayscale",
                }
                AvatarFallback { "CN" }
            }
            Avatar {
                AvatarImage {
                    src: "https://github.com/evilrabbit.png",
                    alt: "@evilrabbit",
                }
                AvatarFallback { "ER" }
                AvatarBadge { class: "bg-green-600 dark:bg-green-800" }
            }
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
                AvatarGroupCount { size: Some(AvatarSize::Default), "+3" }
            }
        }
    }
}
