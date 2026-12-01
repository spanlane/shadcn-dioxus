use dioxus::prelude::*;
use shadcn_dioxus::{
    Label, NativeSelect, NativeSelectOptGroup, NativeSelectOption, NativeSelectSize,
};

#[component]
pub fn NativeSelectDemo() -> Element {
    rsx! {
        div {
            class: "flex flex-col gap-4",
            div {
                class: "grid gap-1.5",
                Label {
                    r#for: "native-select-fruit",
                    "Favorite food"
                }
                NativeSelect {
                    id: "native-select-fruit",
                    size: NativeSelectSize::Default,
                    NativeSelectOption { value: "", "Select an item" }
                    NativeSelectOptGroup {
                        label: "Fruits",
                        NativeSelectOption { value: "apple", "Apple" }
                        NativeSelectOption { value: "banana", "Banana" }
                        NativeSelectOption { value: "blueberry", "Blueberry" }
                    }
                    NativeSelectOptGroup {
                        label: "Vegetables",
                        NativeSelectOption { value: "carrot", "Carrot" }
                        NativeSelectOption { value: "broccoli", "Broccoli" }
                    }
                }
            }
            div {
                class: "flex flex-wrap items-center gap-3",
                NativeSelect {
                    size: NativeSelectSize::Sm,
                    NativeSelectOption { value: "sm", "Compact (sm)" }
                    NativeSelectOption { value: "md", "Standard" }
                }
                NativeSelect {
                    disabled: true,
                    NativeSelectOption { value: "disabled", "Disabled" }
                }
            }
        }
    }
}
