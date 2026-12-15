use dioxus::prelude::*;
use dioxus_icons::lucide::{ArrowRight, Plus};
use shadcn_dioxus::{Button, ButtonSize, ButtonVariant, Spinner};

use crate::components::language_selector::{Language, Translations, use_current_language};

struct ButtonCopy {
    button: &'static str,
    submit: &'static str,
    delete: &'static str,
    loading: &'static str,
    add_label: &'static str,
}

const TRANSLATIONS: Translations<ButtonCopy> = Translations {
    en: ButtonCopy {
        button: "Button",
        submit: "Submit",
        delete: "Delete",
        loading: "Loading",
        add_label: "Add",
    },
    ar: ButtonCopy {
        button: "زر",
        submit: "إرسال",
        delete: "حذف",
        loading: "جاري التحميل",
        add_label: "إضافة",
    },
    he: ButtonCopy {
        button: "כפתור",
        submit: "שלח",
        delete: "מחק",
        loading: "טוען",
        add_label: "הוסף",
    },
};

#[component]
pub fn ButtonRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let t = TRANSLATIONS.get(lang);

    rsx! {
        div {
            class: "flex flex-wrap items-center gap-2 md:flex-row",
            dir: lang.dir_str(),
            Button {
                variant: ButtonVariant::Outline,
                "{t.button}"
            }
            Button {
                variant: ButtonVariant::Destructive,
                "{t.delete}"
            }
            Button {
                variant: ButtonVariant::Outline,
                "{t.submit}"
                ArrowRight {
                    class: "rtl:rotate-180",
                    "data-icon": "inline-end",
                    "aria-hidden": "true",
                }
            }
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Icon,
                "aria-label": "{t.add_label}",
                Plus { "aria-hidden": "true" }
            }
            Button {
                variant: ButtonVariant::Secondary,
                disabled: true,
                Spinner { "data-icon": "inline-start" }
                "{t.loading}"
            }
        }
    }
}
