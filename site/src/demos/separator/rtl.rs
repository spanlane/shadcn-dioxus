use dioxus::prelude::*;
use shadcn_dioxus::Separator;

use crate::components::language_selector::{Language, Translations, use_current_language};

struct SeparatorCopy {
    title: &'static str,
    subtitle: &'static str,
    description: &'static str,
}

const TRANSLATIONS: Translations<SeparatorCopy> = Translations {
    en: SeparatorCopy {
        title: "shadcn-dioxus",
        subtitle: "The foundation for your design system",
        description: "A set of beautifully designed components that you can customize, extend, and build on.",
    },
    ar: SeparatorCopy {
        title: "shadcn-dioxus",
        subtitle: "الأساس لنظام التصميم الخاص بك",
        description: "مجموعة من المكونات المصممة بشكل جميل يمكنك تخصيصها وتوسيعها والبناء عليها.",
    },
    he: SeparatorCopy {
        title: "shadcn-dioxus",
        subtitle: "הבסיס למערכת העיצוב שלך",
        description: "סט של רכיבים מעוצבים בצורה יפה שאתה יכול להתאים אישית, להרחיב ולבנות עליהם.",
    },
};

#[component]
pub fn SeparatorRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let t = TRANSLATIONS.get(lang);

    rsx! {
        div { class: "flex max-w-sm flex-col gap-4 text-sm", "dir": lang.dir_str(),
            div { class: "flex flex-col gap-1.5",
                div { class: "leading-none font-medium", "{t.title}" }
                div { class: "text-muted-foreground", "{t.subtitle}" }
            }
            Separator {}
            div { "{t.description}" }
        }
    }
}
