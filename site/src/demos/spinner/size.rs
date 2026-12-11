use dioxus::prelude::*;
use shadcn_dioxus::Spinner;

#[component]
pub fn SpinnerSize() -> Element {
    rsx! {
        div {
            class: "flex items-center gap-6",
            Spinner { class: "size-3" }
            Spinner { class: "size-4" }
            Spinner { class: "size-6" }
            Spinner { class: "size-8" }
        }
    }
}
