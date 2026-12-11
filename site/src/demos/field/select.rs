use dioxus::prelude::*;
use shadcn_dioxus::{
    Field, FieldDescription, FieldLabel, Select, SelectContent, SelectGroup, SelectItem,
    SelectTrigger, SelectValue,
};

#[component]
pub fn FieldSelect() -> Element {
    rsx! {
        Field {
            class: "w-full max-w-xs",
            FieldLabel { "Department" }
            Select {
                SelectTrigger {
                    class: "w-full",
                    SelectValue { placeholder: "Choose department" }
                }
                SelectContent {
                    SelectGroup {
                        SelectItem { value: "engineering", "Engineering" }
                        SelectItem { value: "design", "Design" }
                        SelectItem { value: "marketing", "Marketing" }
                        SelectItem { value: "sales", "Sales" }
                        SelectItem { value: "support", "Customer Support" }
                        SelectItem { value: "hr", "Human Resources" }
                        SelectItem { value: "finance", "Finance" }
                        SelectItem { value: "operations", "Operations" }
                    }
                }
            }
            FieldDescription { "Select your department or area of work." }
        }
    }
}
