use dioxus::prelude::*;
use dioxus_icons::lucide::ChevronDown;
use shadcn_dioxus::{Button, ButtonVariant, Combobox, ComboboxItemData};

const COUNTRIES: &[(&str, &str)] = &[
    ("argentina", "Argentina"),
    ("australia", "Australia"),
    ("brazil", "Brazil"),
    ("canada", "Canada"),
    ("france", "France"),
    ("germany", "Germany"),
    ("japan", "Japan"),
    ("south-korea", "South Korea"),
    ("united-kingdom", "United Kingdom"),
    ("united-states", "United States"),
];

#[component]
pub fn ComboboxPopup() -> Element {
    let items: Vec<ComboboxItemData> = COUNTRIES
        .iter()
        .map(|(val, label)| ComboboxItemData::new(*val, *label, false))
        .collect();

    rsx! {
        Combobox::Root {
            items: items,
            default_value: "argentina",
            Combobox::Trigger {
                child: Callback::new(|attrs: Vec<Attribute>| {
                    rsx! {
                        Button {
                            variant: ButtonVariant::Outline,
                            class: "w-64 justify-between font-normal",
                            attributes: attrs,
                            Combobox::Value { placeholder: "Select country" }
                            ChevronDown { class: "size-4 text-muted-foreground", "aria-hidden": "true" }
                        }
                    }
                }),
            }
            Combobox::Content { class: "w-64",
                Combobox::Input {
                    show_trigger: false,
                    placeholder: "Search",
                }
                Combobox::Empty { "No items found." }
                Combobox::List {
                    for (val, label) in COUNTRIES {
                        Combobox::Item { key: "{val}", value: *val, label: *label,
                            "{label}"
                        }
                    }
                }
            }
        }
    }
}
