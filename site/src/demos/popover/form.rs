use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonVariant, Field, FieldGroup, FieldLabel, FieldOrientation, Input, Popover,
    PopoverAlign, PopoverContent, PopoverDescription, PopoverHeader, PopoverTitle, PopoverTrigger,
};

#[component]
pub fn PopoverForm() -> Element {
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
                            "Open Popover"
                        }
                    }
                }),
            }
            PopoverContent { class: "w-64", align: PopoverAlign::Start,
                PopoverHeader {
                    PopoverTitle { "Dimensions" }
                    PopoverDescription { "Set the dimensions for the layer." }
                }
                FieldGroup { class: "gap-4",
                    Field { orientation: FieldOrientation::Horizontal,
                        FieldLabel { r#for: "popover-form-width", class: "w-1/2", "Width" }
                        Input {
                            id: "popover-form-width",
                            value: "{width}",
                            oninput: move |evt: FormEvent| width.set(evt.value()),
                        }
                    }
                    Field { orientation: FieldOrientation::Horizontal,
                        FieldLabel { r#for: "popover-form-height", class: "w-1/2", "Height" }
                        Input {
                            id: "popover-form-height",
                            value: "{height}",
                            oninput: move |evt: FormEvent| height.set(evt.value()),
                        }
                    }
                }
            }
        }
    }
}
