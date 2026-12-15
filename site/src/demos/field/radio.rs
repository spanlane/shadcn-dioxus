use dioxus::prelude::*;
use shadcn_dioxus::{Field, FieldLegendVariant, FieldOrientation, RadioGroup};

#[component]
pub fn FieldRadio() -> Element {
    rsx! {
        Field::Set {
            class: "w-full max-w-xs",
            Field::Legend {
                variant: FieldLegendVariant::Label,
                "Subscription Plan"
            }
            Field::Description { "Yearly and lifetime plans offer significant savings." }
            RadioGroup::Root {
                default_value: "monthly",
                Field::Root {
                    orientation: FieldOrientation::Horizontal,
                    RadioGroup::Item { value: "monthly", id: "plan-monthly" }
                    Field::Label {
                        r#for: "plan-monthly",
                        class: "font-normal",
                        "Monthly ($9.99/month)"
                    }
                }
                Field::Root {
                    orientation: FieldOrientation::Horizontal,
                    RadioGroup::Item { value: "yearly", id: "plan-yearly" }
                    Field::Label {
                        r#for: "plan-yearly",
                        class: "font-normal",
                        "Yearly ($99.99/year)"
                    }
                }
                Field::Root {
                    orientation: FieldOrientation::Horizontal,
                    RadioGroup::Item { value: "lifetime", id: "plan-lifetime" }
                    Field::Label {
                        r#for: "plan-lifetime",
                        class: "font-normal",
                        "Lifetime ($299.99)"
                    }
                }
            }
        }
    }
}
