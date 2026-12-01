use dioxus::prelude::*;
use shadcn_dioxus::{
    Avatar, AvatarFallback, Button, ButtonVariant, HoverCard, HoverCardContent, HoverCardTrigger,
};

#[component]
pub fn HoverCardDemo() -> Element {
    rsx! {
        HoverCard {
            open_delay: 200,
            close_delay: 150,
            HoverCardTrigger {
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        Button {
                            variant: ButtonVariant::Link,
                            attributes: attrs,
                            "@dioxus"
                        }
                    }
                }),
            }
            HoverCardContent {
                class: "w-80",
                div {
                    class: "flex justify-between gap-4",
                    Avatar {
                        AvatarFallback { "DX" }
                    }
                    div {
                        class: "space-y-1",
                        h4 {
                            class: "text-sm font-semibold",
                            "@dioxus"
                        }
                        p {
                            class: "text-sm text-muted-foreground",
                            "Fullstack Rust GUI framework for web, desktop, and mobile apps."
                        }
                        p {
                            class: "pt-1 text-xs text-muted-foreground",
                            "Joined December 2021"
                        }
                    }
                }
            }
        }
    }
}
