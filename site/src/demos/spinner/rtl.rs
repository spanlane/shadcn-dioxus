use dioxus::prelude::*;
use shadcn_dioxus::{Item, ItemVariant, Spinner};

use crate::components::language_selector::{Language, Translations, use_current_language};

struct SpinnerCopy {
    title: &'static str,
    amount: &'static str,
}

const TRANSLATIONS: Translations<SpinnerCopy> = Translations {
    en: SpinnerCopy {
        title: "Processing payment...",
        amount: "$100.00",
    },
    ar: SpinnerCopy {
        title: "جاري معالجة الدفع...",
        amount: "١٠٠.٠٠ دولار",
    },
    he: SpinnerCopy {
        title: "מעבד תשלום...",
        amount: "$100.00",
    },
};

#[component]
pub fn SpinnerRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let t = TRANSLATIONS.get(lang);
    let dir_str = lang.dir_str();

    rsx! {
        div {
            class: "flex w-full max-w-xs flex-col gap-4 [--radius:1rem]",
            dir: "{dir_str}",
            Item::Root {
                variant: ItemVariant::Muted,
                "dir": dir_str,
                Item::Media {
                    Spinner {}
                }
                Item::Content {
                    Item::Title {
                        class: "line-clamp-1",
                        "{t.title}"
                    }
                }
                Item::Content {
                    class: "flex-none justify-end",
                    span {
                        class: "text-sm tabular-nums",
                        "{t.amount}"
                    }
                }
            }
        }
    }
}
