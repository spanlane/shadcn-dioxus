use dioxus::prelude::*;
use shadcn_dioxus::{Field, NativeSelect, NativeSelectSize};

#[component]
pub fn NativeSelectSizes() -> Element {
    rsx! {
        div { class: "flex flex-wrap items-end gap-4",
            Field::Root { class: "w-fit",
                Field::Label { r#for: "native-select-default", "Default" }
                NativeSelect::Root { id: "native-select-default", size: NativeSelectSize::Default,
                    NativeSelect::Option { value: "", "Select status" }
                    NativeSelect::Option { value: "todo", "Todo" }
                    NativeSelect::Option { value: "done", "Done" }
                }
            }
            Field::Root { class: "w-fit",
                Field::Label { r#for: "native-select-sm", "Small" }
                NativeSelect::Root { id: "native-select-sm", size: NativeSelectSize::Sm,
                    NativeSelect::Option { value: "", "Select status" }
                    NativeSelect::Option { value: "todo", "Todo" }
                    NativeSelect::Option { value: "done", "Done" }
                }
            }
        }
    }
}
