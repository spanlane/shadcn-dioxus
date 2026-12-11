use dioxus::prelude::*;
use dioxus_icons::lucide::{BadgeCheck, ChevronRight};
use shadcn_dioxus::{
    Button, ButtonSize, ButtonVariant, Item, ItemActions, ItemContent, ItemDescription, ItemMedia,
    ItemSize, ItemTitle, ItemVariant,
};

use crate::components::language_selector::{Language, Translations, use_current_language};

struct Strings {
    basic_item: &'static str,
    basic_item_desc: &'static str,
    action: &'static str,
    verified_title: &'static str,
}

const TRANSLATIONS: Translations<Strings> = Translations {
    en: Strings {
        basic_item: "Basic Item",
        basic_item_desc: "A simple item with title and description.",
        action: "Action",
        verified_title: "Your profile has been verified.",
    },
    ar: Strings {
        basic_item: "عنصر أساسي",
        basic_item_desc: "عنصر بسيط يحتوي على عنوان ووصف.",
        action: "إجراء",
        verified_title: "تم التحقق من ملفك الشخصي.",
    },
    he: Strings {
        basic_item: "פריט בסיסי",
        basic_item_desc: "פריט פשוט עם כותרת ותיאור.",
        action: "פעולה",
        verified_title: "הפרופיל שלך אומת.",
    },
};

#[component]
pub fn ItemRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let t = TRANSLATIONS.get(lang);
    let dir_str = lang.dir_str();
    let verified_title = t.verified_title;

    rsx! {
        div {
            class: "flex w-full max-w-md flex-col gap-6",
            dir: dir_str,
            Item {
                variant: ItemVariant::Outline,
                dir: dir_str,
                ItemContent {
                    ItemTitle { "{t.basic_item}" }
                    ItemDescription { "{t.basic_item_desc}" }
                }
                ItemActions {
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        "{t.action}"
                    }
                }
            }
            Item {
                variant: ItemVariant::Outline,
                size: ItemSize::Sm,
                dir: dir_str,
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        a {
                            href: "#",
                            ..attrs,
                            ItemMedia {
                                BadgeCheck { class: "size-5", "aria-hidden": "true" }
                            }
                            ItemContent {
                                ItemTitle { "{verified_title}" }
                            }
                            ItemActions {
                                ChevronRight { class: "size-4 cn-rtl-flip", "aria-hidden": "true" }
                            }
                        }
                    }
                }),
            }
        }
    }
}
