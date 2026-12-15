use dioxus::prelude::*;
use shadcn_dioxus::{Checkbox, CheckedState, Field, FieldLegendVariant, FieldOrientation};

#[component]
pub fn FieldCheckbox() -> Element {
    rsx! {
        Field::Group {
            class: "w-full max-w-xs",
            Field::Set {
                Field::Legend {
                    variant: FieldLegendVariant::Label,
                    "Show these items on the desktop"
                }
                Field::Description { "Select the items you want to show on the desktop." }
                Field::Group {
                    class: "gap-3",
                    Field::Root {
                        orientation: FieldOrientation::Horizontal,
                        Checkbox {
                            id: "finder-pref-hard-disks",
                            default_checked: CheckedState::Checked,
                        }
                        Field::Label {
                            r#for: "finder-pref-hard-disks",
                            class: "font-normal",
                            "Hard disks"
                        }
                    }
                    Field::Root {
                        orientation: FieldOrientation::Horizontal,
                        Checkbox { id: "finder-pref-external-disks" }
                        Field::Label {
                            r#for: "finder-pref-external-disks",
                            class: "font-normal",
                            "External disks"
                        }
                    }
                    Field::Root {
                        orientation: FieldOrientation::Horizontal,
                        Checkbox { id: "finder-pref-cds-dvds" }
                        Field::Label {
                            r#for: "finder-pref-cds-dvds",
                            class: "font-normal",
                            "CDs, DVDs, and removable media"
                        }
                    }
                    Field::Root {
                        orientation: FieldOrientation::Horizontal,
                        Checkbox { id: "finder-pref-connected-servers" }
                        Field::Label {
                            r#for: "finder-pref-connected-servers",
                            class: "font-normal",
                            "Connected servers"
                        }
                    }
                }
            }
            Field::Separator {}
            Field::Root {
                orientation: FieldOrientation::Horizontal,
                has_content: true,
                Checkbox {
                    id: "finder-pref-sync-folders",
                    default_checked: CheckedState::Checked,
                }
                Field::Content {
                    Field::Label {
                        r#for: "finder-pref-sync-folders",
                        "Sync Desktop & Documents folders"
                    }
                    Field::Description {
                        "Your Desktop & Documents folders are synced with cloud storage so you can access them from other devices."
                    }
                }
            }
        }
    }
}
