use dioxus::prelude::*;
use shadcn_dioxus::{Field, FieldOrientation, Switch};

#[component]
pub fn SwitchChoiceCard() -> Element {
    rsx! {
        Field::Group {
            class: "w-full max-w-sm",
            Field::Label {
                r#for: "switch-share",
                has_field: true,
                Field::Root {
                    orientation: FieldOrientation::Horizontal,
                    has_content: true,
                    Field::Content {
                        Field::Title { "Share across devices" }
                        Field::Description {
                            "Focus is shared across devices, and turns off when you leave the app."
                        }
                    }
                    Switch { id: "switch-share" }
                }
            }
            Field::Label {
                r#for: "switch-notifications",
                has_field: true,
                Field::Root {
                    orientation: FieldOrientation::Horizontal,
                    has_content: true,
                    Field::Content {
                        Field::Title { "Enable notifications" }
                        Field::Description {
                            "Receive notifications when focus mode is enabled or disabled."
                        }
                    }
                    Switch { id: "switch-notifications", default_checked: true }
                }
            }
        }
    }
}
