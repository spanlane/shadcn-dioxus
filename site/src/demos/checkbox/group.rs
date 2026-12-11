use dioxus::prelude::*;
use shadcn_dioxus::{
    Checkbox, CheckedState, Field, FieldDescription, FieldGroup, FieldLabel, FieldLegend,
    FieldLegendVariant, FieldOrientation, FieldSet,
};

#[component]
pub fn CheckboxGroup() -> Element {
    rsx! {
        FieldSet {
            FieldLegend { variant: FieldLegendVariant::Label,
                "Show these items on the desktop:"
            }
            FieldDescription {
                "Select the items you want to show on the desktop."
            }
            FieldGroup { class: "gap-3",
                Field { orientation: FieldOrientation::Horizontal,
                    Checkbox {
                        id: "finder-hard-disks",
                        name: "finder-hard-disks",
                        default_checked: CheckedState::Checked,
                    }
                    FieldLabel { r#for: "finder-hard-disks", class: "font-normal",
                        "Hard disks"
                    }
                }
                Field { orientation: FieldOrientation::Horizontal,
                    Checkbox {
                        id: "finder-external-disks",
                        name: "finder-external-disks",
                        default_checked: CheckedState::Checked,
                    }
                    FieldLabel { r#for: "finder-external-disks", class: "font-normal",
                        "External disks"
                    }
                }
                Field { orientation: FieldOrientation::Horizontal,
                    Checkbox {
                        id: "finder-removable-media",
                        name: "finder-removable-media",
                    }
                    FieldLabel { r#for: "finder-removable-media", class: "font-normal",
                        "CDs, DVDs, and iPods"
                    }
                }
                Field { orientation: FieldOrientation::Horizontal,
                    Checkbox {
                        id: "finder-connected-servers",
                        name: "finder-connected-servers",
                    }
                    FieldLabel { r#for: "finder-connected-servers", class: "font-normal",
                        "Connected servers"
                    }
                }
            }
        }
    }
}
