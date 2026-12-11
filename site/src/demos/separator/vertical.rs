use dioxus::prelude::*;
use shadcn_dioxus::{Separator, SeparatorOrientation};

#[component]
pub fn SeparatorVertical() -> Element {
    rsx! {
        div { class: "flex h-5 items-center gap-4 text-sm",
            div { "Blog" }
            Separator { orientation: SeparatorOrientation::Vertical }
            div { "Docs" }
            Separator { orientation: SeparatorOrientation::Vertical }
            div { "Source" }
        }
    }
}
