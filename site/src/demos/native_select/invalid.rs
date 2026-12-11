use dioxus::prelude::*;
use shadcn_dioxus::{NativeSelect, NativeSelectOption};

#[component]
pub fn NativeSelectInvalid() -> Element {
    rsx! {
        NativeSelect { "aria-invalid": "true", "aria-label": "Invalid fruit select",
            NativeSelectOption { value: "", "Error state" }
            NativeSelectOption { value: "apple", "Apple" }
            NativeSelectOption { value: "banana", "Banana" }
            NativeSelectOption { value: "blueberry", "Blueberry" }
        }
    }
}
