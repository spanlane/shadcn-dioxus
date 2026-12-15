use dioxus::prelude::*;
use shadcn_dioxus::Progress;

#[component]
pub fn ProgressDemo() -> Element {
    rsx! {
        Progress {
            value: Some(66.0),
            class: "w-[60%]",
        }
    }
}
