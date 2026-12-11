use dioxus::prelude::*;
use shadcn_dioxus::{
    Select, SelectContent, SelectGroup, SelectItem, SelectLabel, SelectTrigger, SelectValue,
};

#[component]
pub fn SelectScrollable() -> Element {
    rsx! {
        Select {
            SelectTrigger { class: "w-full max-w-64",
                SelectValue { placeholder: "Select a timezone" }
            }
            SelectContent {
                SelectGroup {
                    SelectLabel { "North America" }
                    SelectItem { value: "est", "Eastern Standard Time" }
                    SelectItem { value: "cst", "Central Standard Time" }
                    SelectItem { value: "mst", "Mountain Standard Time" }
                    SelectItem { value: "pst", "Pacific Standard Time" }
                    SelectItem { value: "akst", "Alaska Standard Time" }
                    SelectItem { value: "hst", "Hawaii Standard Time" }
                }
                SelectGroup {
                    SelectLabel { "Europe & Africa" }
                    SelectItem { value: "gmt", "Greenwich Mean Time" }
                    SelectItem { value: "cet", "Central European Time" }
                    SelectItem { value: "eet", "Eastern European Time" }
                    SelectItem { value: "west", "Western European Summer Time" }
                    SelectItem { value: "cat", "Central Africa Time" }
                    SelectItem { value: "eat", "East Africa Time" }
                }
                SelectGroup {
                    SelectLabel { "Asia" }
                    SelectItem { value: "msk", "Moscow Time" }
                    SelectItem { value: "ist", "India Standard Time" }
                    SelectItem { value: "cst_china", "China Standard Time" }
                    SelectItem { value: "jst", "Japan Standard Time" }
                    SelectItem { value: "kst", "Korea Standard Time" }
                    SelectItem { value: "ist_indonesia", "Indonesia Central Standard Time" }
                }
                SelectGroup {
                    SelectLabel { "Australia & Pacific" }
                    SelectItem { value: "awst", "Australian Western Standard Time" }
                    SelectItem { value: "acst", "Australian Central Standard Time" }
                    SelectItem { value: "aest", "Australian Eastern Standard Time" }
                    SelectItem { value: "nzst", "New Zealand Standard Time" }
                    SelectItem { value: "fjt", "Fiji Time" }
                }
                SelectGroup {
                    SelectLabel { "South America" }
                    SelectItem { value: "art", "Argentina Time" }
                    SelectItem { value: "bot", "Bolivia Time" }
                    SelectItem { value: "brt", "Brasilia Time" }
                    SelectItem { value: "clt", "Chile Standard Time" }
                }
            }
        }
    }
}
