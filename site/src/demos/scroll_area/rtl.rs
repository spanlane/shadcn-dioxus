use dioxus::prelude::*;
use shadcn_dioxus::{ScrollArea, Separator};

use crate::components::language_selector::{Language, Translations, use_current_language};

struct ScrollAreaCopy {
    tags: &'static str,
}

const TRANSLATIONS: Translations<ScrollAreaCopy> = Translations {
    en: ScrollAreaCopy { tags: "Tags" },
    ar: ScrollAreaCopy { tags: "العلامات" },
    he: ScrollAreaCopy { tags: "תגיות" },
};

#[component]
pub fn ScrollAreaRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let t = TRANSLATIONS.get(lang);
    let tags: Vec<String> = (1..=50)
        .rev()
        .map(|i| format!("v1.2.0-beta.{i}"))
        .collect();

    rsx! {
        ScrollArea {
            dir: Some(lang.dir()),
            class: "h-72 w-48 rounded-md border",
            "dir": lang.dir_str(),
            div { class: "p-4",
                h4 { class: "mb-4 text-sm leading-none font-medium", "{t.tags}" }
                for tag in tags {
                    div { key: "{tag}",
                        div { class: "text-sm", "{tag}" }
                        Separator { class: "my-2" }
                    }
                }
            }
        }
    }
}
