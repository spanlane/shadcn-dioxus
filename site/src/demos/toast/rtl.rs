use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonVariant, ToastActionData, ToastOptions, use_toast_manager};

use crate::components::language_selector::{Language, Translations, use_current_language};

struct Strings {
    trigger: &'static str,
    title: &'static str,
    description: &'static str,
    action: &'static str,
}

const TRANSLATIONS: Translations<Strings> = Translations {
    en: Strings {
        trigger: "Show Toast",
        title: "Event has been created",
        description: "Sunday, December 3 at 9:00 AM",
        action: "Undo",
    },
    ar: Strings {
        trigger: "إظهار الإشعار",
        title: "تم إنشاء الحدث",
        description: "الأحد، 3 ديسمبر الساعة 9:00 صباحاً",
        action: "تراجع",
    },
    he: Strings {
        trigger: "הצג התראה",
        title: "האירוע נוצר",
        description: "יום ראשון, 3 בדצמבר בשעה 9:00",
        action: "בטל",
    },
};

#[component]
pub fn ToastRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let t = TRANSLATIONS.get(lang);
    let dir_str = lang.dir_str();
    let manager = use_toast_manager();

    let title = t.title;
    let description = t.description;
    let action = t.action;

    rsx! {
        div {
            dir: dir_str,
            Button {
                variant: ButtonVariant::Outline,
                on_click: move |_| {
                    let _ = manager.add(
                        title,
                        Some(ToastOptions {
                            description: Some(description.to_string()),
                            action: Some(ToastActionData::new(action, action)),
                            ..Default::default()
                        }),
                    );
                },
                "{t.trigger}"
            }
        }
    }
}
