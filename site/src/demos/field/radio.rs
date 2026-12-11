use dioxus::prelude::*;
use shadcn_dioxus::{
    Field, FieldDescription, FieldLabel, FieldLegend, FieldLegendVariant, FieldOrientation,
    FieldSet, RadioGroup, RadioGroupItem,
};

#[component]
pub fn FieldRadio() -> Element {
    rsx! {
        FieldSet {
            class: "w-full max-w-xs",
            FieldLegend {
                variant: FieldLegendVariant::Label,
                "Subscription Plan"
            }
            FieldDescription { "Yearly and lifetime plans offer significant savings." }
            RadioGroup {
                default_value: "monthly",
                Field {
                    orientation: FieldOrientation::Horizontal,
                    RadioGroupItem { value: "monthly", id: "plan-monthly" }
                    FieldLabel {
                        r#for: "plan-monthly",
                        class: "font-normal",
                        "Monthly ($9.99/month)"
                    }
                }
                Field {
                    orientation: FieldOrientation::Horizontal,
                    RadioGroupItem { value: "yearly", id: "plan-yearly" }
                    FieldLabel {
                        r#for: "plan-yearly",
                        class: "font-normal",
                        "Yearly ($99.99/year)"
                    }
                }
                Field {
                    orientation: FieldOrientation::Horizontal,
                    RadioGroupItem { value: "lifetime", id: "plan-lifetime" }
                    FieldLabel {
                        r#for: "plan-lifetime",
                        class: "font-normal",
                        "Lifetime ($299.99)"
                    }
                }
            }
        }
    }
}
