use dioxus::prelude::*;
use shadcn_dioxus::{Field, FieldContent, FieldDescription, FieldLabel, FieldOrientation, Switch};

use crate::components::language_selector::{Language, Translations, use_current_language};

struct SwitchCopy {
    label: &'static str,
    description: &'static str,
}

const TRANSLATIONS: Translations<SwitchCopy> = Translations {
    en: SwitchCopy {
        label: "Share across devices",
        description: "Focus is shared across devices, and turns off when you leave the app.",
    },
    ar: SwitchCopy {
        label: "المشاركة عبر الأجهزة",
        description: "يتم مشاركة التركيز عبر الأجهزة، ويتم إيقاف تشغيله عند مغادرة التطبيق.",
    },
    he: SwitchCopy {
        label: "שיתוף בין מכשירים",
        description: "המיקוד משותף בין מכשירים, וכבה כשאתה עוזב את האפליקציה.",
    },
};

#[component]
pub fn SwitchRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let t = TRANSLATIONS.get(lang);
    let dir_str = lang.dir_str();

    rsx! {
        Field {
            orientation: FieldOrientation::Horizontal,
            has_content: true,
            class: "max-w-sm",
            "dir": dir_str,
            FieldContent {
                FieldLabel {
                    r#for: "switch-focus-mode-rtl",
                    "dir": dir_str,
                    "{t.label}"
                }
                FieldDescription {
                    "dir": dir_str,
                    "{t.description}"
                }
            }
            Switch {
                id: "switch-focus-mode-rtl",
                default_checked: true,
                "dir": dir_str,
            }
        }
    }
}
