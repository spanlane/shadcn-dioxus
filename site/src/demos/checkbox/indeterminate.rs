use dioxus::prelude::*;
use shadcn_dioxus::{Checkbox, CheckedState, Field, FieldGroup, FieldLabel, FieldOrientation};

const PERMISSIONS: &[(&str, &str)] = &[
    ("read", "Read repositories"),
    ("write", "Push commits"),
    ("deploy", "Trigger deployments"),
];

#[component]
pub fn CheckboxIndeterminate() -> Element {
    let mut permissions = use_signal(|| [true, true, false]);
    let flags = permissions();
    let checked_count = flags.iter().filter(|&&v| v).count();

    let parent_state = match checked_count {
        0 => CheckedState::Unchecked,
        n if n == PERMISSIONS.len() => CheckedState::Checked,
        _ => CheckedState::Indeterminate,
    };

    rsx! {
        FieldGroup { class: "mx-auto w-64 gap-3",
            Field { orientation: FieldOrientation::Horizontal,
                Checkbox {
                    id: "permissions-select-all",
                    checked: Some(parent_state),
                    on_checked_change: move |next: CheckedState| {
                        let enable = next == CheckedState::Checked;
                        permissions.set([enable, enable, enable]);
                    },
                }
                FieldLabel { r#for: "permissions-select-all",
                    "All permissions ({checked_count}/{PERMISSIONS.len()})"
                }
            }
            div { class: "flex flex-col gap-2.5 ps-6",
                for (idx, (id, label)) in PERMISSIONS.iter().enumerate() {
                    Field { key: "{id}", orientation: FieldOrientation::Horizontal,
                        Checkbox {
                            id: "permission-{id}",
                            checked: Some(if flags[idx] {
                                CheckedState::Checked
                            } else {
                                CheckedState::Unchecked
                            }),
                            on_checked_change: move |next: CheckedState| {
                                let mut updated = permissions();
                                updated[idx] = next == CheckedState::Checked;
                                permissions.set(updated);
                            },
                        }
                        FieldLabel { r#for: "permission-{id}", class: "font-normal",
                            "{label}"
                        }
                    }
                }
            }
        }
    }
}
