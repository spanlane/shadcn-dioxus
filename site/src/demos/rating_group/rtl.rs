use dioxus::prelude::*;
use shadcn_dioxus::RatingGroup;

use crate::components::language_selector::{Language, Translations, use_current_language};

struct RatingGroupCopy {
    label: &'static str,
    of: &'static str,
}

const TRANSLATIONS: Translations<RatingGroupCopy> = Translations {
    en: RatingGroupCopy {
        label: "Product rating",
        of: "of",
    },
    ar: RatingGroupCopy {
        label: "تقييم المنتج",
        of: "من",
    },
    he: RatingGroupCopy {
        label: "דירוג מוצר",
        of: "מתוך",
    },
};

#[component]
pub fn RatingGroupRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let t = TRANSLATIONS.get(lang);
    let mut rating = use_signal(|| 3.5_f64);
    let current = rating();

    rsx! {
        div {
            class: "flex flex-col items-center gap-2",
            "dir": lang.dir_str(),
            span { class: "text-sm font-medium", "{t.label}" }
            RatingGroup::Root {
                value: Some(current),
                max: 5,
                allow_half: true,
                dir: Some(lang.dir()),
                on_value_change: move |next: f64| rating.set(next),
            }
            p { class: "text-xs text-muted-foreground tabular-nums",
                "{current:.1} {t.of} 5"
            }
        }
    }
}
