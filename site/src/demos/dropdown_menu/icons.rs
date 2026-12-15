use dioxus::prelude::*;
use dioxus_icons::lucide::{CreditCard, LogOut, Settings, User};
use shadcn_dioxus::{Button, ButtonVariant, DropdownMenu, DropdownMenuItemVariant};

#[component]
pub fn DropdownMenuIcons() -> Element {
    rsx! {
        DropdownMenu::Root {
            DropdownMenu::Trigger {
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
            DropdownMenu::Content {
                DropdownMenu::Item {
                    User { class: "size-4", "aria-hidden": "true" }
                    "Profile"
                }
                DropdownMenu::Item {
                    CreditCard { class: "size-4", "aria-hidden": "true" }
                    "Billing"
                }
                DropdownMenu::Item {
                    Settings { class: "size-4", "aria-hidden": "true" }
                    "Settings"
                }
                DropdownMenu::Separator {}
                DropdownMenu::Item {
                    variant: DropdownMenuItemVariant::Destructive,
                    LogOut { class: "size-4", "aria-hidden": "true" }
                    "Log out"
                }
            }
        }
    }
}
