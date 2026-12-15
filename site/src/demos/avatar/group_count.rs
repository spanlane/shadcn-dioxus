use dioxus::prelude::*;
use shadcn_dioxus::{Avatar, AvatarSize};

#[component]
pub fn AvatarGroupCountExample() -> Element {
    rsx! {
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
