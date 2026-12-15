use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonVariant, Field, FieldOrientation, Input, Popover, PopoverAlign};

#[component]
pub fn PopoverForm() -> Element {
    let mut width = use_signal(|| "100%".to_string());
    let mut height = use_signal(|| "25px".to_string());

    rsx! {
        Popover::Root {
            Popover::Trigger {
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
            Popover::Content { class: "w-64", align: PopoverAlign::Start,
                Popover::Header {
                    Popover::Title { "Dimensions" }
                    Popover::Description { "Set the dimensions for the layer." }
                }
                Field::Group { class: "gap-4",
                    Field::Root { orientation: FieldOrientation::Horizontal,
                        Field::Label { r#for: "popover-form-width", class: "w-1/2", "Width" }
                        Input {
                            id: "popover-form-width",
                            value: "{width}",
                            oninput: move |evt: FormEvent| width.set(evt.value()),
                        }
                    }
                    Field::Root { orientation: FieldOrientation::Horizontal,
                        Field::Label { r#for: "popover-form-height", class: "w-1/2", "Height" }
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
