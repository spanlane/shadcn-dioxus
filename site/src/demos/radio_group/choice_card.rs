use dioxus::prelude::*;
use shadcn_dioxus::{
    Field, FieldContent, FieldDescription, FieldLabel, FieldOrientation, FieldTitle, RadioGroup,
    RadioGroupItem,
};

#[component]
pub fn RadioGroupChoiceCard() -> Element {
    rsx! {
        RadioGroup {
            default_value: "plus",
            class: "max-w-sm",
            FieldLabel { r#for: "plus-plan", has_field: true,
                Field { orientation: FieldOrientation::Horizontal, has_content: true,
                    FieldContent {
                        FieldTitle { "Plus" }
                        FieldDescription { "For individuals and small teams." }
                    }
                    RadioGroupItem { value: "plus", id: "plus-plan" }
                }
            }
            FieldLabel { r#for: "pro-plan", has_field: true,
                Field { orientation: FieldOrientation::Horizontal, has_content: true,
                    FieldContent {
                        FieldTitle { "Pro" }
                        FieldDescription { "For growing businesses." }
                    }
                    RadioGroupItem { value: "pro", id: "pro-plan" }
                }
            }
            FieldLabel { r#for: "enterprise-plan", has_field: true,
                Field { orientation: FieldOrientation::Horizontal, has_content: true,
                    FieldContent {
                        FieldTitle { "Enterprise" }
                        FieldDescription { "For large teams and enterprises." }
                    }
                    RadioGroupItem { value: "enterprise", id: "enterprise-plan" }
                }
            }
        }
    }
}
