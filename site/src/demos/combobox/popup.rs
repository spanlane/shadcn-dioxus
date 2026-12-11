use dioxus::prelude::*;
use dioxus_icons::lucide::ChevronDown;
use shadcn_dioxus::{
    Button, ButtonVariant, Combobox, ComboboxContent, ComboboxEmpty, ComboboxInput, ComboboxItem,
    ComboboxItemData, ComboboxList, ComboboxTrigger, ComboboxValue,
};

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
        Combobox {
            items: items,
            default_value: "argentina",
            ComboboxTrigger {
                child: Callback::new(|attrs: Vec<Attribute>| {
                    rsx! {
                        Button {
                            variant: ButtonVariant::Outline,
                            class: "w-64 justify-between font-normal",
                            attributes: attrs,
                            ComboboxValue { placeholder: "Select country" }
                            ChevronDown { class: "size-4 text-muted-foreground", "aria-hidden": "true" }
                        }
                    }
                }),
            }
            ComboboxContent { class: "w-64",
                ComboboxInput {
                    show_trigger: false,
                    placeholder: "Search",
                }
                ComboboxEmpty { "No items found." }
                ComboboxList {
                    for (val, label) in COUNTRIES {
                        ComboboxItem { key: "{val}", value: *val, label: *label,
                            "{label}"
                        }
                    }
                }
            }
        }
    }
}
