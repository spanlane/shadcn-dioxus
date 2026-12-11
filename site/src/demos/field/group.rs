use dioxus::prelude::*;
use shadcn_dioxus::{
    Checkbox, CheckedState, Field, FieldDescription, FieldGroup, FieldLabel, FieldOrientation,
    FieldSeparator, FieldSet,
};

#[component]
pub fn FieldGroupExample() -> Element {
    rsx! {
        FieldGroup {
            class: "w-full max-w-xs",
            FieldSet {
                FieldLabel { "Responses" }
                FieldDescription {
                    "Get notified when long-running requests finish, like research or image generation."
                }
                FieldGroup {
                    "data-slot": "checkbox-group",
                    Field {
                        orientation: FieldOrientation::Horizontal,
                        Checkbox {
                            id: "field-group-push",
                            default_checked: CheckedState::Checked,
                            disabled: true,
                        }
                        FieldLabel {
                            r#for: "field-group-push",
                            class: "font-normal",
                            "Push notifications"
                        }
                    }
                }
            }
            FieldSeparator {}
            FieldSet {
                FieldLabel { "Tasks" }
                FieldDescription {
                    "Get notified when tasks you've created have updates. "
                    a { href: "#", "Manage tasks" }
                }
                FieldGroup {
                    "data-slot": "checkbox-group",
                    Field {
                        orientation: FieldOrientation::Horizontal,
                        Checkbox { id: "field-group-push-tasks" }
                        FieldLabel {
                            r#for: "field-group-push-tasks",
                            class: "font-normal",
                            "Push notifications"
                        }
                    }
                    Field {
                        orientation: FieldOrientation::Horizontal,
                        Checkbox { id: "field-group-email-tasks" }
                        FieldLabel {
                            r#for: "field-group-email-tasks",
                            class: "font-normal",
                            "Email notifications"
                        }
                    }
                }
            }
        }
    }
}
