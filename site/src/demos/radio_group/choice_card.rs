use dioxus::prelude::*;
use shadcn_dioxus::{Field, FieldOrientation, RadioGroup};

#[component]
pub fn RadioGroupChoiceCard() -> Element {
    rsx! {
        RadioGroup::Root {
            default_value: "plus",
            class: "max-w-sm",
            Field::Label { r#for: "plus-plan", has_field: true,
                Field::Root { orientation: FieldOrientation::Horizontal, has_content: true,
                    Field::Content {
                        Field::Title { "Plus" }
                        Field::Description { "For individuals and small teams." }
                    }
                    RadioGroup::Item { value: "plus", id: "plus-plan" }
                }
            }
            Field::Label { r#for: "pro-plan", has_field: true,
                Field::Root { orientation: FieldOrientation::Horizontal, has_content: true,
                    Field::Content {
                        Field::Title { "Pro" }
                        Field::Description { "For growing businesses." }
                    }
                    RadioGroup::Item { value: "pro", id: "pro-plan" }
                }
            }
            Field::Label { r#for: "enterprise-plan", has_field: true,
                Field::Root { orientation: FieldOrientation::Horizontal, has_content: true,
                    Field::Content {
                        Field::Title { "Enterprise" }
                        Field::Description { "For large teams and enterprises." }
                    }
                    RadioGroup::Item { value: "enterprise", id: "enterprise-plan" }
                }
            }
        }
    }
}
