use dioxus::prelude::*;
use dioxus_icons::lucide::{Bell, Mail, MessageSquare};
use shadcn_dioxus::{
    Button, ButtonVariant, CheckedState, DropdownMenu, DropdownMenuCheckboxItem,
    DropdownMenuContent, DropdownMenuGroup, DropdownMenuLabel, DropdownMenuTrigger,
};

#[component]
pub fn DropdownMenuCheckboxesIcons() -> Element {
    let mut email = use_signal(|| CheckedState::Checked);
    let mut sms = use_signal(|| CheckedState::Unchecked);
    let mut push = use_signal(|| CheckedState::Checked);

    rsx! {
        DropdownMenu {
            DropdownMenuTrigger {
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        Button {
                            variant: ButtonVariant::Outline,
                            attributes: attrs,
                            "Notifications"
                        }
                    }
                }),
            }
            DropdownMenuContent {
                class: "w-48",
                DropdownMenuGroup {
                    DropdownMenuLabel { "Notification Preferences" }
                    DropdownMenuCheckboxItem {
                        checked: Some(email()),
                        on_checked_change: move |next: CheckedState| email.set(next),
                        Mail { class: "size-4", "aria-hidden": "true" }
                        "Email notifications"
                    }
                    DropdownMenuCheckboxItem {
                        checked: Some(sms()),
                        on_checked_change: move |next: CheckedState| sms.set(next),
                        MessageSquare { class: "size-4", "aria-hidden": "true" }
                        "SMS notifications"
                    }
                    DropdownMenuCheckboxItem {
                        checked: Some(push()),
                        on_checked_change: move |next: CheckedState| push.set(next),
                        Bell { class: "size-4", "aria-hidden": "true" }
                        "Push notifications"
                    }
                }
            }
        }
    }
}
