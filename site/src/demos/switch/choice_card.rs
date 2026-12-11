use dioxus::prelude::*;
use shadcn_dioxus::{
    Field, FieldContent, FieldDescription, FieldGroup, FieldLabel, FieldOrientation, FieldTitle,
    Switch,
};

#[component]
pub fn SwitchChoiceCard() -> Element {
    rsx! {
        FieldGroup {
            class: "w-full max-w-sm",
            FieldLabel {
                r#for: "switch-share",
                has_field: true,
                Field {
                    orientation: FieldOrientation::Horizontal,
                    has_content: true,
                    FieldContent {
                        FieldTitle { "Share across devices" }
                        FieldDescription {
                            "Focus is shared across devices, and turns off when you leave the app."
                        }
                    }
                    Switch { id: "switch-share" }
                }
            }
            FieldLabel {
                r#for: "switch-notifications",
                has_field: true,
                Field {
                    orientation: FieldOrientation::Horizontal,
                    has_content: true,
                    FieldContent {
                        FieldTitle { "Enable notifications" }
                        FieldDescription {
                            "Receive notifications when focus mode is enabled or disabled."
                        }
                    }
                    Switch { id: "switch-notifications", default_checked: true }
                }
            }
        }
    }
}
