use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonType, ButtonVariant, Field, FieldOrientation, Input};

#[component]
pub fn FieldResponsive() -> Element {
    rsx! {
        div {
            class: "w-full max-w-lg",
            form {
                onsubmit: move |evt: FormEvent| evt.prevent_default(),
                Field::Set {
                    Field::Legend { "Profile" }
                    Field::Description { "Fill in your profile information." }
                    Field::Group {
                        Field::Root {
                            orientation: FieldOrientation::Responsive,
                            has_content: true,
                            Field::Content {
                                Field::Label { r#for: "field-resp-name", "Name" }
                                Field::Description {
                                    "Provide your full name for identification"
                                }
                            }
                            Input {
                                id: "field-resp-name",
                                placeholder: "Evil Rabbit",
                                required: true,
                            }
                        }
                        Field::Root {
                            orientation: FieldOrientation::Responsive,
                            Button { r#type: ButtonType::Submit, "Submit" }
                            Button {
                                r#type: ButtonType::Button,
                                variant: ButtonVariant::Outline,
                                "Cancel"
                            }
                        }
                    }
                }
            }
        }
    }
}
