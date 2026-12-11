use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonVariant, Input, Label, Popover, PopoverContent, PopoverTrigger};

#[component]
pub fn PopoverDemo() -> Element {
    let mut width = use_signal(|| "100%".to_string());
    let mut max_width = use_signal(|| "300px".to_string());
    let mut height = use_signal(|| "25px".to_string());
    let mut max_height = use_signal(|| "none".to_string());

    rsx! {
        Popover {
            PopoverTrigger {
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        Button {
                            variant: ButtonVariant::Outline,
                            attributes: attrs,
                            "Open popover"
                        }
                    }
                }),
            }
            PopoverContent { class: "w-80",
                div { class: "grid gap-4",
                    div { class: "space-y-2",
                        h4 { class: "leading-none font-medium", "Dimensions" }
                        p { class: "text-sm text-muted-foreground",
                            "Set the dimensions for the layer."
                        }
                    }
                    div { class: "grid gap-2",
                        div { class: "grid grid-cols-3 items-center gap-4",
                            Label { r#for: "popover-width", "Width" }
                            Input {
                                id: "popover-width",
                                class: "col-span-2 h-8",
                                value: "{width}",
                                oninput: move |evt: FormEvent| width.set(evt.value()),
                            }
                        }
                        div { class: "grid grid-cols-3 items-center gap-4",
                            Label { r#for: "popover-max-width", "Max. width" }
                            Input {
                                id: "popover-max-width",
                                class: "col-span-2 h-8",
                                value: "{max_width}",
                                oninput: move |evt: FormEvent| max_width.set(evt.value()),
                            }
                        }
                        div { class: "grid grid-cols-3 items-center gap-4",
                            Label { r#for: "popover-height", "Height" }
                            Input {
                                id: "popover-height",
                                class: "col-span-2 h-8",
                                value: "{height}",
                                oninput: move |evt: FormEvent| height.set(evt.value()),
                            }
                        }
                        div { class: "grid grid-cols-3 items-center gap-4",
                            Label { r#for: "popover-max-height", "Max. height" }
                            Input {
                                id: "popover-max-height",
                                class: "col-span-2 h-8",
                                value: "{max_height}",
                                oninput: move |evt: FormEvent| max_height.set(evt.value()),
                            }
                        }
                    }
                }
            }
        }
    }
}
