use dioxus::prelude::*;
use shadcn_dioxus::NativeSelect;

#[component]
pub fn NativeSelectDemo() -> Element {
    rsx! {
        NativeSelect::Root { "aria-label": "Select status",
            NativeSelect::Option { value: "", "Select status" }
            NativeSelect::Option { value: "todo", "Todo" }
            NativeSelect::Option { value: "in-progress", "In Progress" }
            NativeSelect::Option { value: "done", "Done" }
            NativeSelect::Option { value: "cancelled", "Cancelled" }
        }
    }
}
