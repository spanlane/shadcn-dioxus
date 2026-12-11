use dioxus::prelude::*;
use shadcn_dioxus::{
    Avatar, AvatarBadge, AvatarFallback, AvatarGroup, AvatarGroupCount, AvatarImage, AvatarSize,
};

use crate::components::language_selector::{Language, Translations, use_current_language};

const TRANSLATIONS: Translations<&'static str> = Translations {
    en: "+3",
    ar: "+٣",
    he: "+3",
};

#[component]
pub fn AvatarRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let more_users = TRANSLATIONS.get(lang);

    rsx! {
        div {
            class: "flex flex-row flex-wrap items-center gap-6 md:gap-12",
            dir: "{lang.dir_str()}",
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
                AvatarGroupCount { size: Some(AvatarSize::Default), "{more_users}" }
            }
        }
    }
}
