use dioxus::prelude::*;
use shadcn_dioxus::{NativeSelect, NativeSelectOption};

use crate::components::language_selector::{Language, Translations, use_current_language};

struct Strings {
    placeholder: &'static str,
    todo: &'static str,
    in_progress: &'static str,
    done: &'static str,
    cancelled: &'static str,
}

const TRANSLATIONS: Translations<Strings> = Translations {
    en: Strings {
        placeholder: "Select status",
        todo: "Todo",
        in_progress: "In Progress",
        done: "Done",
        cancelled: "Cancelled",
    },
    ar: Strings {
        placeholder: "اختر الحالة",
        todo: "مهام",
        in_progress: "قيد التنفيذ",
        done: "منجز",
        cancelled: "ملغي",
    },
    he: Strings {
        placeholder: "בחר סטטוס",
        todo: "לעשות",
        in_progress: "בתהליך",
        done: "הושלם",
        cancelled: "בוטל",
    },
};

#[component]
pub fn NativeSelectRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let t = TRANSLATIONS.get(lang);
    let dir = lang.dir_str();

    rsx! {
        NativeSelect { "dir": dir, "aria-label": "{t.placeholder}",
            NativeSelectOption { value: "", "{t.placeholder}" }
            NativeSelectOption { value: "todo", "{t.todo}" }
            NativeSelectOption { value: "in-progress", "{t.in_progress}" }
            NativeSelectOption { value: "done", "{t.done}" }
            NativeSelectOption { value: "cancelled", "{t.cancelled}" }
        }
    }
}
