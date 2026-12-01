use dioxus::prelude::*;
use shadcn_dioxus::{Separator, SeparatorOrientation};

#[component]
pub fn SeparatorDemo() -> Element {
    rsx! {
        div {
            class: "w-full max-w-sm",
            div {
                class: "space-y-1",
                h4 {
                    class: "text-sm leading-none font-medium",
                    "shadcn-dioxus"
                }
                p {
                    class: "text-sm text-muted-foreground",
                    "Accessible, styled UI primitives for Dioxus."
                }
            }
            Separator { class: "my-4" }
            div {
                class: "flex h-5 items-center space-x-4 text-sm",
                span { "Docs" }
                Separator { orientation: SeparatorOrientation::Vertical }
                span { "Components" }
                Separator { orientation: SeparatorOrientation::Vertical }
                span { "Registry" }
            }
        }
    }
}
