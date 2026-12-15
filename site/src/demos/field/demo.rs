use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonType, ButtonVariant, Checkbox, CheckedState, Field, FieldOrientation, Input,
    Select, Textarea,
};

#[component]
pub fn FieldDemo() -> Element {
    rsx! {
        div {
            class: "w-full max-w-md",
            form {
                onsubmit: move |evt: FormEvent| evt.prevent_default(),
                Field::Group {
                    Field::Set {
                        Field::Legend { "Payment Method" }
                        Field::Description { "All transactions are secure and encrypted" }
                        Field::Group {
                            Field::Root {
                                Field::Label {
                                    r#for: "checkout-card-name",
                                    "Name on Card"
                                }
                                Input {
                                    id: "checkout-card-name",
                                    placeholder: "Evil Rabbit",
                                    required: true,
                                }
                            }
                            Field::Root {
                                Field::Label {
                                    r#for: "checkout-card-number",
                                    "Card Number"
                                }
                                Input {
                                    id: "checkout-card-number",
                                    placeholder: "1234 5678 9012 3456",
                                    required: true,
                                }
                                Field::Description { "Enter your 16-digit card number" }
                            }
                            div {
                                class: "grid grid-cols-3 gap-4",
                                Field::Root {
                                    Field::Label {
                                        r#for: "checkout-exp-month",
                                        "Month"
                                    }
                                    Select::Root {
                                        Select::Trigger {
                                            id: "checkout-exp-month",
                                            class: "w-full",
                                            Select::Value { placeholder: "MM" }
                                        }
                                        Select::Content {
                                            Select::Group {
                                                for m in ["01", "02", "03", "04", "05", "06", "07", "08", "09", "10", "11", "12"] {
                                                    Select::Item { key: "{m}", value: "{m}", "{m}" }
                                                }
                                            }
                                        }
                                    }
                                }
                                Field::Root {
                                    Field::Label {
                                        r#for: "checkout-exp-year",
                                        "Year"
                                    }
                                    Select::Root {
                                        Select::Trigger {
                                            id: "checkout-exp-year",
                                            class: "w-full",
                                            Select::Value { placeholder: "YYYY" }
                                        }
                                        Select::Content {
                                            Select::Group {
                                                for y in ["2024", "2025", "2026", "2027", "2028", "2029"] {
                                                    Select::Item { key: "{y}", value: "{y}", "{y}" }
                                                }
                                            }
                                        }
                                    }
                                }
                                Field::Root {
                                    Field::Label {
                                        r#for: "checkout-cvv",
                                        "CVV"
                                    }
                                    Input {
                                        id: "checkout-cvv",
                                        placeholder: "123",
                                        required: true,
                                    }
                                }
                            }
                        }
                    }
                    Field::Separator {}
                    Field::Set {
                        Field::Legend { "Billing Address" }
                        Field::Description {
                            "The billing address associated with your payment method"
                        }
                        Field::Group {
                            Field::Root {
                                orientation: FieldOrientation::Horizontal,
                                Checkbox {
                                    id: "checkout-same-as-shipping",
                                    default_checked: CheckedState::Checked,
                                }
                                Field::Label {
                                    r#for: "checkout-same-as-shipping",
                                    class: "font-normal",
                                    "Same as shipping address"
                                }
                            }
                        }
                    }
                    Field::Set {
                        Field::Group {
                            Field::Root {
                                Field::Label {
                                    r#for: "checkout-comments",
                                    "Comments"
                                }
                                Textarea {
                                    id: "checkout-comments",
                                    placeholder: "Add any additional comments",
                                    class: "resize-none",
                                }
                            }
                        }
                    }
                    Field::Root {
                        orientation: FieldOrientation::Horizontal,
                        Button { r#type: ButtonType::Submit, "Submit" }
                        Button {
                            variant: ButtonVariant::Outline,
                            r#type: ButtonType::Button,
                            "Cancel"
                        }
                    }
                }
            }
        }
    }
}
