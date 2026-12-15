use dioxus::prelude::*;
use shadcn_dioxus::icons::{Bold, Italic, Save, Underline};
use shadcn_dioxus::{Toolbar, ToolbarToggleGroupMode};

use crate::components::language_selector::{Language, Translations, use_current_language};

struct Strings {
    toolbar_label: &'static str,
    bold: &'static str,
    italic: &'static str,
    underline: &'static str,
    start: &'static str,
    center: &'static str,
    end: &'static str,
    save: &'static str,
}

const TRANSLATIONS: Translations<Strings> = Translations {
    en: Strings {
        toolbar_label: "Text formatting",
        bold: "Toggle bold",
        italic: "Toggle italic",
        underline: "Toggle underline",
        start: "Start",
        center: "Center",
        end: "End",
        save: "Save",
    },
    ar: Strings {
        toolbar_label: "تنسيق النص",
        bold: "تبديل الخط العريض",
        italic: "تبديل الخط المائل",
        underline: "تبديل التسطير",
        start: "بداية",
        center: "وسط",
        end: "نهاية",
        save: "حفظ",
    },
    he: Strings {
        toolbar_label: "עיצוב טקסט",
        bold: "החלף הדגשה",
        italic: "החלף נטייה",
        underline: "החלף קו תחתון",
        start: "התחלה",
        center: "מרכז",
        end: "סוף",
        save: "שמור",
    },
};

#[component]
pub fn ToolbarRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let t = TRANSLATIONS.get(lang);

    rsx! {
        Toolbar::Root {
            dir: Some(lang.dir()),
            "aria-label": t.toolbar_label,
            Toolbar::ToggleGroup {
                r#type: ToolbarToggleGroupMode::Multiple,
                default_values: Some(vec!["bold".to_string()]),
                Toolbar::ToggleItem {
                    value: "bold",
                    "aria-label": t.bold,
                    Bold {}
                }
                Toolbar::ToggleItem {
                    value: "italic",
                    "aria-label": t.italic,
                    Italic {}
                }
                Toolbar::ToggleItem {
                    value: "underline",
                    "aria-label": t.underline,
                    Underline {}
                }
            }
            Toolbar::Separator {}
            Toolbar::ToggleGroup {
                r#type: ToolbarToggleGroupMode::Single,
                default_value: "start",
                Toolbar::ToggleItem { value: "start", "aria-label": t.start, "{t.start}" }
                Toolbar::ToggleItem { value: "center", "aria-label": t.center, "{t.center}" }
                Toolbar::ToggleItem { value: "end", "aria-label": t.end, "{t.end}" }
            }
            Toolbar::Separator {}
            Toolbar::Button {
                Save {}
                "{t.save}"
            }
        }
    }
}
