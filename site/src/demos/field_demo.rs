use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonSize, ButtonVariant, Field, FieldDescription, FieldError, FieldGroup, FieldLabel,
    FieldLegend, FieldLegendVariant, FieldSet, Input,
};

#[component]
pub fn FieldDemo() -> Element {
    let mut show_errors = use_signal(|| true);

    rsx! {
        div {
            class: "flex w-full max-w-sm flex-col gap-4",
            FieldSet {
                FieldLegend {
                    variant: FieldLegendVariant::Legend,
                    "Account Details"
                }
                FieldGroup {
                    Field {
                        invalid: show_errors(),
                        FieldLabel {
                            r#for: "field-demo-email",
                            "Work Email"
                        }
                        Input {
                            id: "field-demo-email",
                            r#type: "email",
                            placeholder: "alex@company.com",
                            "aria-invalid": if show_errors() { "true" } else { "false" },
                        }
                        FieldDescription {
                            "We use this address for security alerts and billing receipts."
                        }
                        if show_errors() {
                            FieldError {
                                errors: vec![
                                    "Email address is required.".to_string(),
                                    "Email address is required.".to_string(),
                                    "Must include a valid domain.".to_string(),
                                ],
                            }
                        }
                    }
                }
            }
            div {
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    on_press: move |_| show_errors.set(!show_errors()),
                    if show_errors() {
                        "Clear validation errors"
                    } else {
                        "Show deduplicated errors"
                    }
                }
            }
        }
    }
}
