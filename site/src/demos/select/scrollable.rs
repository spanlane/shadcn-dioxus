use dioxus::prelude::*;
use shadcn_dioxus::Select;

#[component]
pub fn SelectScrollable() -> Element {
    rsx! {
        Select::Root {
            Select::Trigger { class: "w-full max-w-64",
                Select::Value { placeholder: "Select a timezone" }
            }
            Select::Content {
                Select::Group {
                    Select::Label { "North America" }
                    Select::Item { value: "est", "Eastern Standard Time" }
                    Select::Item { value: "cst", "Central Standard Time" }
                    Select::Item { value: "mst", "Mountain Standard Time" }
                    Select::Item { value: "pst", "Pacific Standard Time" }
                    Select::Item { value: "akst", "Alaska Standard Time" }
                    Select::Item { value: "hst", "Hawaii Standard Time" }
                }
                Select::Group {
                    Select::Label { "Europe & Africa" }
                    Select::Item { value: "gmt", "Greenwich Mean Time" }
                    Select::Item { value: "cet", "Central European Time" }
                    Select::Item { value: "eet", "Eastern European Time" }
                    Select::Item { value: "west", "Western European Summer Time" }
                    Select::Item { value: "cat", "Central Africa Time" }
                    Select::Item { value: "eat", "East Africa Time" }
                }
                Select::Group {
                    Select::Label { "Asia" }
                    Select::Item { value: "msk", "Moscow Time" }
                    Select::Item { value: "ist", "India Standard Time" }
                    Select::Item { value: "cst_china", "China Standard Time" }
                    Select::Item { value: "jst", "Japan Standard Time" }
                    Select::Item { value: "kst", "Korea Standard Time" }
                    Select::Item { value: "ist_indonesia", "Indonesia Central Standard Time" }
                }
                Select::Group {
                    Select::Label { "Australia & Pacific" }
                    Select::Item { value: "awst", "Australian Western Standard Time" }
                    Select::Item { value: "acst", "Australian Central Standard Time" }
                    Select::Item { value: "aest", "Australian Eastern Standard Time" }
                    Select::Item { value: "nzst", "New Zealand Standard Time" }
                    Select::Item { value: "fjt", "Fiji Time" }
                }
                Select::Group {
                    Select::Label { "South America" }
                    Select::Item { value: "art", "Argentina Time" }
                    Select::Item { value: "bot", "Bolivia Time" }
                    Select::Item { value: "brt", "Brasilia Time" }
                    Select::Item { value: "clt", "Chile Standard Time" }
                }
            }
        }
    }
}
