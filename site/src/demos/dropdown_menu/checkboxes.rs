use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonVariant, CheckedState, DropdownMenu, DropdownMenuCheckboxItem,
    DropdownMenuContent, DropdownMenuGroup, DropdownMenuLabel, DropdownMenuTrigger,
};

#[component]
pub fn DropdownMenuCheckboxes() -> Element {
    let mut show_status_bar = use_signal(|| CheckedState::Checked);
    let mut show_activity_bar = use_signal(|| CheckedState::Unchecked);
    let mut show_panel = use_signal(|| CheckedState::Unchecked);

    rsx! {
        DropdownMenu {
            DropdownMenuTrigger {
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        Button {
                            variant: ButtonVariant::Outline,
                            attributes: attrs,
                            "Open"
                        }
                    }
                }),
            }
            DropdownMenuContent {
                class: "w-40",
                DropdownMenuGroup {
                    DropdownMenuLabel { "Appearance" }
                    DropdownMenuCheckboxItem {
                        checked: Some(show_status_bar()),
                        on_checked_change: move |next: CheckedState| show_status_bar.set(next),
                        "Status Bar"
                    }
                    DropdownMenuCheckboxItem {
                        checked: Some(show_activity_bar()),
                        on_checked_change: move |next: CheckedState| show_activity_bar.set(next),
                        disabled: true,
                        "Activity Bar"
                    }
                    DropdownMenuCheckboxItem {
                        checked: Some(show_panel()),
                        on_checked_change: move |next: CheckedState| show_panel.set(next),
                        "Panel"
                    }
                }
            }
        }
    }
}
