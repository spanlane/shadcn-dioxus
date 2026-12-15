use dioxus::prelude::*;
use shadcn_dioxus::{Avatar, AvatarSize};

#[component]
pub fn AvatarDemo() -> Element {
    rsx! {
        div { class: "flex flex-row flex-wrap items-center gap-6 md:gap-12",
            Avatar::Root {
                Avatar::Image {
                    src: "https://github.com/shadcn.png",
                    alt: "@shadcn",
                    class: "grayscale",
                }
                Avatar::Fallback { "CN" }
            }
            Avatar::Root {
                Avatar::Image {
                    src: "https://github.com/evilrabbit.png",
                    alt: "@evilrabbit",
                }
                Avatar::Fallback { "ER" }
                Avatar::Badge { class: "bg-green-600 dark:bg-green-800" }
            }
            Avatar::Group { class: "grayscale",
                Avatar::Root {
                    Avatar::Image { src: "https://github.com/shadcn.png", alt: "@shadcn" }
                    Avatar::Fallback { "CN" }
                }
                Avatar::Root {
                    Avatar::Image { src: "https://github.com/maxleiter.png", alt: "@maxleiter" }
                    Avatar::Fallback { "LR" }
                }
                Avatar::Root {
                    Avatar::Image { src: "https://github.com/evilrabbit.png", alt: "@evilrabbit" }
                    Avatar::Fallback { "ER" }
                }
                Avatar::GroupCount { size: Some(AvatarSize::Default), "+3" }
            }
        }
    }
}
