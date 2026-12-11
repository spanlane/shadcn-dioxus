use dioxus::prelude::*;
use shadcn_dioxus::{
    Field, FieldContent, FieldDescription, FieldLabel, FieldOrientation, RadioGroup, RadioGroupItem,
};

#[component]
pub fn RadioGroupDescription() -> Element {
    rsx! {
        RadioGroup {
            default_value: "comfortable",
            class: "w-fit",
            Field { orientation: FieldOrientation::Horizontal, has_content: true,
                RadioGroupItem { value: "default", id: "desc-r1" }
                FieldContent {
                    FieldLabel { r#for: "desc-r1", "Default" }
                    FieldDescription { "Standard spacing for most use cases." }
                }
            }
            Field { orientation: FieldOrientation::Horizontal, has_content: true,
                RadioGroupItem { value: "comfortable", id: "desc-r2" }
                FieldContent {
                    FieldLabel { r#for: "desc-r2", "Comfortable" }
                    FieldDescription { "More space between elements." }
                }
            }
            Field { orientation: FieldOrientation::Horizontal, has_content: true,
                RadioGroupItem { value: "compact", id: "desc-r3" }
                FieldContent {
                    FieldLabel { r#for: "desc-r3", "Compact" }
                    FieldDescription { "Minimal spacing for dense layouts." }
                }
            }
        }
    }
}
