use dioxus::prelude::*;
use shadcn_dioxus::{NativeSelect, NativeSelectOption};

#[component]
pub fn NativeSelectDisabled() -> Element {
    rsx! {
        NativeSelect { disabled: true, "aria-label": "Disabled fruit select",
            NativeSelectOption { value: "", "Disabled" }
            NativeSelectOption { value: "apple", "Apple" }
            NativeSelectOption { value: "banana", "Banana" }
            NativeSelectOption { value: "blueberry", "Blueberry" }
        }
    }
}
