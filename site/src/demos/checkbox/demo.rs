use dioxus::prelude::*;
use shadcn_dioxus::{Checkbox, CheckedState, Field, FieldOrientation, Label};

#[component]
pub fn CheckboxDemo() -> Element {
    rsx! {
        Field::Group { class: "max-w-sm",
            Field::Root { orientation: FieldOrientation::Horizontal,
                Checkbox { id: "terms-checkbox", name: "terms-checkbox" }
                Label { r#for: "terms-checkbox", "Accept terms and conditions" }
            }
            Field::Root { orientation: FieldOrientation::Horizontal,
                Checkbox {
                    id: "terms-checkbox-2",
                    name: "terms-checkbox-2",
                    default_checked: CheckedState::Checked,
                }
                Field::Content {
                    Field::Label { r#for: "terms-checkbox-2", "Accept terms and conditions" }
                    Field::Description {
                        "By clicking this checkbox, you agree to the terms."
                    }
                }
            }
            Field::Root { orientation: FieldOrientation::Horizontal, disabled: true,
                Checkbox {
                    id: "toggle-checkbox",
                    name: "toggle-checkbox",
                    disabled: true,
                }
                Field::Label { r#for: "toggle-checkbox", "Enable notifications" }
            }
            Field::Label { has_field: true,
                Field::Root { orientation: FieldOrientation::Horizontal,
                    Checkbox { id: "toggle-checkbox-2", name: "toggle-checkbox-2" }
                    Field::Content {
                        Field::Title { "Enable notifications" }
                        Field::Description {
                            "You can enable or disable notifications at any time."
                        }
                    }
                }
            }
        }
    }
}
