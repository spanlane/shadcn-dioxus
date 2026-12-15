use dioxus::prelude::*;
use shadcn_dioxus::{Checkbox, CheckedState, Field, FieldLegendVariant, FieldOrientation};

#[component]
pub fn CheckboxGroup() -> Element {
    rsx! {
        Field::Set {
            Field::Legend { variant: FieldLegendVariant::Label,
                "Show these items on the desktop:"
            }
            Field::Description {
                "Select the items you want to show on the desktop."
            }
            Field::Group { class: "gap-3",
                Field::Root { orientation: FieldOrientation::Horizontal,
                    Checkbox {
                        id: "finder-hard-disks",
                        name: "finder-hard-disks",
                        default_checked: CheckedState::Checked,
                    }
                    Field::Label { r#for: "finder-hard-disks", class: "font-normal",
                        "Hard disks"
                    }
                }
                Field::Root { orientation: FieldOrientation::Horizontal,
                    Checkbox {
                        id: "finder-external-disks",
                        name: "finder-external-disks",
                        default_checked: CheckedState::Checked,
                    }
                    Field::Label { r#for: "finder-external-disks", class: "font-normal",
                        "External disks"
                    }
                }
                Field::Root { orientation: FieldOrientation::Horizontal,
                    Checkbox {
                        id: "finder-removable-media",
                        name: "finder-removable-media",
                    }
                    Field::Label { r#for: "finder-removable-media", class: "font-normal",
                        "CDs, DVDs, and iPods"
                    }
                }
                Field::Root { orientation: FieldOrientation::Horizontal,
                    Checkbox {
                        id: "finder-connected-servers",
                        name: "finder-connected-servers",
                    }
                    Field::Label { r#for: "finder-connected-servers", class: "font-normal",
                        "Connected servers"
                    }
                }
            }
        }
    }
}
