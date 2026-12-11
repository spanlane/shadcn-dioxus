use dioxus::prelude::*;
use dioxus_icons::lucide::Globe;
use shadcn_dioxus::{
    Combobox, ComboboxCollection, ComboboxContent, ComboboxEmpty, ComboboxGroup, ComboboxInput,
    ComboboxItem, ComboboxItemData, ComboboxLabel, ComboboxList, InputGroupAddon,
    InputGroupAddonAlign,
};

const TIMEZONE_GROUPS: &[(&str, &[&str])] = &[
    (
        "Americas",
        &[
            "(GMT-5) New York",
            "(GMT-8) Los Angeles",
            "(GMT-6) Chicago",
            "(GMT-5) Toronto",
        ],
    ),
    (
        "Europe",
        &[
            "(GMT+0) London",
            "(GMT+1) Paris",
            "(GMT+1) Berlin",
            "(GMT+1) Amsterdam",
        ],
    ),
    (
        "Asia/Pacific",
        &[
            "(GMT+9) Tokyo",
            "(GMT+9) Seoul",
            "(GMT+8) Singapore",
            "(GMT+11) Sydney",
        ],
    ),
];

#[component]
pub fn ComboboxInputGroup() -> Element {
    let items: Vec<ComboboxItemData> = TIMEZONE_GROUPS
        .iter()
        .flat_map(|(_, zones)| zones.iter().copied())
        .map(ComboboxItemData::from_value)
        .collect();

    rsx! {
        Combobox { items: items,
            ComboboxInput { placeholder: "Select a timezone",
                InputGroupAddon { align: InputGroupAddonAlign::InlineStart,
                    Globe { class: "size-4", "aria-hidden": "true" }
                }
            }
            ComboboxContent { align_offset: -28.0, class: "w-60",
                ComboboxEmpty { "No timezones found." }
                ComboboxList {
                    for (region, zones) in TIMEZONE_GROUPS {
                        ComboboxGroup { key: "{region}",
                            ComboboxLabel { "{region}" }
                            ComboboxCollection {
                                for zone in *zones {
                                    ComboboxItem { key: "{zone}", value: *zone, label: *zone,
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
