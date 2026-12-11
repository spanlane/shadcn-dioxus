use dioxus::prelude::*;
use dioxus_icons::lucide::BadgeCheck;
use shadcn_dioxus::icons::Bookmark;
use shadcn_dioxus::{Badge, BadgeVariant};

use crate::components::language_selector::{Language, Translations, use_current_language};

struct BadgeCopy {
    badge: &'static str,
    secondary: &'static str,
    destructive: &'static str,
    outline: &'static str,
    verified: &'static str,
    bookmark: &'static str,
}

const TRANSLATIONS: Translations<BadgeCopy> = Translations {
    en: BadgeCopy {
        badge: "Badge",
        secondary: "Secondary",
        destructive: "Destructive",
        outline: "Outline",
        verified: "Verified",
        bookmark: "Bookmark",
    },
    ar: BadgeCopy {
        badge: "شارة",
        secondary: "ثانوي",
        destructive: "مدمر",
        outline: "مخطط",
        verified: "متحقق",
        bookmark: "إشارة مرجعية",
    },
    he: BadgeCopy {
        badge: "תג",
        secondary: "משני",
        destructive: "הרסני",
        outline: "קווי מתאר",
        verified: "מאומת",
        bookmark: "סימנייה",
    },
};

#[component]
pub fn BadgeRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let copy = TRANSLATIONS.get(lang);

    rsx! {
        div {
            class: "flex w-full flex-wrap justify-center gap-2",
            dir: "{lang.dir_str()}",
            Badge { "{copy.badge}" }
            Badge { variant: BadgeVariant::Secondary, "{copy.secondary}" }
            Badge { variant: BadgeVariant::Destructive, "{copy.destructive}" }
            Badge { variant: BadgeVariant::Outline, "{copy.outline}" }
            Badge { variant: BadgeVariant::Secondary, icon_start: true,
                BadgeCheck { class: "size-3", "data-icon": "inline-start", "aria-hidden": "true" }
                "{copy.verified}"
            }
            Badge { variant: BadgeVariant::Outline, icon_end: true,
                "{copy.bookmark}"
                Bookmark { class: "size-3", "data-icon": "inline-end" }
            }
        }
    }
}
