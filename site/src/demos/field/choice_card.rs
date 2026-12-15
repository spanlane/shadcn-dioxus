use dioxus::prelude::*;
use shadcn_dioxus::{Field, FieldLegendVariant, FieldOrientation, RadioGroup};

#[component]
pub fn FieldChoiceCard() -> Element {
    rsx! {
        Field::Group {
            class: "w-full max-w-xs",
            Field::Set {
                Field::Legend {
                    variant: FieldLegendVariant::Label,
                    "Compute Environment"
                }
                Field::Description { "Select the compute environment for your cluster." }
                RadioGroup::Root {
                    default_value: "kubernetes",
                    Field::Label {
                        r#for: "compute-kubernetes",
                        has_field: true,
                        Field::Root {
                            orientation: FieldOrientation::Horizontal,
                            has_content: true,
                            Field::Content {
                                Field::Title { "Kubernetes" }
                                Field::Description { "Run GPU workloads on a K8s cluster." }
                            }
                            RadioGroup::Item {
                                value: "kubernetes",
                                id: "compute-kubernetes",
                            }
                        }
                    }
                    Field::Label {
                        r#for: "compute-vm",
                        has_field: true,
                        Field::Root {
                            orientation: FieldOrientation::Horizontal,
                            has_content: true,
                            Field::Content {
                                Field::Title { "Virtual Machine" }
                                Field::Description { "Access a cluster to run GPU workloads." }
                            }
                            RadioGroup::Item {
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
