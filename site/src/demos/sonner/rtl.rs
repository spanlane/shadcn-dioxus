use dioxus::prelude::*;
use shadcn_dioxus::sonner::{ToastActionData, ToastOptions, ToastPosition, toast};
use shadcn_dioxus::{Button, ButtonVariant, Direction};

use crate::components::language_selector::{Language, Translations, use_current_language};

struct SonnerCopy {
    trigger: &'static str,
    title: &'static str,
    description: &'static str,
    undo: &'static str,
    undone: &'static str,
}

const TRANSLATIONS: Translations<SonnerCopy> = Translations {
    en: SonnerCopy {
        trigger: "Show Toast",
        title: "Event has been created",
        description: "Sunday, December 03, 2026 at 9:00 AM",
        undo: "Undo",
        undone: "Event creation undone",
    },
    ar: SonnerCopy {
        trigger: "عرض الإشعار",
        title: "تم إنشاء الحدث",
        description: "الأحد، ٣ ديسمبر ٢٠٢٦ الساعة ٩:٠٠ صباحاً",
        undo: "تراجع",
        undone: "تم التراجع عن إنشاء الحدث",
    },
    he: SonnerCopy {
        trigger: "הצג התראה",
        title: "האירוע נוצר",
        description: "יום ראשון, 3 בדצמבר 2026 בשעה 9:00",
        undo: "בטל",
        undone: "יצירת האירוע בוטלה",
    },
};

#[component]
pub fn SonnerRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let t = TRANSLATIONS.get(lang);
    let position = if lang.dir() == Direction::Rtl {
        ToastPosition::BottomLeft
    } else {
        ToastPosition::BottomRight
    };
    let title = t.title;
    let description = t.description;
    let undo = t.undo;
    let undone = t.undone;

    rsx! {
        Button {
            variant: ButtonVariant::Outline,
            on_click: move |_| {
                let _ = toast::message(
                    title,
                    Some(ToastOptions {
                        description: Some(description.to_string()),
                        position: Some(position),
                        action: Some(
                            ToastActionData::new(undo, undo).with_handler(move || {
                                let _ = toast::info(
                                    undone,
                                    Some(ToastOptions {
                                        position: Some(position),
                                        ..Default::default()
                                    }),
                                );
                            }),
                        ),
                        ..Default::default()
                    }),
                );
            },
            "{t.trigger}"
        }
    }
}
