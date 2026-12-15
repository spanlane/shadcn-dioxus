use dioxus::prelude::*;
use shadcn_dioxus::NativeSelect;

#[component]
pub fn NativeSelectDisabled() -> Element {
    rsx! {
        NativeSelect::Root { disabled: true, "aria-label": "Disabled fruit select",
            NativeSelect::Option { value: "", "Disabled" }
            NativeSelect::Option { value: "apple", "Apple" }
            NativeSelect::Option { value: "banana", "Banana" }
            NativeSelect::Option { value: "blueberry", "Blueberry" }
        }
    }
}
