use dioxus::prelude::*;
use shadcn_dioxus::{Field, FieldLegendVariant, FieldOrientation, RadioGroup};

#[component]
pub fn RadioGroupInvalid() -> Element {
    rsx! {
        Field::Set { class: "w-full max-w-xs",
            Field::Legend { variant: FieldLegendVariant::Label, "Notification Preferences" }
            Field::Description {
                "Choose how you want to receive notifications."
            }
            RadioGroup::Root { default_value: "email", invalid: Some(true),
                Field::Root { orientation: FieldOrientation::Horizontal, invalid: true,
                    RadioGroup::Item { value: "email", id: "invalid-email" }
                    Field::Label { r#for: "invalid-email", class: "font-normal",
                        "Email only"
                    }
                }
                Field::Root { orientation: FieldOrientation::Horizontal, invalid: true,
                    RadioGroup::Item { value: "sms", id: "invalid-sms" }
                    Field::Label { r#for: "invalid-sms", class: "font-normal",
                        "SMS only"
                    }
                }
                Field::Root { orientation: FieldOrientation::Horizontal, invalid: true,
                    RadioGroup::Item { value: "both", id: "invalid-both" }
                    Field::Label { r#for: "invalid-both", class: "font-normal",
                        "Both Email & SMS"
                    }
                }
            }
        }
    }
}
