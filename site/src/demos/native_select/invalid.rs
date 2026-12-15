use dioxus::prelude::*;
use shadcn_dioxus::NativeSelect;

#[component]
pub fn NativeSelectInvalid() -> Element {
    rsx! {
        NativeSelect::Root { "aria-invalid": "true", "aria-label": "Invalid fruit select",
            NativeSelect::Option { value: "", "Error state" }
            NativeSelect::Option { value: "apple", "Apple" }
            NativeSelect::Option { value: "banana", "Banana" }
            NativeSelect::Option { value: "blueberry", "Blueberry" }
        }
    }
}
