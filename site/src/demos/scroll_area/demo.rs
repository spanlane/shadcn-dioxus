use dioxus::prelude::*;
use shadcn_dioxus::{ScrollArea, Separator};

#[component]
pub fn ScrollAreaDemo() -> Element {
    let tags: Vec<String> = (1..=50)
        .rev()
        .map(|i| format!("v1.2.0-beta.{i}"))
        .collect();

    rsx! {
        ScrollArea { class: "h-72 w-48 rounded-md border",
            div { class: "p-4",
                h4 { class: "mb-4 text-sm leading-none font-medium", "Tags" }
                for tag in tags {
                    div { key: "{tag}",
                        div { class: "text-sm", "{tag}" }
                        Separator { class: "my-2" }
                    }
                }
            }
        }
    }
}
