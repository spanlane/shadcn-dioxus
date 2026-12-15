use dioxus::prelude::*;
use shadcn_dioxus::{Checkbox, CheckedState, Field, FieldOrientation};

#[component]
pub fn FieldGroupExample() -> Element {
    rsx! {
        Field::Group {
            class: "w-full max-w-xs",
            Field::Set {
                Field::Label { "Responses" }
                Field::Description {
                    "Get notified when long-running requests finish, like research or image generation."
                }
                Field::Group {
                    "data-slot": "checkbox-group",
                    Field::Root {
                        orientation: FieldOrientation::Horizontal,
                        Checkbox {
                            id: "field-group-push",
                            default_checked: CheckedState::Checked,
                            disabled: true,
                        }
                        Field::Label {
                            r#for: "field-group-push",
                            class: "font-normal",
                            "Push notifications"
                        }
                    }
                }
            }
            Field::Separator {}
            Field::Set {
                Field::Label { "Tasks" }
                Field::Description {
                    "Get notified when tasks you've created have updates. "
                    a { href: "#", "Manage tasks" }
                }
                Field::Group {
                    "data-slot": "checkbox-group",
                    Field::Root {
                        orientation: FieldOrientation::Horizontal,
                        Checkbox { id: "field-group-push-tasks" }
                        Field::Label {
                            r#for: "field-group-push-tasks",
                            class: "font-normal",
                            "Push notifications"
                        }
                    }
                    Field::Root {
                        orientation: FieldOrientation::Horizontal,
                        Checkbox { id: "field-group-email-tasks" }
                        Field::Label {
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
