use dioxus::prelude::*;
use shadcn_dioxus::{Button, ButtonVariant, DropdownMenu, DropdownMenuAlign};

#[component]
pub fn DropdownMenuDemo() -> Element {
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
                class: "w-40",
                align: DropdownMenuAlign::Start,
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
                DropdownMenu::Group {
                    DropdownMenu::Item { "Team" }
                    DropdownMenu::Sub {
                        DropdownMenu::SubTrigger { "Invite users" }
                        DropdownMenu::Portal {
                            DropdownMenu::SubContent {
                                DropdownMenu::Item { "Email" }
                                DropdownMenu::Item { "Message" }
                                DropdownMenu::Separator {}
                                DropdownMenu::Item { "More..." }
                            }
                        }
                    }
                    DropdownMenu::Item {
                        "New Team"
                        DropdownMenu::Shortcut { "⌘+T" }
                    }
                }
                DropdownMenu::Separator {}
                DropdownMenu::Group {
                    DropdownMenu::Item { "GitHub" }
                    DropdownMenu::Item { "Support" }
                    DropdownMenu::Item { disabled: true, "API" }
                }
                DropdownMenu::Separator {}
                DropdownMenu::Group {
                    DropdownMenu::Item {
                        "Log out"
                        DropdownMenu::Shortcut { "⇧⌘Q" }
                    }
                }
            }
        }
    }
}
