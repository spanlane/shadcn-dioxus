use dioxus::prelude::*;
use shadcn_dioxus::{
    Checkbox, CheckedState, Field, FieldContent, FieldDescription, FieldGroup, FieldLabel,
    FieldLegend, FieldLegendVariant, FieldOrientation, FieldSeparator, FieldSet,
};

#[component]
pub fn FieldCheckbox() -> Element {
    rsx! {
        FieldGroup {
            class: "w-full max-w-xs",
            FieldSet {
                FieldLegend {
                    variant: FieldLegendVariant::Label,
                    "Show these items on the desktop"
                }
                FieldDescription { "Select the items you want to show on the desktop." }
                FieldGroup {
                    class: "gap-3",
                    Field {
                        orientation: FieldOrientation::Horizontal,
                        Checkbox {
                            id: "finder-pref-hard-disks",
                            default_checked: CheckedState::Checked,
                        }
                        FieldLabel {
                            r#for: "finder-pref-hard-disks",
                            class: "font-normal",
                            "Hard disks"
                        }
                    }
                    Field {
                        orientation: FieldOrientation::Horizontal,
                        Checkbox { id: "finder-pref-external-disks" }
                        FieldLabel {
                            r#for: "finder-pref-external-disks",
                            class: "font-normal",
                            "External disks"
                        }
                    }
                    Field {
                        orientation: FieldOrientation::Horizontal,
                        Checkbox { id: "finder-pref-cds-dvds" }
                        FieldLabel {
                            r#for: "finder-pref-cds-dvds",
                            class: "font-normal",
                            "CDs, DVDs, and removable media"
                        }
                    }
                    Field {
                        orientation: FieldOrientation::Horizontal,
                        Checkbox { id: "finder-pref-connected-servers" }
                        FieldLabel {
                            r#for: "finder-pref-connected-servers",
                            class: "font-normal",
                            "Connected servers"
                        }
                    }
                }
            }
            FieldSeparator {}
            Field {
                orientation: FieldOrientation::Horizontal,
                has_content: true,
                Checkbox {
                    id: "finder-pref-sync-folders",
                    default_checked: CheckedState::Checked,
                }
                FieldContent {
                    FieldLabel {
                        r#for: "finder-pref-sync-folders",
                        "Sync Desktop & Documents folders"
                    }
                    FieldDescription {
                        "Your Desktop & Documents folders are synced with cloud storage so you can access them from other devices."
                    }
                }
            }
        }
    }
}
