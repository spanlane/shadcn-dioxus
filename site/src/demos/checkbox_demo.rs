use dioxus::prelude::*;
use shadcn_dioxus::{Checkbox, CheckedState, Label};

#[component]
pub fn CheckboxDemo() -> Element {
    let mut terms = use_signal(|| CheckedState::Checked);
    let terms_state = terms().data_state_str();

    rsx! {
        div {
            class: "flex flex-col gap-4",
            div {
                class: "flex items-center gap-2",
                Checkbox {
                    id: "demo-terms",
                    checked: Some(terms()),
                    on_checked_change: move |next| terms.set(next),
                }
                Label {
                    r#for: "demo-terms",
                    "Accept terms and conditions"
                }
            }
            div {
                class: "flex items-center gap-2",
                Checkbox {
                    id: "demo-notifications",
                    default_checked: CheckedState::Unchecked,
                }
                Label {
                    r#for: "demo-notifications",
                    "Enable email notifications"
                }
            }
            div {
                class: "flex items-center gap-2",
                Checkbox {
                    id: "demo-disabled-check",
                    disabled: true,
                }
                Label {
                    r#for: "demo-disabled-check",
                    "Disabled option"
                }
            }
            p {
                class: "text-xs text-muted-foreground",
                "Terms state: {terms_state}"
            }
        }
    }
}
