use dioxus::prelude::*;
use shadcn_dioxus::{Field, Select};

#[component]
pub fn FieldSelect() -> Element {
    rsx! {
        Field::Root {
            class: "w-full max-w-xs",
            Field::Label { "Department" }
            Select::Root {
                Select::Trigger {
                    class: "w-full",
                    Select::Value { placeholder: "Choose department" }
                }
                Select::Content {
                    Select::Group {
                        Select::Item { value: "engineering", "Engineering" }
                        Select::Item { value: "design", "Design" }
                        Select::Item { value: "marketing", "Marketing" }
                        Select::Item { value: "sales", "Sales" }
                        Select::Item { value: "support", "Customer Support" }
                        Select::Item { value: "hr", "Human Resources" }
                        Select::Item { value: "finance", "Finance" }
                        Select::Item { value: "operations", "Operations" }
                    }
                }
            }
            Field::Description { "Select your department or area of work." }
        }
    }
}
