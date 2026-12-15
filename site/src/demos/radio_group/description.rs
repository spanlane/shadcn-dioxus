use dioxus::prelude::*;
use shadcn_dioxus::{Field, FieldOrientation, RadioGroup};

#[component]
pub fn RadioGroupDescription() -> Element {
    rsx! {
        RadioGroup::Root {
            default_value: "comfortable",
            class: "w-fit",
            Field::Root { orientation: FieldOrientation::Horizontal, has_content: true,
                RadioGroup::Item { value: "default", id: "desc-r1" }
                Field::Content {
                    Field::Label { r#for: "desc-r1", "Default" }
                    Field::Description { "Standard spacing for most use cases." }
                }
            }
            Field::Root { orientation: FieldOrientation::Horizontal, has_content: true,
                RadioGroup::Item { value: "comfortable", id: "desc-r2" }
                Field::Content {
                    Field::Label { r#for: "desc-r2", "Comfortable" }
                    Field::Description { "More space between elements." }
                }
            }
            Field::Root { orientation: FieldOrientation::Horizontal, has_content: true,
                RadioGroup::Item { value: "compact", id: "desc-r3" }
                Field::Content {
                    Field::Label { r#for: "desc-r3", "Compact" }
                    Field::Description { "Minimal spacing for dense layouts." }
                }
            }
        }
    }
}
