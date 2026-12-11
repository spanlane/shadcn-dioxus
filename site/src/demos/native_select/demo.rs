use dioxus::prelude::*;
use shadcn_dioxus::{NativeSelect, NativeSelectOption};

#[component]
pub fn NativeSelectDemo() -> Element {
    rsx! {
        NativeSelect { "aria-label": "Select status",
            NativeSelectOption { value: "", "Select status" }
            NativeSelectOption { value: "todo", "Todo" }
            NativeSelectOption { value: "in-progress", "In Progress" }
            NativeSelectOption { value: "done", "Done" }
            NativeSelectOption { value: "cancelled", "Cancelled" }
        }
    }
}
