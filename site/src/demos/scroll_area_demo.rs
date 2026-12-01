use dioxus::prelude::*;
use shadcn_dioxus::{ScrollArea, ScrollAreaType, Separator};

#[component]
pub fn ScrollAreaDemo() -> Element {
    let tags: Vec<String> = (1..=25)
        .rev()
        .map(|i| format!("v1.2.0-beta.{i}"))
        .collect();

    rsx! {
        ScrollArea {
            r#type: ScrollAreaType::Auto,
            class: "h-72 w-56 rounded-md border",
            div {
                class: "p-4",
                h4 {
                    class: "mb-4 text-sm font-medium leading-none",
                    "Tags"
                }
                for tag in tags {
                    div {
                        key: "{tag}",
                        div {
                            class: "text-sm",
                            "{tag}"
                        }
                        Separator { class: "my-2" }
                    }
                }
            }
        }
    }
}
