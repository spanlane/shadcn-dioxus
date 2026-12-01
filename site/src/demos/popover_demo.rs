use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonVariant, Input, Label, Popover, PopoverContent, PopoverDescription,
    PopoverHeader, PopoverTitle, PopoverTrigger,
};

#[component]
pub fn PopoverDemo() -> Element {
    let mut width = use_signal(|| "100%".to_string());
    let mut height = use_signal(|| "25px".to_string());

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
            PopoverContent {
                class: "w-80",
                div {
                    class: "grid gap-4",
                    PopoverHeader {
                        PopoverTitle { "Dimensions" }
                        PopoverDescription {
                            "Set the dimensions for the layer."
                        }
                    }
                    div {
                        class: "grid gap-2",
                        div {
                            class: "grid grid-cols-3 items-center gap-4",
                            Label { r#for: "popover-width", "Width" }
                            Input {
                                id: "popover-width",
                                class: "col-span-2 h-8",
                                value: "{width}",
                                oninput: move |evt: FormEvent| width.set(evt.value()),
                            }
                        }
                        div {
                            class: "grid grid-cols-3 items-center gap-4",
                            Label { r#for: "popover-height", "Height" }
                            Input {
                                id: "popover-height",
                                class: "col-span-2 h-8",
                                value: "{height}",
                                oninput: move |evt: FormEvent| height.set(evt.value()),
                            }
                        }
                    }
                }
            }
        }
    }
}
