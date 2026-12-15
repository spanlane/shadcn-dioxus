use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonType, ButtonVariant, Field, FieldOrientation, Input, Select, SelectItemData,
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
            Field::Group {
                Field::Root {
                    Field::Label { r#for: "input-form-name", "Name" }
                    Input {
                        id: "input-form-name",
                        r#type: "text",
                        placeholder: "Evil Rabbit",
                        required: true,
                    }
                }
                Field::Root {
                    Field::Label { r#for: "input-form-email", "Email" }
                    Input {
                        id: "input-form-email",
                        r#type: "email",
                        placeholder: "john@example.com",
                    }
                    Field::Description { "We'll never share your email with anyone." }
                }
                div {
                    class: "grid grid-cols-2 gap-4",
                    Field::Root {
                        Field::Label { r#for: "input-form-phone", "Phone" }
                        Input {
                            id: "input-form-phone",
                            r#type: "tel",
                            placeholder: "+1 (555) 123-4567",
                        }
                    }
                    Field::Root {
                        Field::Label { r#for: "input-form-country", "Country" }
                        Select::Root {
                            items: Some(countries),
                            default_value: "us",
                            Select::Trigger {
                                id: "input-form-country",
                                class: "w-full",
                                Select::Value {}
                            }
                            Select::Content {
                                Select::Item { value: "us", "United States" }
                                Select::Item { value: "uk", "United Kingdom" }
                                Select::Item { value: "ca", "Canada" }
                            }
                        }
                    }
                }
                Field::Root {
                    Field::Label { r#for: "input-form-address", "Address" }
                    Input {
                        id: "input-form-address",
                        r#type: "text",
                        placeholder: "123 Main St",
                    }
                }
                Field::Root {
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
