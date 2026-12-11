use dioxus::prelude::*;
use shadcn_dioxus::{
    Field, FieldContent, FieldDescription, FieldLabel, FieldOrientation, RadioGroup, RadioGroupItem,
};

use crate::components::language_selector::{Language, Translations, use_current_language};

struct RadioGroupCopy {
    default_label: &'static str,
    default_desc: &'static str,
    comfortable: &'static str,
    comfortable_desc: &'static str,
    compact: &'static str,
    compact_desc: &'static str,
}

const TRANSLATIONS: Translations<RadioGroupCopy> = Translations {
    en: RadioGroupCopy {
        default_label: "Default",
        default_desc: "Standard spacing for most use cases.",
        comfortable: "Comfortable",
        comfortable_desc: "More space between elements.",
        compact: "Compact",
        compact_desc: "Minimal spacing for dense layouts.",
    },
    ar: RadioGroupCopy {
        default_label: "افتراضي",
        default_desc: "تباعد قياسي لمعظم حالات الاستخدام.",
        comfortable: "مريح",
        comfortable_desc: "مساحة أكبر بين العناصر.",
        compact: "مضغوط",
        compact_desc: "تباعد أدنى للتخطيطات الكثيفة.",
    },
    he: RadioGroupCopy {
        default_label: "ברירת מחדל",
        default_desc: "ריווח סטנדרטי לרוב מקרי השימוש.",
        comfortable: "נוח",
        comfortable_desc: "יותר מקום בין האלמנטים.",
        compact: "קומפקטי",
        compact_desc: "ריווח מינימלי לפריסות צפופות.",
    },
};

#[component]
pub fn RadioGroupRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let t = TRANSLATIONS.get(lang);
    let dir_str = lang.dir_str();

    rsx! {
        RadioGroup {
            default_value: "comfortable",
            dir: Some(lang.dir()),
            class: "w-fit",
            "dir": dir_str,
            Field { orientation: FieldOrientation::Horizontal, has_content: true,
                RadioGroupItem { value: "default", id: "r1-rtl" }
                FieldContent {
                    FieldLabel { r#for: "r1-rtl", "{t.default_label}" }
                    FieldDescription { "{t.default_desc}" }
                }
            }
            Field { orientation: FieldOrientation::Horizontal, has_content: true,
                RadioGroupItem { value: "comfortable", id: "r2-rtl" }
                FieldContent {
                    FieldLabel { r#for: "r2-rtl", "{t.comfortable}" }
                    FieldDescription { "{t.comfortable_desc}" }
                }
            }
            Field { orientation: FieldOrientation::Horizontal, has_content: true,
                RadioGroupItem { value: "compact", id: "r3-rtl" }
                FieldContent {
                    FieldLabel { r#for: "r3-rtl", "{t.compact}" }
                    FieldDescription { "{t.compact_desc}" }
                }
            }
        }
    }
}
