use dioxus::prelude::*;
use shadcn_dioxus::{Avatar, AvatarSize};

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
                Avatar::GroupCount { size: Some(AvatarSize::Default), "{more_users}" }
            }
        }
    }
}
