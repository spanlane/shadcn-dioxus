use dioxus::prelude::*;
use shadcn_dioxus::{
    Field, FieldContent, FieldDescription, FieldGroup, FieldLabel, FieldLegend, FieldLegendVariant,
    FieldOrientation, FieldSet, FieldTitle, RadioGroup, RadioGroupItem,
};

#[component]
pub fn FieldChoiceCard() -> Element {
    rsx! {
        FieldGroup {
            class: "w-full max-w-xs",
            FieldSet {
                FieldLegend {
                    variant: FieldLegendVariant::Label,
                    "Compute Environment"
                }
                FieldDescription { "Select the compute environment for your cluster." }
                RadioGroup {
                    default_value: "kubernetes",
                    FieldLabel {
                        r#for: "compute-kubernetes",
                        has_field: true,
                        Field {
                            orientation: FieldOrientation::Horizontal,
                            has_content: true,
                            FieldContent {
                                FieldTitle { "Kubernetes" }
                                FieldDescription { "Run GPU workloads on a K8s cluster." }
                            }
                            RadioGroupItem {
                                value: "kubernetes",
                                id: "compute-kubernetes",
                            }
                        }
                    }
                    FieldLabel {
                        r#for: "compute-vm",
                        has_field: true,
                        Field {
                            orientation: FieldOrientation::Horizontal,
                            has_content: true,
                            FieldContent {
                                FieldTitle { "Virtual Machine" }
                                FieldDescription { "Access a cluster to run GPU workloads." }
                            }
                            RadioGroupItem {
                                value: "vm",
                                id: "compute-vm",
                            }
                        }
                    }
                }
            }
        }
    }
}
