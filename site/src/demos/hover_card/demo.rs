use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonVariant, HoverCard};

#[component]
pub fn HoverCardDemo() -> Element {
    rsx! {
        HoverCard::Root {
            open_delay: 10,
            close_delay: 100,
            HoverCard::Trigger {
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        Button {
                            variant: ButtonVariant::Link,
                            attributes: attrs,
                            "Hover Here"
                        }
                    }
                }),
            }
            HoverCard::Content {
                class: "flex w-64 flex-col gap-0.5",
                div { class: "font-semibold", "@dioxus" }
                div { "Fullstack Rust framework for web, desktop, and mobile apps." }
                div {
                    class: "mt-1 text-xs text-muted-foreground",
                    "Joined December 2021"
                }
            }
        }
    }
}
