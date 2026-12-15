use dioxus::prelude::*;
use shadcn_dioxus::{Combobox, ComboboxItemData, Item, ItemSize};

struct Country {
    code: &'static str,
    value: &'static str,
    label: &'static str,
    continent: &'static str,
}

const COUNTRIES: &[Country] = &[
    Country {
        code: "ar",
        value: "argentina",
        label: "Argentina",
        continent: "South America",
    },
    Country {
        code: "au",
        value: "australia",
        label: "Australia",
        continent: "Oceania",
    },
    Country {
        code: "br",
        value: "brazil",
        label: "Brazil",
        continent: "South America",
    },
    Country {
        code: "ca",
        value: "canada",
        label: "Canada",
        continent: "North America",
    },
    Country {
        code: "fr",
        value: "france",
        label: "France",
        continent: "Europe",
    },
    Country {
        code: "de",
        value: "germany",
        label: "Germany",
        continent: "Europe",
    },
    Country {
        code: "jp",
        value: "japan",
        label: "Japan",
        continent: "Asia",
    },
    Country {
        code: "kr",
        value: "south-korea",
        label: "South Korea",
        continent: "Asia",
    },
    Country {
        code: "gb",
        value: "united-kingdom",
        label: "United Kingdom",
        continent: "Europe",
    },
    Country {
        code: "us",
        value: "united-states",
        label: "United States",
        continent: "North America",
    },
];

#[component]
pub fn ComboboxCustomItems() -> Element {
    let items: Vec<ComboboxItemData> = COUNTRIES
        .iter()
        .map(|c| ComboboxItemData::new(c.value, c.label, false))
        .collect();

    rsx! {
        Combobox::Root { items: items,
            Combobox::Input { placeholder: "Search countries..." }
            Combobox::Content {
                Combobox::Empty { "No countries found." }
                Combobox::List {
                    for country in COUNTRIES {
                        Combobox::Item {
                            key: "{country.code}",
                            value: country.value,
                            label: country.label,
                            Item::Root { size: ItemSize::Xs, class: "p-0",
                                Item::Content {
                                    Item::Title { class: "whitespace-nowrap", "{country.label}" }
                                    Item::Description { "{country.continent} ({country.code})" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
