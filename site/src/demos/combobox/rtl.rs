use dioxus::prelude::*;
use shadcn_dioxus::{
    Combobox, ComboboxAutoHighlight, ComboboxItemData, ComboboxMode, Field, use_combobox_anchor,
};

use crate::components::language_selector::{Language, Translations, use_current_language};

struct ComboboxCopy {
    label: &'static str,
    placeholder: &'static str,
    empty: &'static str,
    items: [(&'static str, &'static str); 6],
}

const TRANSLATIONS: Translations<ComboboxCopy> = Translations {
    en: ComboboxCopy {
        label: "Categories",
        placeholder: "Add categories",
        empty: "No categories found.",
        items: [
            ("technology", "Technology"),
            ("design", "Design"),
            ("business", "Business"),
            ("marketing", "Marketing"),
            ("education", "Education"),
            ("health", "Health"),
        ],
    },
    ar: ComboboxCopy {
        label: "الفئات",
        placeholder: "أضف فئات",
        empty: "لم يتم العثور على فئات.",
        items: [
            ("technology", "التكنولوجيا"),
            ("design", "التصميم"),
            ("business", "الأعمال"),
            ("marketing", "التسويق"),
            ("education", "التعليم"),
            ("health", "الصحة"),
        ],
    },
    he: ComboboxCopy {
        label: "קטגוריות",
        placeholder: "הוסף קטגוריות",
        empty: "לא נמצאו קטגוריות.",
        items: [
            ("technology", "טכנולוגיה"),
            ("design", "עיצוב"),
            ("business", "עסקים"),
            ("marketing", "שיווק"),
            ("education", "חינוך"),
            ("health", "בריאות"),
        ],
    },
};

#[component]
pub fn ComboboxRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let t = TRANSLATIONS.get(lang);
    let mut selected = use_signal(|| vec!["technology".to_string(), "design".to_string()]);
    let anchor = use_combobox_anchor();

    let items: Vec<ComboboxItemData> = t
        .items
        .iter()
        .map(|(val, label)| ComboboxItemData::new(*val, *label, false))
        .collect();

    let label_for = |val: &str| -> String {
        t.items
            .iter()
            .find_map(|(k, l)| (*k == val).then_some(*l))
            .unwrap_or(val)
            .to_string()
    };

    rsx! {
        Field::Root { class: "mx-auto w-full max-w-xs", "dir": lang.dir_str(),
            Field::Label { "{t.label}" }
            Combobox::Root {
                mode: ComboboxMode::Multiple,
                auto_highlight: ComboboxAutoHighlight::InputChange,
                items: items,
                values: Some(selected()),
                on_values_change: move |next: Vec<String>| selected.set(next),
                Combobox::Chips { anchor: Some(anchor.clone()),
                    for val in selected() {
                        Combobox::Chip { key: "{val}", value: val.clone(),
                            "{label_for(&val)}"
                        }
                    }
                    Combobox::ChipsInput { placeholder: "{t.placeholder}" }
                }
                Combobox::Content { anchor: Some(anchor), "dir": lang.dir_str(),
                    Combobox::Empty { "{t.empty}" }
                    Combobox::List {
                        for (val, label) in t.items {
                            Combobox::Item { key: "{val}", value: val, label: label,
                                "{label}"
                            }
                        }
                    }
                }
            }
        }
    }
}
