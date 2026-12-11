use dioxus::prelude::*;
use shadcn_dioxus::{
    Field, FieldDescription, FieldLabel, FieldLegend, FieldLegendVariant, FieldOrientation,
    FieldSet, RadioGroup, RadioGroupItem,
};

#[component]
pub fn RadioGroupInvalid() -> Element {
    rsx! {
        FieldSet { class: "w-full max-w-xs",
            FieldLegend { variant: FieldLegendVariant::Label, "Notification Preferences" }
            FieldDescription {
                "Choose how you want to receive notifications."
            }
            RadioGroup { default_value: "email", invalid: Some(true),
                Field { orientation: FieldOrientation::Horizontal, invalid: true,
                    RadioGroupItem { value: "email", id: "invalid-email" }
                    FieldLabel { r#for: "invalid-email", class: "font-normal",
                        "Email only"
                    }
                }
                Field { orientation: FieldOrientation::Horizontal, invalid: true,
                    RadioGroupItem { value: "sms", id: "invalid-sms" }
                    FieldLabel { r#for: "invalid-sms", class: "font-normal",
                        "SMS only"
                    }
                }
                Field { orientation: FieldOrientation::Horizontal, invalid: true,
                    RadioGroupItem { value: "both", id: "invalid-both" }
                    FieldLabel { r#for: "invalid-both", class: "font-normal",
                        "Both Email & SMS"
                    }
                }
            }
        }
    }
}
