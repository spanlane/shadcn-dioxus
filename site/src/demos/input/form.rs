use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonType, ButtonVariant, Field, FieldDescription, FieldGroup, FieldLabel,
    FieldOrientation, Input, Select, SelectContent, SelectItem, SelectItemData, SelectTrigger,
    SelectValue,
};

#[component]
pub fn InputForm() -> Element {
    let countries = vec![
        SelectItemData::new("us", "United States", false),
        SelectItemData::new("uk", "United Kingdom", false),
        SelectItemData::new("ca", "Canada", false),
    ];

    rsx! {
        form {
            class: "w-full max-w-sm",
            onsubmit: move |evt: FormEvent| evt.prevent_default(),
            FieldGroup {
                Field {
                    FieldLabel { r#for: "input-form-name", "Name" }
                    Input {
                        id: "input-form-name",
                        r#type: "text",
                        placeholder: "Evil Rabbit",
                        required: true,
                    }
                }
                Field {
                    FieldLabel { r#for: "input-form-email", "Email" }
                    Input {
                        id: "input-form-email",
                        r#type: "email",
                        placeholder: "john@example.com",
                    }
                    FieldDescription { "We'll never share your email with anyone." }
                }
                div {
                    class: "grid grid-cols-2 gap-4",
                    Field {
                        FieldLabel { r#for: "input-form-phone", "Phone" }
                        Input {
                            id: "input-form-phone",
                            r#type: "tel",
                            placeholder: "+1 (555) 123-4567",
                        }
                    }
                    Field {
                        FieldLabel { r#for: "input-form-country", "Country" }
                        Select {
                            items: Some(countries),
                            default_value: "us",
                            SelectTrigger {
                                id: "input-form-country",
                                class: "w-full",
                                SelectValue {}
                            }
                            SelectContent {
                                SelectItem { value: "us", "United States" }
                                SelectItem { value: "uk", "United Kingdom" }
                                SelectItem { value: "ca", "Canada" }
                            }
                        }
                    }
                }
                Field {
                    FieldLabel { r#for: "input-form-address", "Address" }
                    Input {
                        id: "input-form-address",
                        r#type: "text",
                        placeholder: "123 Main St",
                    }
                }
                Field {
                    orientation: FieldOrientation::Horizontal,
                    Button {
                        r#type: ButtonType::Button,
                        variant: ButtonVariant::Outline,
                        "Cancel"
                    }
                    Button { r#type: ButtonType::Submit, "Submit" }
                }
            }
        }
    }
}
