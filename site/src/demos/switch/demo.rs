use dioxus::prelude::*;
use shadcn_dioxus::{Label, Switch};

#[component]
pub fn SwitchDemo() -> Element {
    rsx! {
        div {
            class: "flex items-center gap-2",
            Switch { id: "airplane-mode" }
            Label { r#for: "airplane-mode", "Airplane Mode" }
        }
    }
}
