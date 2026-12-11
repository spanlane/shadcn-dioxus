use dioxus::prelude::*;
use shadcn_dioxus::{
    Combobox, ComboboxContent, ComboboxEmpty, ComboboxInput, ComboboxItem, ComboboxItemData,
    ComboboxList, Item, ItemContent, ItemDescription, ItemSize, ItemTitle,
};

struct Country {
    code: &'static str,
    value: &'static str,
    label: &'static str,
    continent: &'static str,
}

const COUNTRIES: &[Country] = &[
    Country { code: "ar", value: "argentina", label: "Argentina", continent: "South America" },
    Country { code: "au", value: "australia", label: "Australia", continent: "Oceania" },
    Country { code: "br", value: "brazil", label: "Brazil", continent: "South America" },
    Country { code: "ca", value: "canada", label: "Canada", continent: "North America" },
    Country { code: "fr", value: "france", label: "France", continent: "Europe" },
    Country { code: "de", value: "germany", label: "Germany", continent: "Europe" },
    Country { code: "jp", value: "japan", label: "Japan", continent: "Asia" },
    Country { code: "kr", value: "south-korea", label: "South Korea", continent: "Asia" },
    Country { code: "gb", value: "united-kingdom", label: "United Kingdom", continent: "Europe" },
    Country { code: "us", value: "united-states", label: "United States", continent: "North America" },
];

#[component]
pub fn ComboboxCustomItems() -> Element {
    let items: Vec<ComboboxItemData> = COUNTRIES
        .iter()
        .map(|c| ComboboxItemData::new(c.value, c.label, false))
        .collect();

    rsx! {
        Combobox { items: items,
            ComboboxInput { placeholder: "Search countries..." }
            ComboboxContent {
                ComboboxEmpty { "No countries found." }
                ComboboxList {
                    for country in COUNTRIES {
                        ComboboxItem {
                            key: "{country.code}",
                            value: country.value,
                            label: country.label,
                            Item { size: ItemSize::Xs, class: "p-0",
                                ItemContent {
                                    ItemTitle { class: "whitespace-nowrap", "{country.label}" }
                                    ItemDescription { "{country.continent} ({country.code})" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
