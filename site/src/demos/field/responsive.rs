use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonType, ButtonVariant, Field, FieldContent, FieldDescription, FieldGroup,
    FieldLabel, FieldLegend, FieldOrientation, FieldSet, Input,
};

#[component]
pub fn FieldResponsive() -> Element {
    rsx! {
        div {
            class: "w-full max-w-lg",
            form {
                onsubmit: move |evt: FormEvent| evt.prevent_default(),
                FieldSet {
                    FieldLegend { "Profile" }
                    FieldDescription { "Fill in your profile information." }
                    FieldGroup {
                        Field {
                            orientation: FieldOrientation::Responsive,
                            has_content: true,
                            FieldContent {
                                FieldLabel { r#for: "field-resp-name", "Name" }
                                FieldDescription {
                                    "Provide your full name for identification"
                                }
                            }
                            Input {
                                id: "field-resp-name",
                                placeholder: "Evil Rabbit",
                                required: true,
                            }
                        }
                        Field {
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
