use dioxus::prelude::*;
use shadcn_dioxus::{Field, FieldLabel, NativeSelect, NativeSelectOption, NativeSelectSize};

#[component]
pub fn NativeSelectSizes() -> Element {
    rsx! {
        div { class: "flex flex-wrap items-end gap-4",
            Field { class: "w-fit",
                FieldLabel { r#for: "native-select-default", "Default" }
                NativeSelect { id: "native-select-default", size: NativeSelectSize::Default,
                    NativeSelectOption { value: "", "Select status" }
                    NativeSelectOption { value: "todo", "Todo" }
                    NativeSelectOption { value: "done", "Done" }
                }
            }
            Field { class: "w-fit",
                FieldLabel { r#for: "native-select-sm", "Small" }
                NativeSelect { id: "native-select-sm", size: NativeSelectSize::Sm,
                    NativeSelectOption { value: "", "Select status" }
                    NativeSelectOption { value: "todo", "Todo" }
                    NativeSelectOption { value: "done", "Done" }
                }
            }
        }
    }
}
