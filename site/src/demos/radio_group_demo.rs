use dioxus::prelude::*;
use shadcn_dioxus::{Label, RadioGroup, RadioGroupItem};

#[component]
pub fn RadioGroupDemo() -> Element {
    let mut density = use_signal(|| "comfortable".to_string());

    rsx! {
        div {
            class: "flex flex-col gap-3",
            RadioGroup {
                value: Some(density()),
                on_value_change: move |next| density.set(next),
                class: "grid gap-3",
                div {
                    class: "flex items-center gap-2",
                    RadioGroupItem {
                        id: "demo-density-default",
                        value: "default",
                    }
                    Label {
                        r#for: "demo-density-default",
                        "Default"
                    }
                }
                div {
                    class: "flex items-center gap-2",
                    RadioGroupItem {
                        id: "demo-density-comfortable",
                        value: "comfortable",
                    }
                    Label {
                        r#for: "demo-density-comfortable",
                        "Comfortable"
                    }
                }
                div {
                    class: "flex items-center gap-2",
                    RadioGroupItem {
                        id: "demo-density-compact",
                        value: "compact",
                    }
                    Label {
                        r#for: "demo-density-compact",
                        "Compact"
                    }
                }
            }
            p {
                class: "text-xs text-muted-foreground",
                "Selected density: {density}"
            }
        }
    }
}
