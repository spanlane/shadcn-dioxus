use dioxus::prelude::*;
use shadcn_dioxus::{
    Checkbox, CheckedState, Field, FieldContent, FieldDescription, FieldGroup, FieldLabel,
    FieldOrientation, FieldTitle, Label,
};

use crate::components::language_selector::{Language, Translations, use_current_language};

struct CheckboxCopy {
    accept_terms: &'static str,
    accept_terms_desc: &'static str,
    enable_notifications: &'static str,
    enable_notifications_desc: &'static str,
}

const TRANSLATIONS: Translations<CheckboxCopy> = Translations {
    en: CheckboxCopy {
        accept_terms: "Accept terms and conditions",
        accept_terms_desc: "By clicking this checkbox, you agree to the terms.",
        enable_notifications: "Enable notifications",
        enable_notifications_desc: "You can enable or disable notifications at any time.",
    },
    ar: CheckboxCopy {
        accept_terms: "قبول الشروط والأحكام",
        accept_terms_desc: "بالنقر على هذا المربع، فإنك توافق على الشروط.",
        enable_notifications: "تفعيل الإشعارات",
        enable_notifications_desc: "يمكنك تفعيل أو إلغاء تفعيل الإشعارات في أي وقت.",
    },
    he: CheckboxCopy {
        accept_terms: "קבל תנאים והגבלות",
        accept_terms_desc: "על ידי לחיצה על תיבת הסימון הזו, אתה מסכים לתנאים.",
        enable_notifications: "הפעל התראות",
        enable_notifications_desc: "אתה יכול להפעיל או להשבית התראות בכל עת.",
    },
};

#[component]
pub fn CheckboxRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let t = TRANSLATIONS.get(lang);

    rsx! {
        FieldGroup { class: "max-w-sm", "dir": lang.dir_str(),
            Field { orientation: FieldOrientation::Horizontal,
                Checkbox { id: "terms-checkbox-rtl", name: "terms-checkbox-rtl" }
                Label { r#for: "terms-checkbox-rtl", "{t.accept_terms}" }
            }
            Field { orientation: FieldOrientation::Horizontal,
                Checkbox {
                    id: "terms-checkbox-2-rtl",
                    name: "terms-checkbox-2-rtl",
                    default_checked: CheckedState::Checked,
                }
                FieldContent {
                    FieldLabel { r#for: "terms-checkbox-2-rtl", "{t.accept_terms}" }
                    FieldDescription { "{t.accept_terms_desc}" }
                }
            }
            Field { orientation: FieldOrientation::Horizontal, disabled: true,
                Checkbox {
                    id: "toggle-checkbox-rtl",
                    name: "toggle-checkbox-rtl",
                    disabled: true,
                }
                FieldLabel { r#for: "toggle-checkbox-rtl", "{t.enable_notifications}" }
            }
            FieldLabel { has_field: true,
                Field { orientation: FieldOrientation::Horizontal,
                    Checkbox {
                        id: "toggle-checkbox-2-rtl",
                        name: "toggle-checkbox-2-rtl",
                    }
                    FieldContent {
                        FieldTitle { "{t.enable_notifications}" }
                        FieldDescription { "{t.enable_notifications_desc}" }
                    }
                }
            }
        }
    }
}
