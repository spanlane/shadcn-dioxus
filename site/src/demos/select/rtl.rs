use dioxus::prelude::*;
use shadcn_dioxus::{
    Select, SelectContent, SelectGroup, SelectItem, SelectItemData, SelectLabel, SelectSeparator,
    SelectTrigger, SelectValue,
};

use crate::components::language_selector::{Language, Translations, use_current_language};

struct SelectCopy {
    select_fruit: &'static str,
    fruits: &'static str,
    apple: &'static str,
    banana: &'static str,
    blueberry: &'static str,
    grapes: &'static str,
    pineapple: &'static str,
    vegetables: &'static str,
    carrot: &'static str,
    broccoli: &'static str,
    spinach: &'static str,
}

const TRANSLATIONS: Translations<SelectCopy> = Translations {
    en: SelectCopy {
        select_fruit: "Select a fruit",
        fruits: "Fruits",
        apple: "Apple",
        banana: "Banana",
        blueberry: "Blueberry",
        grapes: "Grapes",
        pineapple: "Pineapple",
        vegetables: "Vegetables",
        carrot: "Carrot",
        broccoli: "Broccoli",
        spinach: "Spinach",
    },
    ar: SelectCopy {
        select_fruit: "اختر فاكهة",
        fruits: "الفواكه",
        apple: "تفاح",
        banana: "موز",
        blueberry: "توت أزرق",
        grapes: "عنب",
        pineapple: "أناناس",
        vegetables: "الخضروات",
        carrot: "جزر",
        broccoli: "بروكلي",
        spinach: "سبانخ",
    },
    he: SelectCopy {
        select_fruit: "בחר פרי",
        fruits: "פירות",
        apple: "תפוח",
        banana: "בננה",
        blueberry: "אוכמניה",
        grapes: "ענבים",
        pineapple: "אננס",
        vegetables: "ירקות",
        carrot: "גזר",
        broccoli: "ברוקולי",
        spinach: "תרד",
    },
};

#[component]
pub fn SelectRtl() -> Element {
    let lang = use_current_language(Language::Ar);
    let t = TRANSLATIONS.get(lang);
    let dir = lang.dir();
    let dir_str = lang.dir_str();
    let mut selected = use_signal(|| None::<String>);

    let fruits = [
        ("apple", t.apple),
        ("banana", t.banana),
        ("blueberry", t.blueberry),
        ("grapes", t.grapes),
        ("pineapple", t.pineapple),
    ];
    let vegetables = [
        ("carrot", t.carrot),
        ("broccoli", t.broccoli),
        ("spinach", t.spinach),
    ];

    let items: Vec<SelectItemData> = fruits
        .iter()
        .chain(vegetables.iter())
        .map(|(value, label)| SelectItemData::new(*value, *label, false))
        .collect();

    rsx! {
        Select {
            dir: Some(dir),
            items: Some(items),
            value: selected(),
            on_value_change: move |next: Option<String>| selected.set(next),
            SelectTrigger { class: "w-40", "dir": dir_str,
                SelectValue { placeholder: "{t.select_fruit}" }
            }
            SelectContent { "dir": dir_str,
                SelectGroup {
                    SelectLabel { "{t.fruits}" }
                    for (val, label) in fruits {
                        SelectItem { key: "{val}", value: val, "{label}" }
                    }
                }
                SelectSeparator {}
                SelectGroup {
                    SelectLabel { "{t.vegetables}" }
                    for (val, label) in vegetables {
                        SelectItem { key: "{val}", value: val, "{label}" }
                    }
                }
            }
        }
    }
}
