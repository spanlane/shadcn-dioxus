use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonVariant, DropdownMenu};

#[component]
pub fn DropdownMenuShortcuts() -> Element {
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
                DropdownMenu::Group {
                    DropdownMenu::Label { "My Account" }
                    DropdownMenu::Item {
                        "Profile"
                        DropdownMenu::Shortcut { "⇧⌘P" }
                    }
                    DropdownMenu::Item {
                        "Billing"
                        DropdownMenu::Shortcut { "⌘B" }
                    }
                    DropdownMenu::Item {
                        "Settings"
                        DropdownMenu::Shortcut { "⌘S" }
                    }
                }
                DropdownMenu::Separator {}
                DropdownMenu::Item {
                    "Log out"
                    DropdownMenu::Shortcut { "⇧⌘Q" }
                }
            }
        }
    }
}
