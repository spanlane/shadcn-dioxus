use dioxus::prelude::*;
use shadcn_dioxus::{Combobox, ComboboxItemData};

const TIMEZONE_GROUPS: &[(&str, &[&str])] = &[
    (
        "Americas",
        &[
            "(GMT-5) New York",
            "(GMT-8) Los Angeles",
            "(GMT-6) Chicago",
            "(GMT-5) Toronto",
            "(GMT-3) Sao Paulo",
        ],
    ),
    (
        "Europe",
        &[
            "(GMT+0) London",
            "(GMT+1) Paris",
            "(GMT+1) Berlin",
            "(GMT+1) Rome",
            "(GMT+1) Amsterdam",
        ],
    ),
    (
        "Asia/Pacific",
        &[
            "(GMT+9) Tokyo",
            "(GMT+9) Seoul",
            "(GMT+8) Singapore",
            "(GMT+4) Dubai",
            "(GMT+11) Sydney",
        ],
    ),
];

#[component]
pub fn ComboboxGroups() -> Element {
    let items: Vec<ComboboxItemData> = TIMEZONE_GROUPS
        .iter()
        .flat_map(|(_, zones)| zones.iter().copied())
        .map(ComboboxItemData::from_value)
        .collect();

    rsx! {
        Combobox::Root { items: items,
            Combobox::Input { placeholder: "Select a timezone" }
            Combobox::Content {
                Combobox::Empty { "No timezones found." }
                Combobox::List {
                    for (idx, (region, zones)) in TIMEZONE_GROUPS.iter().enumerate() {
                        Fragment { key: "{region}",
                            if idx > 0 {
                                Combobox::Separator {}
                            }
                            Combobox::Group {
                                Combobox::Label { "{region}" }
                                Combobox::Collection {
                                    for zone in *zones {
                                        Combobox::Item { key: "{zone}", value: *zone, label: *zone,
                                            "{zone}"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
