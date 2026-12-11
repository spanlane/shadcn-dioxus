use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonType, ButtonVariant, Checkbox, CheckedState, Field, FieldDescription, FieldGroup,
    FieldLabel, FieldLegend, FieldOrientation, FieldSeparator, FieldSet, Input, Select,
    SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue, Textarea,
};

#[component]
pub fn FieldDemo() -> Element {
    rsx! {
        div {
            class: "w-full max-w-md",
            form {
                onsubmit: move |evt: FormEvent| evt.prevent_default(),
                FieldGroup {
                    FieldSet {
                        FieldLegend { "Payment Method" }
                        FieldDescription { "All transactions are secure and encrypted" }
                        FieldGroup {
                            Field {
                                FieldLabel {
                                    r#for: "checkout-card-name",
                                    "Name on Card"
                                }
                                Input {
                                    id: "checkout-card-name",
                                    placeholder: "Evil Rabbit",
                                    required: true,
                                }
                            }
                            Field {
                                FieldLabel {
                                    r#for: "checkout-card-number",
                                    "Card Number"
                                }
                                Input {
                                    id: "checkout-card-number",
                                    placeholder: "1234 5678 9012 3456",
                                    required: true,
                                }
                                FieldDescription { "Enter your 16-digit card number" }
                            }
                            div {
                                class: "grid grid-cols-3 gap-4",
                                Field {
                                    FieldLabel {
                                        r#for: "checkout-exp-month",
                                        "Month"
                                    }
                                    Select {
                                        SelectTrigger {
                                            id: "checkout-exp-month",
                                            class: "w-full",
                                            SelectValue { placeholder: "MM" }
                                        }
                                        SelectContent {
                                            SelectGroup {
                                                for m in ["01", "02", "03", "04", "05", "06", "07", "08", "09", "10", "11", "12"] {
                                                    SelectItem { key: "{m}", value: "{m}", "{m}" }
                                                }
                                            }
                                        }
                                    }
                                }
                                Field {
                                    FieldLabel {
                                        r#for: "checkout-exp-year",
                                        "Year"
                                    }
                                    Select {
                                        SelectTrigger {
                                            id: "checkout-exp-year",
                                            class: "w-full",
                                            SelectValue { placeholder: "YYYY" }
                                        }
                                        SelectContent {
                                            SelectGroup {
                                                for y in ["2024", "2025", "2026", "2027", "2028", "2029"] {
                                                    SelectItem { key: "{y}", value: "{y}", "{y}" }
                                                }
                                            }
                                        }
                                    }
                                }
                                Field {
                                    FieldLabel {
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
                    FieldSeparator {}
                    FieldSet {
                        FieldLegend { "Billing Address" }
                        FieldDescription {
                            "The billing address associated with your payment method"
                        }
                        FieldGroup {
                            Field {
                                orientation: FieldOrientation::Horizontal,
                                Checkbox {
                                    id: "checkout-same-as-shipping",
                                    default_checked: CheckedState::Checked,
                                }
                                FieldLabel {
                                    r#for: "checkout-same-as-shipping",
                                    class: "font-normal",
                                    "Same as shipping address"
                                }
                            }
                        }
                    }
                    FieldSet {
                        FieldGroup {
                            Field {
                                FieldLabel {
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
                    Field {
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
