use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonSize, ButtonVariant, Card, CardAction, CardContent, CardDescription, CardFooter,
    CardHeader, CardTitle, Input, Label,
};

#[component]
pub fn CardDemo() -> Element {
    rsx! {
        Card {
            class: "w-full max-w-sm",
            has_footer: true,
            CardHeader {
                has_action: true,
                has_description: true,
                CardTitle { "Create project" }
                CardDescription { "Deploy your new Dioxus application in one click." }
                CardAction {
                    Button {
                        variant: ButtonVariant::Link,
                        size: ButtonSize::Sm,
                        "Docs"
                    }
                }
            }
            CardContent {
                div {
                    class: "grid gap-3",
                    div {
                        class: "grid gap-1.5",
                        Label {
                            r#for: "card-project-name",
                            "Project name"
                        }
                        Input {
                            id: "card-project-name",
                            placeholder: "my-dioxus-app",
                        }
                    }
                }
            }
            CardFooter {
                class: "justify-between gap-2",
                Button {
                    variant: ButtonVariant::Outline,
                    "Cancel"
                }
                Button {
                    variant: ButtonVariant::Default,
                    "Deploy"
                }
            }
        }
    }
}
